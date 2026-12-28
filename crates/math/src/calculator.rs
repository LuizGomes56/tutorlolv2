//! This module has functions related to the `calculator` section,
//! which receives custom game information to evaluate damages.
//! The functions exported in this module are more optimized than
//! the ones in the [`crate::realtime`] module, and have more
//! information, which means their results are more accurate.
//!
//! Note that this module have no dependencies on Riot's API,
//! so all the function inputs have to be obtained through your
//! own mechanism

use {
    crate::{
        ChampionId, Ctx, GameMap, ItemId, L_MSTR, Monster, RuneId,
        combo::{ComboError, ComboSource, ComboTarget, MAX_TABLE_BYTES},
        helpers::*,
        libgen::{champions, items, rules},
        model::*,
        runes,
    },
    alloc::boxed::Box,
    core::num::NonZeroU8,
    types::{AdaptiveType, AttackType, MapMode, StatName, TargetKind},
};

#[derive(Debug)]
pub struct InferStats<'a> {
    pub item_exceptions: &'a [ValueException],
    pub rune_exceptions: &'a [ValueException],
    pub items: &'a [ItemId],
    pub runes: &'a [RuneId],
    pub modifiers: &'a mut Modifiers,
    pub dragons: Dragons,
    /// See [`InputActivePlayer::hand_of_baron`]
    pub hand_of_baron: Option<u16>,
    pub ability_levels: AbilityLevels,
    pub stacks: u32,
    pub level: NonZeroU8,
    pub champion_id: ChampionId,
    pub is_mega_gnar: bool,
    /// Clamped to the inferred maximum health. Zero or less means full health
    pub current_health: f32,
    pub game_map: GameMap,
}

impl InferStats<'_> {
    pub const fn infer(self) -> PlayerStats {
        let InferStats {
            item_exceptions,
            rune_exceptions,
            items,
            runes,
            modifiers,
            dragons,
            hand_of_baron,
            ability_levels,
            stacks,
            level,
            champion_id,
            is_mega_gnar,
            current_health,
            game_map,
        } = self;

        let attack_type = champion_id.effective_attack_type(is_mega_gnar);
        let mode = game_map.mode();
        let data = champion_id.data();
        let mut bonus_stats = const { PlayerStats::default() };
        let mut adaptive_force = 0.0;
        let mut stat_modifiers = const { Modifiers::default() };

        bonus_stats.get_item_bonus_stats(items, &mut adaptive_force, game_map);

        // Warmog's Vitality only scales the health granted by items, which also
        // includes the health that Awe converts from mana in the loop below
        let mut item_health = bonus_stats.max_health;

        bonus_stats.get_rune_bonus_stats(
            runes,
            items,
            &mut stat_modifiers,
            &mut adaptive_force,
            level,
            game_map,
        );

        let cached_stats = *champion_id.stats_on(game_map);
        let base_stats = champion_id.map_base_stats(level, is_mega_gnar, game_map);

        let mut stats = PlayerStats {
            armor: base_stats.armor,
            attack_damage: base_stats.attack_damage,
            crit_damage: cached_stats.crit_base * cached_stats.crit_modifier,
            current_health: base_stats.max_health,
            magic_resist: base_stats.magic_resist,
            max_health: base_stats.max_health,
            max_mana: base_stats.max_mana,
            current_mana: base_stats.max_mana,
            ability_power: 0.0,
            attack_speed: 0.0,
            armor_penetration_flat: 0.0,
            armor_penetration_percent: 0.0,
            magic_penetration_flat: 0.0,
            magic_penetration_percent: 0.0,
            crit_chance: 0.0,
            move_speed: cached_stats.inferred_move_speed(items, runes, game_map),
            life_steal: bonus_stats.life_steal,
            omnivamp: bonus_stats.omnivamp,
            heal_shield_power: bonus_stats.heal_shield_power,
        };

        stats.ability_power += bonus_stats.ability_power;
        stats.armor += bonus_stats.armor;
        stats.armor_penetration_flat += bonus_stats.armor_penetration_flat;
        stats.armor_penetration_percent += bonus_stats.armor_penetration_percent;
        stats.attack_damage += bonus_stats.attack_damage;
        stats.attack_speed += bonus_stats.attack_speed;
        stats.crit_chance += bonus_stats.crit_chance;
        stats.crit_damage += bonus_stats.crit_damage;
        stats.current_health += bonus_stats.current_health;
        stats.magic_penetration_flat += bonus_stats.magic_penetration_flat;
        stats.magic_penetration_percent += bonus_stats.magic_penetration_percent;
        stats.magic_resist += bonus_stats.magic_resist;
        stats.max_health += bonus_stats.max_health;
        stats.max_mana += bonus_stats.max_mana;
        stats.current_mana += bonus_stats.current_mana;

        // Sett's resource is Grit, not mana: mana items give him none, so Awe
        // converts nothing. His Grit is set once his health is complete, below
        if matches!(champion_id, ChampionId::Sett) {
            core::hint::cold_path();
            stats.max_mana = 0.0;
            stats.current_mana = 0.0;
        }

        let (map_armor, map_magic_resist) = game_map.bonus_resists(attack_type, level.get());

        stats.armor += map_armor;
        stats.magic_resist += map_magic_resist;

        stats.assign_rune_exceptions_on(
            rune_exceptions,
            &mut adaptive_force,
            attack_type,
            level,
            game_map,
        );

        let adaptive_type =
            match AdaptiveType::try_infer(bonus_stats.attack_damage, bonus_stats.ability_power) {
                Some(x) => x,
                None => data.adaptive_type,
            };

        match adaptive_type {
            AdaptiveType::Magic => stats.ability_power += adaptive_force,
            AdaptiveType::Physical => {
                stats.attack_damage += formulas::ADAPTIVE_FORCE_AD_RATIO * adaptive_force
            }
        }

        if let Some(killed_at) = hand_of_baron {
            core::hint::cold_path();

            let (attack_damage, ability_power) = formulas::hand_of_baron(killed_at);

            stats.attack_damage += attack_damage;
            stats.ability_power += ability_power;
        }

        stats.assign_item_exceptions(item_exceptions, attack_type, mode);
        stats.assign_champion_exceptions(champion_id, ability_levels, stacks);

        // Percent from items, runes and stacks, without the growth of the level
        let bonus_attack_speed = stats.attack_speed;

        stats.attack_speed = cached_stats.attack_speed(bonus_attack_speed, level);

        // Game modes may multiply the total attack speed of some champions
        if let Some(map_stats) = champion_id.map_stats(game_map) {
            stats.attack_speed *= map_stats.total_attack_speed;
        }

        let mut has_bloodmail = false;
        let mut has_demonic_embrace = false;
        let mut has_warmogs = false;
        let mut has_juice_of_vitality = false;

        // Percent amplifiers of ability power add up, and apply after the loop
        let mut ap_amplifier = match champion_id {
            ChampionId::Syndra if stacks as f32 >= champions::syndra::TRANSCENDENCE_STACKS => {
                1.0 + champions::syndra::TRANSCENDENCE_AP_AMPLIFIER
            }
            _ => 1.0,
        };

        // Ability power for each bonus health and bonus mana. The champions that gain
        // those stats from ability power repeat it
        let mut ap_per_health = 0.0;
        let mut ap_per_mana = 0.0;
        let mut i = 0;

        while i < items.len() {
            match items[i] {
                ItemId::OverlordsBloodmail => {
                    core::hint::cold_path();

                    has_bloodmail = true;
                    stats.attack_damage +=
                        items::overlords_bloodmail::tyranny_bonus_health_ratio(mode)
                            * bonus_stats.max_health;
                }
                ItemId::Riftmaker => {
                    const RATIO: f32 = items::riftmaker::VOID_INFUSION_BONUS_HEALTH_RATIO;

                    stats.ability_power += RATIO * bonus_stats.max_health;
                    ap_per_health += RATIO;
                }
                ItemId::ArchangelsStaff => {
                    let ratio = items::archangels_staff::awe_bonus_mana_ratio(mode);

                    stats.ability_power += ratio * bonus_stats.max_mana;
                    ap_per_mana += ratio;
                }
                ItemId::SeraphsEmbrace => {
                    let ratio = items::seraphs_embrace::awe_bonus_mana_ratio(mode);

                    stats.ability_power += ratio * bonus_stats.max_mana;
                    ap_per_mana += ratio;
                }
                ItemId::DemonicEmbrace => {
                    core::hint::cold_path();
                    has_demonic_embrace = true
                }
                ItemId::Manamune => {
                    stats.attack_damage += items::manamune::AWE_MAX_MANA_RATIO * stats.max_mana;
                }
                ItemId::Muramana => {
                    stats.attack_damage += items::muramana::AWE_MAX_MANA_RATIO * stats.max_mana;
                }
                ItemId::WintersApproach => {
                    core::hint::cold_path();

                    let awe =
                        items::winters_approach::awe_bonus_mana_ratio(mode) * bonus_stats.max_mana;

                    stats.max_health += awe;
                    item_health += awe;
                }
                ItemId::Fimbulwinter => {
                    core::hint::cold_path();

                    let awe =
                        items::fimbulwinter::awe_bonus_mana_ratio(mode) * bonus_stats.max_mana;

                    stats.max_health += awe;
                    item_health += awe;
                }
                ItemId::JuiceOfVitality => {
                    core::hint::cold_path();
                    has_juice_of_vitality = true
                }
                ItemId::RabadonsDeathcap => {
                    ap_amplifier += items::rabadons_deathcap::MAGICAL_OPUS_AP_AMPLIFIER
                }
                ItemId::WoogletsWitchcap => {
                    core::hint::cold_path();
                    ap_amplifier += items::wooglets_witchcap::MAGICAL_OPUS_AP_AMPLIFIER
                }
                ItemId::WarmogsArmor => {
                    core::hint::cold_path();
                    has_warmogs = true
                }
                ItemId::JuiceOfPower => {
                    use items::juice_of_power::*;
                    core::hint::cold_path();

                    // Grants only the adaptive stat
                    match adaptive_type {
                        AdaptiveType::Physical => {
                            stats.attack_damage +=
                                ATTACK_DAMAGE + ATTACK_DAMAGE_RATIO * stats.attack_damage
                        }
                        AdaptiveType::Magic => {
                            stats.ability_power += ABILITY_POWER;
                            ap_amplifier += ABILITY_POWER_RATIO;
                        }
                    }
                }
                _ => {}
            }
            i += 1;
        }

        // Warmog's waits for every conversion of Awe, wherever it is in the build
        if has_warmogs {
            core::hint::cold_path();

            stats.max_health +=
                items::warmogs_armor::WARMOGS_VITALITY_BONUS_HEALTH_RATIO * item_health;
        }

        // Juice of Vitality scales the maximum health, so it is applied after Warmog's
        if has_juice_of_vitality {
            use items::juice_of_vitality::{HEALTH, MAX_HEALTH_RATIO};
            core::hint::cold_path();

            stats.max_health += HEALTH + MAX_HEALTH_RATIO * stats.max_health;
        }

        let fire = formulas::fire_dragon_mult(dragons.ally.fire);
        let earth = formulas::earth_dragon_mult(dragons.ally.earth);

        match champion_id {
            ChampionId::Vladimir => {
                core::hint::cold_path();

                let (ability_power, bonus_health) = formulas::crimson_pact(
                    stats.ability_power,
                    stats.max_health - base_stats.max_health,
                    ap_amplifier,
                    ap_per_health,
                    fire,
                );

                stats.ability_power = ability_power;
                stats.max_health += bonus_health;
            }
            ChampionId::Ryze => {
                core::hint::cold_path();

                // Awe turns the mana gained here into ability power, which gives mana
                // again. This is where that ends
                let mana = champions::ryze::ARCANE_MASTERY_MANA_RATIO_PER_AP * stats.max_mana;

                stats.ability_power *=
                    ap_amplifier / (1.0 - ap_amplifier * fire * ap_per_mana * mana);
                stats.max_mana += mana * fire * stats.ability_power;
                stats.current_mana = stats.max_mana;
            }
            _ => stats.ability_power *= ap_amplifier,
        }

        // Dragonheart and Demon King's Crown increase the total stats, so they
        // apply after the health of Warmog's and Juice of Vitality
        let total_stats_modifier = ValueException::total_stats_modifier(item_exceptions);

        if total_stats_modifier != 1.0 {
            core::hint::cold_path();

            stats.ability_power *= total_stats_modifier;
            stats.attack_speed *= total_stats_modifier;
            stats.attack_damage *= total_stats_modifier;
            stats.max_health *= total_stats_modifier;
            stats.armor *= total_stats_modifier;
            stats.magic_resist *= total_stats_modifier;
        }

        // All of his bonus health turns into attack damage
        if matches!(champion_id, ChampionId::Pyke) {
            core::hint::cold_path();

            stats.attack_damage += champions::pyke::DROWNED_ONES_BONUS_HEALTH_RATIO
                * (stats.max_health - base_stats.max_health);
            stats.max_health = base_stats.max_health;
        }

        // The maximum health is complete here. NaN also falls back to full health
        stats.current_health = match current_health > 0.0 && current_health < stats.max_health {
            true => current_health,
            false => stats.max_health,
        };

        let missing_health = stats.missing_health_ratio();

        // Sett's Grit caps at a share of his maximum health. As other champions'
        // mana, it is taken as full
        if matches!(champion_id, ChampionId::Sett) {
            core::hint::cold_path();
            stats.max_mana = champions::sett::GRIT_MAX_HEALTH_RATIO * stats.max_health;
            stats.current_mana = stats.max_mana;
        }

        if matches!(champion_id, ChampionId::Tryndamere) {
            use champions::tryndamere::{
                BLOODLUST_MAX_ATTACK_DAMAGE, BLOODLUST_MAX_MISSING_HEALTH,
            };
            core::hint::cold_path();

            stats.attack_damage +=
                formulas::by_rank(&BLOODLUST_MAX_ATTACK_DAMAGE, ability_levels.q)
                    * (missing_health / BLOODLUST_MAX_MISSING_HEALTH).min(1.0);
        }

        // Sinister Pact depends on the flat missing health, so it waits for the
        // maximum health to be complete
        if has_demonic_embrace {
            core::hint::cold_path();

            stats.ability_power +=
                ap_amplifier * formulas::get_sinister_pact(stats.max_health - stats.current_health);
        }

        // Retribution scales with the attack damage from every other source, so
        // it is applied last
        if has_bloodmail {
            core::hint::cold_path();

            stats.attack_damage *=
                1.0 + formulas::get_bloodmail_retribution(missing_health, game_map);
        }

        if let GameMap::AramMayhem = game_map {
            core::hint::cold_path();

            // Every 1% critical strike chance above 100% grants adaptive force
            let excess_crit = stats.crit_chance - 100.0;

            if excess_crit > 0.0 {
                let adaptive_force = rules::aram_mayhem::EXCESS_CRIT_ADAPTIVE_FORCE * excess_crit;

                match adaptive_type {
                    AdaptiveType::Physical => {
                        stats.attack_damage += formulas::ADAPTIVE_FORCE_AD_RATIO * adaptive_force
                    }
                    AdaptiveType::Magic => stats.ability_power += adaptive_force,
                }
            }
        }

        stats.crit_chance = stats.crit_chance.clamp(0.0, 100.0);

        // Jhin's share of his attack damage adds up with the one of Fire dragons
        let whisper = match champion_id {
            ChampionId::Jhin => {
                use champions::jhin::*;
                core::hint::cold_path();

                formulas::by_rank(&EVERY_MOMENT_MATTERS_AD_RATIO, level.get())
                    + EVERY_MOMENT_MATTERS_CRIT_RATIO * stats.crit_chance
                    + EVERY_MOMENT_MATTERS_ATTACK_SPEED_RATIO * bonus_attack_speed
            }
            _ => 0.0,
        };

        stats.ability_power *= fire;
        stats.attack_damage *= fire + whisper;
        stats.magic_resist *= earth;
        stats.armor *= earth;
        modifiers.apply_runes(runes, &stats);
        stats
    }
}

impl PlayerStats {
    pub const fn infer(data: InferStats<'_>) -> Self {
        data.infer()
    }

    pub const fn get_item_bonus_stats(
        &mut self,
        items: &[ItemId],
        adaptive_force: &mut f32,
        game_map: GameMap,
    ) {
        let mut armor_pen_mult = 1.0;
        let mut magic_pen_mult = 1.0;
        let mut i = 0;

        while i < items.len() {
            let item_id = items[i];
            let item_stats = item_id.stats_on(game_map);

            let mut armor_pen = 0.0;
            let mut magic_pen = 0.0;
            let mut j = 0;

            while j < item_stats.len() {
                let (stat, value) = item_stats[j];
                let v = value as f32;

                match stat {
                    StatName::AbilityPower => self.ability_power += v,
                    StatName::AdaptiveForce => *adaptive_force += v,
                    StatName::Armor => self.armor += v,
                    StatName::ArmorPenetration => armor_pen = v,
                    StatName::AttackDamage => self.attack_damage += v,
                    StatName::AttackSpeed => self.attack_speed += v,
                    StatName::CritChance => self.crit_chance += v,
                    StatName::CritDamage => self.crit_damage += v,
                    StatName::HealAndShieldPower => self.heal_shield_power += v,
                    StatName::Health => self.max_health += v,
                    StatName::Lethality => self.armor_penetration_flat += v,
                    StatName::LifeSteal => self.life_steal += v,
                    StatName::MagicPenetration => self.magic_penetration_flat += v,
                    StatName::MagicPenetrationPercent => magic_pen = v,
                    StatName::MagicResist => self.magic_resist += v,
                    StatName::Mana => self.max_mana += v,
                    StatName::Omnivamp => self.omnivamp += v,
                    _ => {}
                }
                j += 1;
            }

            armor_pen_mult *= 1.0 - (armor_pen.clamp(0.0, 100.0) * 0.01);
            magic_pen_mult *= 1.0 - (magic_pen.clamp(0.0, 100.0) * 0.01);

            if matches!(item_id, ItemId::ElixirOfIron) {
                core::hint::cold_path();
                self.max_health += items::elixir_of_iron::BONUS_HEALTH;
            }

            i += 1;
        }

        self.armor_penetration_percent = (1.0 - armor_pen_mult) * 100.0;
        self.magic_penetration_percent = (1.0 - magic_pen_mult) * 100.0;
    }

    pub const fn get_rune_bonus_stats(
        &mut self,
        runes: &[RuneId],
        items: &[ItemId],
        modifiers: &mut Modifiers,
        adaptive_force: &mut f32,
        level: NonZeroU8,
        game_map: GameMap,
    ) {
        let mut i = 0;

        while i < runes.len() {
            match runes[i] {
                RuneId::Waterwalking => {
                    use runes::waterwalking::{MAX_ADAPTIVE_FORCE, MIN_ADAPTIVE_FORCE};
                    core::hint::cold_path();

                    *adaptive_force +=
                        formulas::by_level(MIN_ADAPTIVE_FORCE, MAX_ADAPTIVE_FORCE, level);
                }
                RuneId::AbsoluteFocus => {
                    use runes::absolute_focus::{MAX_ADAPTIVE_FORCE, MIN_ADAPTIVE_FORCE};

                    *adaptive_force +=
                        formulas::by_level(MIN_ADAPTIVE_FORCE, MAX_ADAPTIVE_FORCE, level)
                }
                RuneId::Health => self.max_health += rules::shards::HEALTH,
                RuneId::JackOfAllTrades => {
                    use runes::jack_of_all_trades::*;

                    let stacks = ItemId::count_stats(items, game_map) as f32;

                    if stacks >= STACKS {
                        *adaptive_force += ADAPTIVE_FORCE
                    }

                    if stacks >= COMPLETION_STACKS {
                        *adaptive_force += COMPLETION_ADAPTIVE_FORCE
                    }
                }
                // Shards are never exceptions: a shard taken twice is listed twice
                RuneId::AdaptiveForce => *adaptive_force += rules::shards::ADAPTIVE_FORCE,
                RuneId::AttackSpeed => self.attack_speed += rules::shards::ATTACK_SPEED,
                // Its stacks are an exception, see `Self::assign_rune_exceptions_on`
                RuneId::LegendAlacrity => {
                    self.attack_speed += runes::legend_alacrity::BASE_ATTACK_SPEED
                }
                RuneId::HealthScaling => {
                    self.max_health += rules::shards::HEALTH_SCALING_PER_LEVEL * level.get() as f32
                }
                _ => {}
            }

            modifiers.apply_rune(runes[i], self);
            i += 1;
        }
    }

    pub(crate) const fn assign_item_exceptions(
        &mut self,
        exceptions: &[ValueException],
        attack_type: AttackType,
        mode: MapMode,
    ) {
        if exceptions.is_empty() {
            return;
        }

        let mut i = 0;

        while i < exceptions.len() {
            let item_exception = exceptions[i];
            let stacks = item_exception.stacks() as f32;

            if let Some(item_id) = item_exception.get_item_id() {
                match item_id {
                    ItemId::DarkSeal => {
                        self.ability_power += items::dark_seal::GLORY_AP_PER_STACK * stacks
                    }
                    ItemId::RiteOfRuin => {
                        self.crit_chance +=
                            items::rite_of_ruin::WRATH_AND_RUIN_CRIT_CHANCE_PER_STACK * stacks
                    }
                    ItemId::MejaisSoulstealer => {
                        core::hint::cold_path();
                        self.ability_power += items::mejais_soulstealer::GLORY_AP_PER_STACK * stacks
                    }
                    ItemId::BlackCleaver => {
                        self.armor_penetration_percent = formulas::compose_percentage(
                            self.armor_penetration_percent,
                            items::black_cleaver::CARVE_ARMOR_REDUCTION_PER_STACK * stacks,
                        )
                    }
                    ItemId::BloodlettersCurse => {
                        core::hint::cold_path();

                        self.magic_penetration_percent = formulas::compose_percentage(
                            self.magic_penetration_percent,
                            items::bloodletters_curse::VILE_DECAY_MAGIC_REDUCTION_PER_STACK
                                * stacks,
                        )
                    }
                    ItemId::GuinsoosRageblade => {
                        use items::guinsoos_rageblade::*;

                        self.attack_speed += SEETHING_STRIKE_ATTACK_SPEED_PER_STACK
                            * stacks.min(SEETHING_STRIKE_MAX_STACKS)
                    }
                    // The penetration is a condition, not stacks. Its resistances are
                    // left out
                    ItemId::Terminus if stacks != 0.0 => {
                        let penetration = items::terminus::juxtaposition_max_penetration(mode);

                        self.armor_penetration_percent = formulas::compose_percentage(
                            self.armor_penetration_percent,
                            penetration,
                        );
                        self.magic_penetration_percent = formulas::compose_percentage(
                            self.magic_penetration_percent,
                            penetration,
                        );
                    }
                    ItemId::Hubris => {
                        use items::hubris::*;

                        self.attack_damage += match attack_type {
                            AttackType::Melee => {
                                eminence_melee_ad(mode) + eminence_melee_ad_per_stack(mode) * stacks
                            }
                            AttackType::Ranged => {
                                eminence_ranged_ad(mode)
                                    + eminence_ranged_ad_per_stack(mode) * stacks
                            }
                        }
                    }
                    _ => {}
                }
            }
            i += 1;
        }
    }

    pub(crate) const fn assign_rune_exceptions_on(
        &mut self,
        exceptions: &[ValueException],
        adaptive_force: &mut f32,
        attack_type: AttackType,
        level: NonZeroU8,
        game_map: GameMap,
    ) {
        if exceptions.is_empty() {
            return;
        }

        let mut i = 0;

        while i < exceptions.len() {
            let rune_exception = exceptions[i];
            let stacks = rune_exception.stacks();

            if let Some(rune_id) = rune_exception.get_rune_id() {
                match rune_id {
                    RuneId::LethalTempo => {
                        let values = match attack_type {
                            AttackType::Melee => {
                                runes::lethal_tempo::melee_attack_speed_per_stack(game_map.mode())
                            }
                            AttackType::Ranged => {
                                runes::lethal_tempo::ranged_attack_speed_per_stack(game_map.mode())
                            }
                        };

                        self.attack_speed += stacks as f32
                            * values[if level.get() as usize > values.len() {
                                values.len() - 1
                            } else {
                                level.get() as usize - 1
                            }];
                    }
                    RuneId::LegendAlacrity => {
                        use runes::legend_alacrity::*;

                        self.attack_speed +=
                            ATTACK_SPEED_PER_STACK * (stacks as f32).min(MAX_STACKS)
                    }
                    RuneId::Conqueror => {
                        use runes::conqueror::{
                            MAX_ADAPTIVE_FORCE_PER_STACK, MIN_ADAPTIVE_FORCE_PER_STACK,
                        };

                        *adaptive_force += stacks as f32
                            * formulas::by_level(
                                MIN_ADAPTIVE_FORCE_PER_STACK,
                                MAX_ADAPTIVE_FORCE_PER_STACK,
                                level,
                            )
                    }
                    RuneId::EyeballCollection => {
                        use runes::eyeball_collection::*;

                        *adaptive_force += formulas::stacking_adaptive_force(
                            stacks,
                            ADAPTIVE_FORCE_PER_STACK,
                            MAX_STACKS,
                            COMPLETION_ADAPTIVE_FORCE,
                        )
                    }
                    RuneId::GhostPoro => {
                        use runes::ghost_poro::*;

                        *adaptive_force += formulas::stacking_adaptive_force(
                            stacks,
                            ADAPTIVE_FORCE_PER_STACK,
                            MAX_STACKS,
                            COMPLETION_ADAPTIVE_FORCE,
                        )
                    }
                    RuneId::ZombieWard => {
                        use runes::zombie_ward::*;

                        *adaptive_force += formulas::stacking_adaptive_force(
                            stacks,
                            ADAPTIVE_FORCE_PER_STACK,
                            MAX_STACKS,
                            COMPLETION_ADAPTIVE_FORCE,
                        )
                    }
                    RuneId::GatheringStorm => {
                        // `stacks` counts the 10 minute intervals, so the wiki's
                        // `m` is one above it
                        let m = (stacks + 1) as f32;

                        *adaptive_force +=
                            runes::gathering_storm::ADAPTIVE_FORCE_COEFFICIENT * m * (m - 1.0)
                    }
                    _ => {}
                }
            }

            i += 1;
        }
    }

    pub(crate) const fn assign_champion_exceptions(
        &mut self,
        champion_id: ChampionId,
        ability_levels: AbilityLevels,
        stacks: u32,
    ) {
        match champion_id {
            ChampionId::Yasuo => {
                self.attack_damage +=
                    champions::yasuo::INTENT_EXCESS_CRIT_AD * (self.crit_chance - 100.0).max(0.0)
            }
            ChampionId::Veigar => {
                self.ability_power +=
                    champions::veigar::PHENOMENAL_EVIL_AP_PER_STACK * stacks as f32
            }
            ChampionId::Swain => {
                self.max_health += champions::swain::SOUL_FRAGMENT_HEALTH * stacks as f32
            }
            ChampionId::Chogath => {
                // Feast grants bonus health per stack based on the current R rank
                self.max_health += stacks as f32
                    * formulas::by_rank(
                        &champions::chogath::FEAST_HEALTH_PER_STACK,
                        ability_levels.r,
                    )
            }
            ChampionId::Sion => self.max_health += stacks as f32,
            ChampionId::Thresh => {
                self.ability_power += champions::thresh::SOUL_ABILITY_POWER * stacks as f32;
                self.armor += champions::thresh::SOUL_ARMOR * stacks as f32;
            }
            ChampionId::Senna => {
                use champions::senna::*;

                self.attack_damage += MIST_ATTACK_DAMAGE * stacks as f32;
                self.crit_chance += MIST_CRIT_CHANCE * (stacks / MIST_CRIT_STACKS as u32) as f32;
            }
            ChampionId::Tryndamere => {
                use champions::tryndamere::{BATTLE_FURY_MAX_CRIT_CHANCE, BATTLE_FURY_MAX_FURY};

                // The stacks are his Fury
                self.crit_chance +=
                    BATTLE_FURY_MAX_CRIT_CHANCE * (stacks as f32 / BATTLE_FURY_MAX_FURY).min(1.0)
            }
            ChampionId::Darius => {
                self.armor_penetration_percent = formulas::compose_percentage(
                    self.armor_penetration_percent,
                    formulas::by_rank(
                        &champions::darius::APPREHEND_ARMOR_PENETRATION,
                        ability_levels.e,
                    ),
                )
            }
            ChampionId::Pantheon => {
                self.armor_penetration_percent = formulas::compose_percentage(
                    self.armor_penetration_percent,
                    formulas::by_rank(
                        &champions::pantheon::GRAND_STARFALL_ARMOR_PENETRATION,
                        ability_levels.r,
                    ),
                )
            }
            ChampionId::Nilah => {
                self.armor_penetration_percent = formulas::compose_percentage(
                    self.armor_penetration_percent,
                    champions::nilah::FORMLESS_BLADE_ARMOR_PENETRATION_PER_CRIT * self.crit_chance,
                )
            }
            ChampionId::Mordekaiser => {
                self.magic_penetration_percent = formulas::compose_percentage(
                    self.magic_penetration_percent,
                    formulas::by_rank(
                        &champions::mordekaiser::DEATHS_GRASP_MAGIC_PENETRATION,
                        ability_levels.e,
                    ),
                )
            }
            _ => {}
        };
    }
}

/// Receives data about some custom game, containing the minimum information about the
/// current player and the enemy players, returning a new struct containing the calculated
/// damages against every enemy, and against every monster if [`InputGame::monsters`]. This
/// function is generally safe to use, but it assumes that the received struct [`InputGame`]
/// is valid. There's no undefined behavior checks.
pub fn calculator(game: InputGame<'_>) -> OutputGame {
    // A rejected combo is dropped, so the damages still come out. Without one
    // there is nothing to reject
    calculator_with_combo(game, game.combo)
        .or_else(|_| calculator_with_combo(game, &[]))
        .unwrap_or_else(|_| unreachable!())
}

/// Same as [`calculator`], and evaluates `combo` on every row of the table,
/// those of the monsters included, see [`crate::combo`]. The expanded steps are in
/// [`OutputGame::combo`] and each row's results in [`DamageTable::combo`]
pub fn calculator_with_combo(
    game: InputGame<'_>,
    combo: &[ComboStep],
) -> Result<OutputGame, ComboError> {
    let InputGame {
        active_player:
            InputActivePlayer {
                abilities: ability_levels,
                runes: current_player_raw_runes,
                rune_exceptions,
                hand_of_baron,
                void_grubs,
                current_health,
                data:
                    InputMinData {
                        stats: champion_raw_stats,
                        level,
                        items: current_player_raw_items,
                        champion_id: current_player_champion_id,
                        is_mega_gnar,
                        stacks,
                        item_exceptions,
                    },
            },
        dragons,
        enemy_players,
        game_map,
        // The combo is the argument, which `calculator` takes from here
        combo: _,
        monsters,
    } = game;

    let mut modifiers = const { Modifiers::default() };
    let current_player_cache = current_player_champion_id.data();
    let current_player_base_stats =
        current_player_champion_id.map_base_stats(level, is_mega_gnar, game_map);

    let champion_stats = match champion_raw_stats {
        Some(stats) => {
            modifiers.apply_runes(current_player_raw_runes, &stats);
            stats
        }
        None => InferStats {
            item_exceptions,
            rune_exceptions,
            items: current_player_raw_items,
            runes: current_player_raw_runes,
            modifiers: &mut modifiers,
            dragons,
            hand_of_baron,
            ability_levels,
            stacks,
            level,
            champion_id: current_player_champion_id,
            is_mega_gnar,
            current_health,
            game_map,
        }
        .infer(),
    };

    let current_player_bonus_stats = champion_stats.bonus_stats(current_player_base_stats);

    let adaptive_type = match AdaptiveType::try_infer(
        current_player_bonus_stats.attack_damage,
        champion_stats.ability_power,
    ) {
        Some(x) => x,
        None => current_player_cache.adaptive_type,
    };

    let shred = ResistShred::new(&champion_stats);
    let tower_damages = get_tower_damages(
        formulas::tower_damage_type(
            current_player_bonus_stats.attack_damage,
            champion_stats.ability_power,
            adaptive_type,
        ),
        current_player_base_stats.attack_damage,
        current_player_bonus_stats.attack_damage,
        champion_stats.ability_power,
        shred,
    );

    let current_player_runes = get_damaging_runes(current_player_raw_runes);
    let current_player_items = get_damaging_items(current_player_raw_items);

    let self_state = SelfState {
        bonus_attack_speed_ratio: current_player_champion_id
            .stats_on(game_map)
            .bonus_attack_speed_ratio(champion_stats.attack_speed),
        bonus_move_speed: current_player_champion_id
            .stats_on(game_map)
            .bonus_move_speed(champion_stats.move_speed),
        stacks: stacks as _,
        current_stats: champion_stats,
        base_stats: current_player_base_stats,
        adaptive_type,
        ability_levels,
        level,
        infinity_edge: current_player_raw_items.contains(&ItemId::InfinityEdge),
    };

    let attack_type = current_player_champion_id.effective_attack_type(is_mega_gnar);

    // They are not stats, so supplied ones don't include them
    modifiers.apply_conditions(item_exceptions);

    let mut champion_modifiers = modifiers;

    champion_modifiers.apply_champion_conditions(item_exceptions, rune_exceptions, attack_type);

    // Everything up to this point was const-evaluable. The functions below require
    // heap allocation, therefore they're not constant qualified

    let eval_data = DamageEvalData {
        abilities: StaticDamageKind {
            metadata: current_player_cache.metadata,
            closures: current_player_cache.closures,
        },
        items: DamageKind::items(&current_player_items, attack_type),
        runes: DamageKind::runes(&current_player_runes, attack_type),
        rune_stacks: RuneStacks::from_exceptions(rune_exceptions),
        dragons,
        buffs: dragons.buffs(),
        basic_attack: current_player_cache.basic_attack,
    };

    let combo_source = ComboSource {
        champion_id: current_player_champion_id,
        data: &eval_data,
        owned_items: current_player_raw_items,
        candidates: &[],
        owned_runes: current_player_raw_runes,
        attack_type,
        level,
        focused_will: ValueException::stacks_of(item_exceptions, ItemId::SpearOfShojin),
        seething_strike: ValueException::stacks_of(item_exceptions, ItemId::GuinsoosRageblade),
    };

    let combo = combo_source.expand(combo)?;
    let layout = DamageLayout::new(&eval_data, false).with_combo(combo.len());
    // The enemies first, so that their rows are the same without the monsters
    let rows = enemy_players.len() + if monsters { L_MSTR } else { 0 };
    let table_bytes = rows * layout.stride() * 4;

    if !combo.is_empty() && table_bytes > MAX_TABLE_BYTES {
        return Err(ComboError::TooLarge(table_bytes));
    }

    let mut damages = DamageTable::zeroed(layout, rows, 1);
    let ability_batch = current_player_cache.ability_batch;

    // Fills a row, then evaluates the combo on it against `state`
    let fill_row = |damages: &mut DamageTable,
                    r: usize,
                    ctx: Ctx,
                    state: &EnemyFullState,
                    modifiers: Modifiers| {
        let row = damages.fill_batch(r, ctx, &eval_data, modifiers, ability_batch);

        if !combo.is_empty() {
            combo_source.eval(
                &combo,
                ComboTarget {
                    ctx,
                    state: *state,
                    modifiers,
                    shred,
                    shadowflame_items: current_player_raw_items,
                    extra_item: None,
                    candidate: None,
                    consumed: &[],
                },
                row.combo,
            );
        }
    };

    let enemies = damages.calculator_enemies_with(
        enemy_players,
        &self_state,
        &eval_data,
        champion_modifiers,
        shred,
        game.dragons.enemy.earth,
        EnemyMap {
            champion_id: current_player_champion_id,
            game_map,
            items: current_player_raw_items,
            runes: current_player_raw_runes,
        },
        |damages, r, ctx, _, state, modifiers| fill_row(damages, r, ctx, state, modifiers),
    );

    if monsters {
        damages.fill_monster_damages_with(
            enemies.len(),
            &self_state,
            shred,
            modifiers,
            game_map,
            Monster::level(
                core::iter::once(level.get()).chain(enemy_players.iter().map(|e| e.level.get())),
            ),
            fill_row,
        );
    }

    Ok(OutputGame {
        current_player: OutputCurrentPlayer {
            base_stats: current_player_base_stats,
            bonus_stats: current_player_bonus_stats,
            current_stats: champion_stats,
            champion_id: current_player_champion_id,
            adaptive_type,
            level,
        },
        damages,
        items_meta: eval_data.items.metadata,
        runes_meta: eval_data.runes.metadata,
        buffs_meta: eval_data.buffs,
        tower_damages,
        tower_burn: crate::helpers::round(formulas::touch_of_the_void(void_grubs, attack_type)),
        enemies,
        combo,
    })
}

/// Map of the game and the current player's champion, which together select
/// the damage modifier against each enemy and the stats the map grants them
#[doc(hidden)]
#[derive(Clone, Copy, Debug, Default)]
pub struct EnemyMap<'a> {
    pub champion_id: ChampionId,
    pub game_map: GameMap,
    /// Items of the current player, some of which depend on each enemy's health
    pub items: &'a [ItemId],
    /// Runes of the current player, some of which depend on each enemy's health
    pub runes: &'a [RuneId],
}

impl DamageTable {
    #[doc(hidden)]
    #[allow(clippy::too_many_arguments)]
    pub fn calculator_enemies(
        &mut self,
        enemy_players: &[InputMinData<'_, EnemyStats>],
        self_state: &SelfState,
        eval_data: &DamageEvalData,
        modifiers: Modifiers,
        shred: ResistShred,
        enemy_earth_dragons: u16,
        enemy_map: EnemyMap<'_>,
    ) -> Box<[OutputEnemy]> {
        self.calculator_enemies_with(
            enemy_players,
            self_state,
            eval_data,
            modifiers,
            shred,
            enemy_earth_dragons,
            enemy_map,
            |damages, r, ctx, eval_data, _, modifiers| {
                damages.fill(r, ctx, eval_data, modifiers);
            },
        )
    }
}

impl DamageTable {
    /// Specialize row dispatch once at the call site; the public wrapper retains legacy evaluation.
    #[doc(hidden)]
    #[allow(clippy::too_many_arguments)]
    pub fn calculator_enemies_with(
        &mut self,
        enemy_players: &[InputMinData<'_, EnemyStats>],
        self_state: &SelfState,
        eval_data: &DamageEvalData,
        modifiers: Modifiers,
        shred: ResistShred,
        enemy_earth_dragons: u16,
        enemy_map: EnemyMap<'_>,
        mut fill_row: impl FnMut(
            &mut DamageTable,
            usize,
            Ctx,
            &DamageEvalData,
            &EnemyFullState,
            Modifiers,
        ),
    ) -> Box<[OutputEnemy]> {
        let EnemyMap {
            champion_id,
            game_map,
            items,
            runes,
        } = enemy_map;

        enemy_players
            .iter()
            .enumerate()
            .map(|(e, player)| {
                let InputMinData {
                    items: e_items,
                    stacks: e_stacks,
                    stats: e_stats,
                    level: e_level,
                    champion_id: e_champion_id,
                    is_mega_gnar: e_is_mega_gnar,
                    item_exceptions: e_item_exceptions,
                } = *player;

                let e_base_stats = e_champion_id
                    .base_stats_on(e_level, e_is_mega_gnar, game_map)
                    .simple();
                let full_state = EnemyState {
                    current_stats: e_stats,
                    base_stats: e_base_stats,
                    items: e_items,
                    stacks: e_stacks,
                    champion_id: e_champion_id,
                    level: e_level,
                    item_exceptions: e_item_exceptions,
                    earth_dragons: enemy_earth_dragons,
                    game_map,
                    target_kind: TargetKind::Champion,
                }
                .full_state(shred);

                let ctx = full_state.ctx(self_state, game_map);
                let map_mod = champion_id.map_damage_modifier(&e_champion_id, game_map);
                let shadowflame = full_state.shadowflame_modifier(items);

                let modifiers = Modifiers {
                    damages: DamageModifiers {
                        adaptive_type: self_state.adaptive_type,
                        physical_mod: modifiers.damages.physical_mod
                            * full_state.armor_values.modifier
                            * full_state.modifiers.physical_mod,
                        magic_mod: modifiers.damages.magic_mod
                            * full_state.magic_values.modifier
                            * full_state.modifiers.magic_mod
                            * shadowflame,
                        true_mod: modifiers.damages.true_mod
                            * full_state.modifiers.true_mod
                            * shadowflame,
                        global_mod: modifiers.damages.global_mod
                            * full_state.modifiers.global_mod
                            * full_state.rune_damage_modifier(runes)
                            * full_state.giant_slayer_modifier(items)
                            * map_mod,
                    },
                    ..modifiers
                };

                fill_row(self, e, ctx, eval_data, &full_state, modifiers);

                OutputEnemy {
                    current_stats: full_state.current_stats,
                    bonus_stats: full_state.bonus_stats,
                    base_stats: e_base_stats,
                    real_magic_resist: full_state.magic_values.real as _,
                    real_armor: full_state.armor_values.real as _,
                    champion_id: e_champion_id,
                    level: e_level,
                }
            })
            .collect()
    }
}
