//! This module exports several helper functions that help get
//! base stats, bonus stats, damaging abilities, damage against
//! jungle monsters, turrets, other champions, etc.
//!
//! These are functions that are used internally in the functions
//! [`crate::calculator`] and [`crate::realtime`], but if you want
//! to customize the damage calculation process, this is the place
//! to start
//!
//! Note that most functions have the `const` qualifier, which you
//! should use to debug and check if the calculated values are correct
//! without having to compile your project.

use {
    crate::{
        AbilityBatch, ChampionId, ItemId, Monster, RuneId, ValueId, WikiModifiers,
        bitset::BitSet,
        libgen::{Champion, Closure, L_TWRD, Stat, WikiStats, champions, items},
        model::*,
    },
    alloc::boxed::Box,
    const_sized_bit_set::bit_set_array::BitSetArray,
    core::{mem::MaybeUninit, num::NonZeroU8},
    strum::{EnumCount, VariantArray},
    types::{
        AbilityId, AdaptiveType, AttackSpeedRatio, AttackType, Ctx, CtxAttacker, CtxFlags,
        CtxTarget, DamageType, GameMap, MapMode, StatName, TypeMetadata,
    },
};

pub(crate) const fn has_item<const N: usize>(origin: &BitSet, check_for: [ItemId; N]) -> bool {
    let mut i = 0;

    while i < N {
        if origin.contains_const(check_for[i] as _) {
            return true;
        }

        i += 1;
    }

    false
}

impl Modifiers {
    pub(crate) const fn apply_rune(&mut self, rune: RuneId, stats: &PlayerStats) {
        match rune {
            RuneId::AxiomArcanist => self.abilities.r *= formulas::AXIOM_ARCANIST_BONUS_DAMAGE,
            RuneId::LastStand => {
                self.damages.global_mod *= formulas::get_last_stand(stats.missing_health_ratio())
            }
            _ => {}
        }
    }

    /// Runes that increase the damage to every target. Items that need stacks or a
    /// condition are never assumed active, see [`Self::apply_conditions`]
    pub const fn apply_runes(&mut self, runes: &[RuneId], stats: &PlayerStats) {
        let mut i = 0;

        while i < runes.len() {
            self.apply_rune(runes[i], stats);
            i += 1;
        }
    }

    /// Conditional effects that the user marks as active, or gives the stacks of, and
    /// that increase the damage to every target, see [`ValueException`]
    pub(crate) const fn apply_conditions(&mut self, item_exceptions: &[ValueException]) {
        let mut i = 0;

        while i < item_exceptions.len() {
            let exception = item_exceptions[i];
            i += 1;

            if exception.stacks() == 0 {
                continue;
            }

            let bonus_damage = match exception.get_item_id() {
                Some(ItemId::SpearOfShojin) => {
                    self.abilities
                        .amplify(formulas::get_focused_will(exception.stacks()));
                    continue;
                }
                Some(ItemId::Riftmaker) => {
                    self.damages.global_mod *= formulas::get_void_corruption(exception.stacks());
                    continue;
                }
                Some(ItemId::LiandrysTorment) => items::liandrys_torment::SUFFERING_MAX_DAMAGE,
                Some(ItemId::HauntingGuise) => items::haunting_guise::MADNESS_MAX_DAMAGE,
                Some(ItemId::ImmortalPath) => items::immortal_path::NOW_AND_FOREVER_BONUS_DAMAGE,
                _ => continue,
            };

            self.damages.global_mod *= 1.0 + bonus_damage;
        }
    }

    /// Same as [`Self::apply_conditions`], for the effects that only increase the
    /// damage to champions
    pub(crate) const fn apply_champion_conditions(
        &mut self,
        item_exceptions: &[ValueException],
        rune_exceptions: &[ValueException],
        attack_type: AttackType,
    ) {
        let mut i = 0;

        while i < item_exceptions.len() {
            let exception = item_exceptions[i];
            i += 1;

            if exception.stacks() == 0 {
                continue;
            }

            let bonus_damage = match exception.get_item_id() {
                Some(ItemId::AbyssalMask) => {
                    self.damages.magic_mod *= 1.0 + items::abyssal_mask::UNMAKE_BONUS_MAGIC_DAMAGE;
                    continue;
                }
                Some(ItemId::HorizonFocus) => items::horizon_focus::HYPERSHOT_BONUS_DAMAGE,
                Some(ItemId::ImperialMandate) => items::imperial_mandate::COMMAND_BONUS_DAMAGE,
                Some(ItemId::Bloodsong) => match attack_type {
                    AttackType::Melee => items::bloodsong::EXPOSE_WEAKNESS_MELEE_DAMAGE,
                    AttackType::Ranged => items::bloodsong::EXPOSE_WEAKNESS_RANGED_DAMAGE,
                },
                _ => continue,
            };

            self.damages.global_mod *= 1.0 + bonus_damage;
        }

        i = 0;

        while i < rune_exceptions.len() {
            let exception = rune_exceptions[i];
            i += 1;

            if exception.stacks() != 0
                && let Some(RuneId::PressTheAttack) = exception.get_rune_id()
            {
                self.damages.global_mod *= 1.0 + crate::runes::press_the_attack::BONUS_DAMAGE;
            }
        }
    }

    /// Apply target defenses after attacker-side buffs have been collected.
    pub const fn against(mut self, enemy: &EnemyFullState, adaptive_type: AdaptiveType) -> Self {
        self.damages.adaptive_type = adaptive_type;
        self.damages.physical_mod *= enemy.armor_values.modifier * enemy.modifiers.physical_mod;
        self.damages.magic_mod *= enemy.magic_values.modifier * enemy.modifiers.magic_mod;
        self.damages.true_mod *= enemy.modifiers.true_mod;
        self.damages.global_mod *= enemy.modifiers.global_mod;
        self
    }
}

#[derive(Clone, Copy)]
struct DefensiveItemStats {
    values: [f32; 4],
    present: u8,
}

// Each item has at most one entry per relevant stat. Retain presence separately
// so an absent stat does not introduce a floating-point addition of zero.
const DEFENSIVE_ITEM_STATS: [DefensiveItemStats; ItemId::COUNT] = {
    let mut result = [DefensiveItemStats::NONE; ItemId::COUNT];
    let mut i = 0;

    while i < ItemId::COUNT {
        result[i] = DefensiveItemStats::new(ItemId::from_repr(i as _).unwrap().stats());
        i += 1;
    }

    result
};

impl DefensiveItemStats {
    const NONE: Self = Self {
        values: [0.0; 4],
        present: 0,
    };

    const fn new(stats: &[(StatName, u16)]) -> Self {
        let mut result = Self::NONE;
        let mut j = 0;

        while j < stats.len() {
            let (name, value) = stats[j];
            let slot = match name {
                StatName::Armor => 0,
                StatName::MagicResist => 1,
                StatName::Health => 2,
                StatName::Mana => 3,
                _ => 4,
            };

            if slot < 4 {
                assert!(result.present & (1 << slot) == 0);

                result.present |= 1 << slot;
                result.values[slot] = value as f32;
            }

            j += 1;
        }

        result
    }

    /// Stats of `item` on `game_map`, from the table unless its mode changes them
    #[inline(always)]
    const fn of(item: ItemId, game_map: GameMap) -> Self {
        match game_map.mode() {
            MapMode::Default => DEFENSIVE_ITEM_STATS[item as usize],
            _ => Self::of_mode(item, game_map),
        }
    }

    /// Stats of `item` on a map whose mode may change them, kept out of line
    /// so that [`Self::of`] inlines into the loop over items
    #[cold]
    #[inline(never)]
    const fn of_mode(item: ItemId, game_map: GameMap) -> Self {
        Self::new(item.stats_on(game_map))
    }
}

impl SimpleStats {
    pub const fn base_stats(champion_id: ChampionId, level: NonZeroU8, is_mega_gnar: bool) -> Self {
        champion_id.base_stats(level, is_mega_gnar).simple()
    }

    /// Mutates the variable `stats` and returns the bonus mana recovered from all items.
    /// In general, information about the enemy's mana is useless, but there are some items
    /// that increase their HP based on this stat. Because of that, having information about
    /// the bonus mana allows a better estimate about the enemy's current HP
    pub const fn infer_stats(
        &mut self,
        items: &[ItemId],
        earth_dragons: u16,
        game_map: GameMap,
    ) -> f32 {
        let mut bonus_mana = 0.0;
        let mut i = 0;

        while i < items.len() {
            let stats = DefensiveItemStats::of(items[i], game_map);

            if stats.present & 1 != 0 {
                self.armor += stats.values[0];
            }

            if stats.present & 2 != 0 {
                self.magic_resist += stats.values[1];
            }

            if stats.present & 4 != 0 {
                self.max_health += stats.values[2];
            }

            if stats.present & 8 != 0 {
                bonus_mana += stats.values[3];
            }

            i += 1;
        }

        let dragon_mod = formulas::earth_dragon_mult(earth_dragons);

        self.magic_resist *= dragon_mod;
        self.armor *= dragon_mod;

        bonus_mana
    }
}

impl WikiStats {
    /// Movement speed above the base, from the total the game shows. The soft
    /// caps are undone first, so a total of 450 means a raw 458.75, not 450
    pub const fn bonus_move_speed(&self, move_speed: f32) -> f32 {
        if !move_speed.is_finite() || move_speed <= 0.0 {
            return 0.0;
        }

        (formulas::raw_move_speed(move_speed) - self.move_speed).max(0.0)
    }

    /// Movement speed the game would show with `items` and `runes`: flat bonuses
    /// add to the base, additive percent bonuses scale that sum, then the soft caps
    /// apply. Buffs, actives and conditional passives are not inferred
    pub const fn inferred_move_speed(
        &self,
        items: &[ItemId],
        runes: &[RuneId],
        game_map: GameMap,
    ) -> f32 {
        let mut flat = 0.0;
        let mut percent = 0.0;
        let mut i = 0;

        while i < items.len() {
            let stats = items[i].stats_on(game_map);
            let mut j = 0;

            while j < stats.len() {
                match stats[j] {
                    (StatName::MoveSpeed, v) => flat += v as f32,
                    (StatName::MoveSpeedPercent, v) => percent += v as f32,
                    _ => {}
                }

                j += 1;
            }

            i += 1;
        }

        i = 0;

        while i < runes.len() {
            if matches!(runes[i], RuneId::MoveSpeed) {
                percent += crate::libgen::rules::shards::MOVE_SPEED;
            }

            i += 1;
        }

        formulas::capped_move_speed((self.move_speed + flat) * (1.0 + percent / 100.0))
    }

    /// Recover total bonus attack speed from attacks per second and the champion ratio.
    /// Observed attack speed cannot reveal bonuses hidden by the game's attack speed cap;
    /// callers with the true bonus can supply it directly through the context.
    pub const fn bonus_attack_speed_ratio(&self, attack_speed: f32) -> AttackSpeedRatio {
        if !attack_speed.is_finite()
            || !self.attack_speed.base.is_finite()
            || !self.attack_speed_ratio.is_finite()
            || self.attack_speed_ratio <= 0.0
        {
            return AttackSpeedRatio::new(0.0);
        }

        AttackSpeedRatio::new((attack_speed - self.attack_speed.base) / self.attack_speed_ratio)
    }

    pub const fn attack_speed(&self, bonus: f32, level: NonZeroU8) -> f32 {
        self.attack_speed.base
            + self.attack_speed_ratio
                * (Stat {
                    base: 0.0,
                    per_level: self.attack_speed.per_level,
                }
                .base_stat(level.get())
                    + bonus)
                / 100.0
    }

    pub const fn base_stats(&self, level: NonZeroU8) -> BasicStats {
        BasicStats {
            armor: self.armor.base_stat(level.get()),
            attack_damage: self.attack_damage.base_stat(level.get()),
            attack_speed: self.attack_speed(0.0, level),
            magic_resist: self.magic_resist.base_stat(level.get()),
            max_health: self.health.base_stat(level.get()),
            max_mana: self.mana.base_stat(level.get()),
        }
    }

    pub(crate) const fn mega_gnar_base_stats(&self, level: NonZeroU8) -> BasicStats {
        use champions::gnar::*;

        let mut gnar_stats = *self;

        gnar_stats.health.base += MEGA_HEALTH_BASE;
        gnar_stats.health.per_level += MEGA_HEALTH_PER_LEVEL;
        gnar_stats.armor.base += MEGA_ARMOR_BASE;
        gnar_stats.armor.per_level += MEGA_ARMOR_PER_LEVEL;
        gnar_stats.magic_resist.base += MEGA_MAGIC_RESIST_BASE;
        gnar_stats.magic_resist.per_level += MEGA_MAGIC_RESIST_PER_LEVEL;
        gnar_stats.attack_damage.base += MEGA_ATTACK_DAMAGE_BASE;
        gnar_stats.attack_damage.per_level += MEGA_ATTACK_DAMAGE_PER_LEVEL;
        gnar_stats.attack_speed.per_level -= MEGA_ATTACK_SPEED_LOSS_PER_LEVEL;
        gnar_stats.base_stats(level)
    }
}

impl ChampionId {
    pub const fn avg_stacks(&self, game_time: f32) -> f32 {
        // 30 minutes per game is the average
        const AVERAGE_GAME_TIME: u32 = 60 * 30;

        pub const fn time(game_time: f32, average: u32) -> f32 {
            average as f32 * game_time / AVERAGE_GAME_TIME as f32
        }

        // We don't know how many stacks the player has at that moment, so
        // the best we can do is to guess how much he would have at 30 minutes,
        // and calculate the average per minute so we can add. Obviously it will
        // grow linearly, while in game it is more common to get more stacks
        // towards late-game
        //
        // Note: These values might be outdated, and they come from my personal
        // experience playing the game, not a concrete set of data
        match self {
            ChampionId::Chogath => time(game_time, 12),
            ChampionId::Nasus => {
                const MAGNITUDE: f32 = 467.0;
                const GROWTH_RATE: f32 = 0.85;
                const MIDPOINT: f32 = 20.0;
                const START_TIME: f32 = 1.15;

                let t = game_time / 60.0;

                if t <= START_TIME {
                    // For a short period of time this arm will be hot
                    // while for the rest of the match this path is impossible
                    core::hint::cold_path();
                    return 0.0;
                }

                // Zero at `START_TIME`, rising fastest around `MIDPOINT`
                MAGNITUDE
                    * (atan(GROWTH_RATE * (t - MIDPOINT))
                        - atan(GROWTH_RATE * (START_TIME - MIDPOINT)))
            }
            ChampionId::Smolder => time(game_time, 120),
            ChampionId::AurelionSol => time(game_time, 190),
            ChampionId::Thresh => time(game_time, 150),
            ChampionId::Kindred => time(game_time, 5),
            ChampionId::Bard => time(game_time, 50),
            // Champions without permanent stacks start every fight with none
            _ => 0.0,
        }
    }

    /// Mega Gnar uses melee item and rune effects; other forms use cached data.
    pub(crate) const fn effective_attack_type(self, is_mega_gnar: bool) -> AttackType {
        if matches!(self, ChampionId::Gnar) && is_mega_gnar {
            core::hint::cold_path();
            AttackType::Melee
        } else {
            self.data().attack_type
        }
    }

    pub const fn base_stats(&self, level: NonZeroU8, is_mega_gnar: bool) -> BasicStats {
        self.base_stats_of(self.stats(), level, is_mega_gnar)
    }

    /// Base stats of the level on `game_map`, whose mode may change them
    #[inline(always)]
    pub(crate) const fn base_stats_on(
        &self,
        level: NonZeroU8,
        is_mega_gnar: bool,
        game_map: GameMap,
    ) -> BasicStats {
        // Every enemy reads its base stats, so Summoner's Rift keeps the same code
        // as when maps had no stats of their own
        if game_map.mode() as u8 == MapMode::Default as u8 {
            return self.base_stats(level, is_mega_gnar);
        }

        self.map_base_stats_cold(level, is_mega_gnar, game_map)
    }

    /// [`Self::base_stats_on`] on a map whose mode may change the stats
    #[cold]
    #[inline(never)]
    const fn map_base_stats_cold(
        &self,
        level: NonZeroU8,
        is_mega_gnar: bool,
        game_map: GameMap,
    ) -> BasicStats {
        let map_stats = self.map_stats(game_map);
        let source = match map_stats {
            Some(map_stats) => &map_stats.stats,
            None => self.stats(),
        };

        let mut stats = self.base_stats_of(source, level, is_mega_gnar);

        if let Some(map_stats) = map_stats {
            let mut index = 0;

            while index < map_stats.level_bonuses.len() {
                let bonus = &map_stats.level_bonuses[index];
                let value = bonus.value(level.get());

                match bonus.stat {
                    StatName::Health => stats.max_health += value,
                    StatName::Armor => stats.armor += value,
                    StatName::MagicResist => stats.magic_resist += value,
                    StatName::AttackDamage => stats.attack_damage += value,
                    _ => {}
                }

                index += 1;
            }
        }

        stats
    }

    const fn base_stats_of(
        &self,
        stats: &WikiStats,
        level: NonZeroU8,
        is_mega_gnar: bool,
    ) -> BasicStats {
        match self {
            ChampionId::Gnar if is_mega_gnar => {
                core::hint::cold_path();
                stats.mega_gnar_base_stats(level)
            }
            _ => stats.base_stats(level),
        }
    }

    /// Base stats including the base health that `game_map` grants
    pub const fn map_base_stats(
        &self,
        level: NonZeroU8,
        is_mega_gnar: bool,
        game_map: GameMap,
    ) -> BasicStats {
        let mut stats = self.base_stats_on(level, is_mega_gnar, game_map);
        let attack_type = self.effective_attack_type(is_mega_gnar);

        stats.max_health += game_map.base_health(attack_type, level.get());
        stats
    }

    pub(crate) const fn map_damage_modifier(&self, enemy_id: &Self, game_map: GameMap) -> f32 {
        let WikiModifiers {
            ofa,
            usb,
            aram,
            ar,
            nb,
            swift,
            urf,
        } = self.data().modifiers;

        let WikiModifiers {
            ofa: e_ofa,
            usb: e_usb,
            aram: e_aram,
            ar: e_ar,
            nb: e_nb,
            swift: e_swift,
            urf: e_urf,
        } = enemy_id.data().modifiers;

        match game_map {
            GameMap::OneForAll => {
                core::hint::cold_path();
                ofa.damage_dealt * e_ofa.damage_taken
            }
            GameMap::UnsealedSpellbook => {
                core::hint::cold_path();
                usb.damage_dealt * e_usb.damage_taken
            }
            GameMap::Aram | GameMap::AramMayhem => aram.damage_dealt * e_aram.damage_taken,
            GameMap::Arena => ar.damage_dealt * e_ar.damage_taken,
            GameMap::NexusBlitz => {
                core::hint::cold_path();
                nb.damage_dealt * e_nb.damage_taken
            }
            GameMap::SwiftPlay => swift.damage_dealt * e_swift.damage_taken,
            GameMap::Urf => {
                core::hint::cold_path();
                urf.damage_dealt * e_urf.damage_taken
            }
            _ => 1.0,
        }
    }
}

impl BasicStats {
    /// Infers the champion's base stats at a given level. `is_mega_gnar` is valid only
    /// when `champion_id` is [`ChampionId::Gnar`], otherwise it has no effect.
    pub const fn base_stats(champion_id: ChampionId, level: NonZeroU8, is_mega_gnar: bool) -> Self {
        champion_id.base_stats(level, is_mega_gnar)
    }

    pub const fn simple(&self) -> SimpleStats {
        SimpleStats {
            armor: self.armor,
            max_health: self.max_health,
            magic_resist: self.magic_resist,
        }
    }

    pub const fn bonus_stats(&self, base_stats: Self) -> Self {
        Self {
            armor: self.armor - base_stats.armor,
            attack_damage: self.attack_damage - base_stats.attack_damage,
            attack_speed: self.attack_speed - base_stats.attack_speed,
            magic_resist: self.magic_resist - base_stats.magic_resist,
            max_health: self.max_health - base_stats.max_health,
            max_mana: self.max_mana - base_stats.max_mana,
        }
    }
}

impl EnemyStats {
    /// Ratio of the maximum health that is missing, see [`formulas::missing_health_ratio`]
    pub const fn missing_health_ratio(&self) -> f32 {
        formulas::missing_health_ratio(self.current_health, self.max_health)
    }

    pub const fn bonus_stats(&self, base_stats: SimpleStats) -> SimpleStats {
        SimpleStats {
            armor: self.armor - base_stats.armor,
            max_health: self.max_health - base_stats.max_health,
            magic_resist: self.magic_resist - base_stats.magic_resist,
        }
    }
}

impl PlayerStats {
    /// Ratio of the maximum health that is missing, see [`formulas::missing_health_ratio`]
    pub const fn missing_health_ratio(&self) -> f32 {
        formulas::missing_health_ratio(self.current_health, self.max_health)
    }

    /// Add raw item stats to live totals, applying dragons only to new stats.
    pub const fn with_item_stats(&self, item: ItemId, dragons: Dragons, game_map: GameMap) -> Self {
        self.with_item_stats_with_multipliers(
            item,
            formulas::fire_dragon_mult(dragons.ally.fire),
            formulas::earth_dragon_mult(dragons.ally.earth),
            game_map,
        )
    }

    /// Apply item deltas using dragon multipliers shared by a simulation batch.
    pub(crate) const fn with_item_stats_with_multipliers(
        &self,
        item: ItemId,
        fire: f32,
        earth: f32,
        game_map: GameMap,
    ) -> Self {
        self.with_purchase_stats(item, &[], fire, earth, game_map)
    }

    /// Stats that the items owned before a purchase give: the ones it kept and the ones
    /// it `consumed`
    const fn of_items(kept: &[ItemId], consumed: &[ItemId], game_map: GameMap) -> Self {
        let mut stats = Self::default();

        stats.get_item_bonus_stats(kept, &mut 0.0, game_map);
        stats.get_item_bonus_stats(consumed, &mut 0.0, game_map);
        stats
    }

    /// Stats after buying `item`, without those of the owned items it `consumed`,
    /// see [`ItemId::consume_components`]
    pub(crate) const fn with_purchase_stats(
        &self,
        item: ItemId,
        consumed: &[ItemId],
        fire: f32,
        earth: f32,
        game_map: GameMap,
    ) -> Self {
        let mut added = PlayerStats::default();

        // A simulated purchase keeps the observed movement speed
        added.get_item_bonus_stats(&[item], &mut 0.0, game_map);

        let this = match consumed.len() {
            0 => *self,
            _ => {
                core::hint::cold_path();
                self.without_items(consumed, fire, earth, game_map)
            }
        };

        this.with_added(added, fire, earth)
    }

    /// Removes the stats of owned `items`. Percent penetration combines
    /// multiplicatively, so it is undone with the inverse
    const fn without_items(
        &self,
        items: &[ItemId],
        fire: f32,
        earth: f32,
        game_map: GameMap,
    ) -> Self {
        let mut removed = PlayerStats::default();

        removed.get_item_bonus_stats(items, &mut 0.0, game_map);

        Self {
            ability_power: self.ability_power - removed.ability_power * fire,
            attack_damage: self.attack_damage - removed.attack_damage * fire,
            armor: self.armor - removed.armor * earth,
            magic_resist: self.magic_resist - removed.magic_resist * earth,
            max_health: self.max_health - removed.max_health,
            current_health: self.current_health - removed.max_health,
            max_mana: self.max_mana - removed.max_mana,
            current_mana: self.current_mana - removed.max_mana,
            attack_speed: self.attack_speed - removed.attack_speed,
            crit_chance: (self.crit_chance - removed.crit_chance).max(0.0),
            crit_damage: self.crit_damage - removed.crit_damage,
            life_steal: self.life_steal - removed.life_steal,
            omnivamp: self.omnivamp - removed.omnivamp,
            heal_shield_power: self.heal_shield_power - removed.heal_shield_power,
            armor_penetration_flat: self.armor_penetration_flat - removed.armor_penetration_flat,
            magic_penetration_flat: self.magic_penetration_flat - removed.magic_penetration_flat,
            armor_penetration_percent: formulas::decompose_percentage(
                self.armor_penetration_percent,
                removed.armor_penetration_percent,
            ),
            magic_penetration_percent: formulas::decompose_percentage(
                self.magic_penetration_percent,
                removed.magic_penetration_percent,
            ),
            ..*self
        }
    }

    const fn with_added(&self, added: PlayerStats, fire: f32, earth: f32) -> Self {
        Self {
            ability_power: self.ability_power + added.ability_power * fire,
            attack_damage: self.attack_damage + added.attack_damage * fire,
            armor: self.armor + added.armor * earth,
            magic_resist: self.magic_resist + added.magic_resist * earth,
            max_health: self.max_health + added.max_health,
            max_mana: self.max_mana + added.max_mana,
            attack_speed: self.attack_speed + added.attack_speed,
            crit_chance: (self.crit_chance + added.crit_chance).clamp(0.0, 100.0),
            crit_damage: self.crit_damage + added.crit_damage,
            life_steal: self.life_steal + added.life_steal,
            omnivamp: self.omnivamp + added.omnivamp,
            heal_shield_power: self.heal_shield_power + added.heal_shield_power,
            armor_penetration_flat: self.armor_penetration_flat + added.armor_penetration_flat,
            magic_penetration_flat: self.magic_penetration_flat + added.magic_penetration_flat,
            armor_penetration_percent: formulas::compose_percentage(
                self.armor_penetration_percent,
                added.armor_penetration_percent,
            ),
            magic_penetration_percent: formulas::compose_percentage(
                self.magic_penetration_percent,
                added.magic_penetration_percent,
            ),
            ..*self
        }
    }

    pub const fn bonus_stats(&self, base_stats: BasicStats) -> BasicStats {
        BasicStats {
            armor: self.armor - base_stats.armor,
            attack_damage: self.attack_damage - base_stats.attack_damage,
            attack_speed: self.attack_speed - base_stats.attack_speed,
            magic_resist: self.magic_resist - base_stats.magic_resist,
            max_health: self.max_health - base_stats.max_health,
            max_mana: self.max_mana - base_stats.max_mana,
        }
    }
}

impl<T> DamageKind<T> {
    /// Receives a bitset of damaging items or runes and a function that returns
    /// all metadata and closures for each element
    pub fn new<const N: usize>(
        bitset: &BitSetArray<N>,
        attack_type: AttackType,
        f: impl Fn(u32, AttackType) -> (TypeMetadata<T>, [Closure; 2]),
    ) -> Self {
        let count = bitset.count_const() as usize;
        let mut metadata = Box::new_uninit_slice(count);
        let mut closures = Box::new_uninit_slice(count << 1);

        unsafe {
            for (i, j) in bitset.iter_const().enumerate() {
                let (meta, slice) = f(j, attack_type);
                let base = i << 1;

                closures.get_unchecked_mut(base).write(slice[0]);
                closures.get_unchecked_mut(base + 1).write(slice[1]);
                metadata.get_unchecked_mut(i).write(meta);
            }

            Self {
                metadata: metadata.assume_init(),
                closures: closures.assume_init(),
            }
        }
    }
}

impl<T: ValueId> DamageKind<T> {
    pub fn kind(bitset: &BitSet, attack_type: AttackType) -> Self {
        Self::new(bitset, attack_type, |i, attack_type| {
            let Ok(this) = T::try_from(i as _) else {
                panic!("the bitset holds a position of no variant")
            };

            (this.metadata(), *this.closures(attack_type))
        })
    }
}

pub const fn get_damaging_runes(input: &[RuneId]) -> BitSet {
    let mut out = BitSet::EMPTY;
    let mut i = 0;

    while i < input.len() {
        let rune = input[i] as _;

        if RuneId::DAMAGING.contains_const(rune) {
            out.insert_const(rune);
        }

        i += 1;
    }

    out
}

/// Converts a slice of [`ItemId`] into a [`ItemsBitSet`], removing the ones that
/// do not deal any damage
pub const fn get_damaging_items(input: &[ItemId]) -> BitSet {
    let mut out = BitSet::EMPTY;
    let mut i = 0;

    while i < input.len() {
        let item = input[i] as _;

        if ItemId::DAMAGING.contains_const(item) {
            out.insert_const(item);
        }

        i += 1;
    }

    out
}

/// Takes information about the current enemy and returns a struct that represents
/// all the useful information we should infer from the current enemy state. This
/// will be used to create a struct [`Ctx`] that will be used to evaluate
/// the closures of the current champion. Champion and item specific bonus stats
/// are applied in this function
impl EnemyState<'_> {
    pub const fn full_state(&self, shred: ResistShred) -> EnemyFullState {
        let EnemyState {
            current_stats,
            base_stats,
            items,
            stacks,
            champion_id,
            earth_dragons,
            level,
            item_exceptions,
            game_map,
            target_kind,
        } = *self;

        // Health granted by the map is base health, so it is part of the base
        // stats whether the totals are supplied or inferred
        let attack_type = champion_id.data().attack_type;
        let mut base_stats = base_stats;
        let mut e_modifiers = const { DamageModifiers::default() };

        base_stats.max_health += game_map.base_health(attack_type, level.get());

        let ResistShred {
            armor_penetration_flat,
            armor_penetration_percent,
            magic_penetration_flat,
            magic_penetration_percent,
        } = shred;

        if matches!(champion_id, ChampionId::Kassadin) {
            e_modifiers.magic_mod *= 1.0 - champions::kassadin::VOID_STONE_MAGIC_REDUCTION;
        }

        // Supplied totals already include stat passives and dragons. Keep inference
        // confined to None; defensive modifiers and item flags apply to both paths.
        let e_current_stats = match current_stats {
            Some(s) => s,
            None => {
                let mut e_default_stats = base_stats;
                let (mode_armor, mode_magic_resist) =
                    game_map.bonus_resists(attack_type, level.get());

                e_default_stats.armor += mode_armor;
                e_default_stats.magic_resist += mode_magic_resist;

                // Before the dragons, which multiply it as the rest of his armor
                if matches!(champion_id, ChampionId::Thresh) {
                    core::hint::cold_path();
                    e_default_stats.armor += champions::thresh::SOUL_ARMOR * stacks as f32;
                }

                let bonus_mana = e_default_stats.infer_stats(items, earth_dragons, game_map);
                // Warmog's Vitality only scales the health granted by items, which
                // also includes the health that Awe converts from mana below
                let mut item_health = e_default_stats.max_health - base_stats.max_health;
                let mut has_warmogs = false;
                let mut i = 0;

                while i < items.len() {
                    match items[i] {
                        ItemId::WintersApproach => {
                            core::hint::cold_path();

                            let awe =
                                items::winters_approach::awe_bonus_mana_ratio(game_map.mode())
                                    * bonus_mana;

                            e_default_stats.max_health += awe;
                            item_health += awe;
                        }
                        ItemId::Fimbulwinter => {
                            core::hint::cold_path();

                            let awe = items::fimbulwinter::awe_bonus_mana_ratio(game_map.mode())
                                * bonus_mana;

                            e_default_stats.max_health += awe;
                            item_health += awe;
                        }
                        ItemId::WarmogsArmor => {
                            core::hint::cold_path();
                            has_warmogs = true
                        }
                        _ => {}
                    }

                    i += 1;
                }

                // Warmog's waits for every conversion of Awe, in any order
                if has_warmogs {
                    core::hint::cold_path();

                    e_default_stats.max_health +=
                        items::warmogs_armor::WARMOGS_VITALITY_BONUS_HEALTH_RATIO * item_health;
                }

                // Dragonheart and Demon King's Crown increase the total stats,
                // so they apply after Warmog's
                let total_stats_modifier = ValueException::total_stats_modifier(item_exceptions);

                e_default_stats.max_health *= total_stats_modifier;
                e_default_stats.armor *= total_stats_modifier;
                e_default_stats.magic_resist *= total_stats_modifier;

                match champion_id {
                    ChampionId::Swain => {
                        e_default_stats.max_health +=
                            champions::swain::SOUL_FRAGMENT_HEALTH * stacks as f32;
                    }
                    ChampionId::Chogath => {
                        // Feast grants bonus health per stack based on its rank
                        let hp_per_stack = match level.get() {
                            ..6 => 0.0,
                            6..11 => champions::chogath::FEAST_HEALTH_PER_STACK[0],
                            11..16 => champions::chogath::FEAST_HEALTH_PER_STACK[1],
                            16.. => champions::chogath::FEAST_HEALTH_PER_STACK[2],
                        };

                        e_default_stats.max_health += stacks as f32 * hp_per_stack;
                    }
                    ChampionId::Sion => {
                        e_default_stats.max_health += stacks as f32;
                    }
                    // His bonus health turns into attack damage
                    ChampionId::Pyke => e_default_stats.max_health = base_stats.max_health,
                    ChampionId::Vladimir => {
                        let mut bonus_stats = PlayerStats::default();

                        bonus_stats.get_item_bonus_stats(items, &mut 0.0, game_map);

                        let bonus_health = e_default_stats.max_health - base_stats.max_health;
                        let mut amplifier = 1.0;
                        let mut ap_per_health = 0.0;
                        let mut i = 0;

                        while i < items.len() {
                            match items[i] {
                                ItemId::RabadonsDeathcap => {
                                    amplifier += items::rabadons_deathcap::MAGICAL_OPUS_AP_AMPLIFIER
                                }
                                ItemId::WoogletsWitchcap => {
                                    amplifier += items::wooglets_witchcap::MAGICAL_OPUS_AP_AMPLIFIER
                                }
                                ItemId::Riftmaker => {
                                    ap_per_health +=
                                        items::riftmaker::VOID_INFUSION_BONUS_HEALTH_RATIO
                                }
                                _ => {}
                            }

                            i += 1;
                        }

                        let (_, health) = formulas::crimson_pact(
                            bonus_stats.ability_power + ap_per_health * bonus_health,
                            bonus_health,
                            amplifier,
                            ap_per_health,
                            1.0,
                        );

                        e_default_stats.max_health += health;
                    }
                    ChampionId::Ornn => {
                        use champions::ornn::{
                            MASTER_CRAFTSMAN_BASE_BONUS, MASTER_CRAFTSMAN_MAX_BONUS,
                            MASTER_CRAFTSMAN_UPGRADE_BONUS,
                        };

                        // Starts game with +10% bonus armor/mr/hp already
                        // After level 13, player will start upgrading items
                        // At level 18, the maximum bonus must have been reached
                        // For every upgrade, a +4% bonus is applied.
                        // #![manual_impl]
                        let upgrades = level.get().saturating_sub(12) as f32;
                        let ornn_resist_multiplier = 1.0
                            + (MASTER_CRAFTSMAN_BASE_BONUS
                                + upgrades * MASTER_CRAFTSMAN_UPGRADE_BONUS)
                                .min(MASTER_CRAFTSMAN_MAX_BONUS);

                        // Master Craftsman only scales bonus stats
                        e_default_stats.armor = base_stats.armor
                            + (e_default_stats.armor - base_stats.armor) * ornn_resist_multiplier;

                        e_default_stats.magic_resist = base_stats.magic_resist
                            + (e_default_stats.magic_resist - base_stats.magic_resist)
                                * ornn_resist_multiplier;

                        e_default_stats.max_health = base_stats.max_health
                            + (e_default_stats.max_health - base_stats.max_health)
                                * ornn_resist_multiplier;
                    }
                    ChampionId::Poppy => {
                        // Inferred enemies are at full health, so the bonus is
                        // never doubled by her being at low health
                        const MULTIPLIER: f32 = 1.0 + champions::poppy::STUBBORN_TO_A_FAULT_RESISTS;

                        e_default_stats.armor *= MULTIPLIER;
                        e_default_stats.magic_resist *= MULTIPLIER;
                    }
                    ChampionId::Malphite => {
                        // W rank by level, assuming it is maxed last
                        // #![manual_impl]
                        let w_rank = match level.get() {
                            ..3 => 0,
                            3..14 => 1,
                            14 => 2,
                            15..17 => 3,
                            17 => 4,
                            18.. => 5,
                        };

                        let malphite_resist_multiplier = match w_rank {
                            0 => 1.0,
                            _ => 1.0 + champions::malphite::THUNDERCLAP_BONUS_ARMOR[w_rank - 1],
                        };

                        e_default_stats.armor *= malphite_resist_multiplier;
                    }
                    _ => {}
                }

                EnemyStats {
                    armor: e_default_stats.armor,
                    current_health: e_default_stats.max_health,
                    magic_resist: e_default_stats.magic_resist,
                    max_health: e_default_stats.max_health,
                }
            }
        };

        let armor_values = ResistValue::new(
            armor_penetration_percent,
            armor_penetration_flat,
            e_current_stats.armor,
            target_kind.accepts_negative_resists(),
        );

        let magic_values = ResistValue::new(
            magic_penetration_percent,
            magic_penetration_flat,
            e_current_stats.magic_resist,
            target_kind.accepts_negative_resists(),
        );

        let e_bonus_stats = e_current_stats.bonus_stats(base_stats);
        let mut origin = BitSet::EMPTY;
        let mut i = 0;

        while i < items.len() {
            origin.insert_const(items[i] as _);
            i += 1;
        }

        EnemyFullState {
            current_stats: e_current_stats,
            bonus_stats: e_bonus_stats,
            modifiers: e_modifiers,
            armor_values,
            magic_values,
            steelcaps: has_item(&origin, [ItemId::PlatedSteelcaps, ItemId::ArmoredAdvance]),
            rocksolid: has_item(&origin, [ItemId::WardensMail]),
            randuin: has_item(&origin, [ItemId::RanduinsOmen]),
            target_kind,
        }
    }
}

impl SelfState {
    /// Construct a new [`Ctx`] type that can be used to evaluate any champion's
    /// closures and get their intermediary damage values, before applying the reductions
    /// from armor and magic resist. See [`Closure`] for more details about those
    /// functions
    pub const fn ctx(&self, e_state: &EnemyFullState, game_map: GameMap) -> Ctx {
        Ctx::new(&self.ctx_attacker(game_map), &e_state.ctx_target())
    }

    /// Part of [`Ctx`] that comes from this state, the same against every target.
    /// `game_map` selects the closures that a game mode changes
    pub(crate) const fn ctx_attacker(&self, game_map: GameMap) -> CtxAttacker {
        let SelfState {
            stacks,
            bonus_move_speed,
            bonus_attack_speed_ratio,
            ability_levels,
            current_stats:
                PlayerStats {
                    ability_power,
                    armor,
                    armor_penetration_flat,
                    armor_penetration_percent,
                    attack_damage,
                    attack_speed,
                    crit_chance,
                    crit_damage,
                    current_health,
                    magic_penetration_flat,
                    magic_penetration_percent,
                    magic_resist,
                    max_health,
                    max_mana,
                    current_mana,
                    ..
                },
            base_stats:
                BasicStats {
                    armor: base_armor,
                    max_health: base_health,
                    attack_damage: base_ad,
                    magic_resist: base_magic_resist,
                    max_mana: base_mana,
                    attack_speed: base_attack_speed,
                },
            level,
            adaptive_type,
            infinity_edge,
            ..
        } = *self;

        CtxAttacker {
            bonus_attack_speed_ratio,
            ability_levels,
            level: level.get() as _,
            base_health,
            base_ad,
            base_armor,
            base_attack_speed,
            base_magic_resist,
            base_mana,
            armor_penetration_flat,
            armor_penetration_percent: types::Percent::new(armor_penetration_percent),
            magic_penetration_flat,
            magic_penetration_percent: types::Percent::new(magic_penetration_percent),
            max_mana,
            current_mana,
            max_health,
            current_health,
            armor,
            magic_resist,
            crit_chance: types::Percent::new(crit_chance),
            crit_damage: types::CritDamage::new(crit_damage),
            attack_speed,
            ability_power,
            attack_damage,
            stacks,
            bonus_move_speed,
            flags: CtxFlags::attacker(adaptive_type, infinity_edge),
            map: game_map.mode(),
        }
    }

    /// Estimate a purchase from observed live stats rather than replacing them
    /// with inferred totals. Unknown stacks and temporary effects remain observed.
    /// The attack speed of runes, which Jhin's stats don't show, is taken as none
    pub const fn simulated_purchase(
        &self,
        item: ItemId,
        owned: &[ItemId],
        champion: ChampionId,
        dragons: Dragons,
        game_map: GameMap,
    ) -> Self {
        self.simulated_purchase_with_multipliers(
            item,
            owned,
            &[],
            champion,
            0.0,
            formulas::fire_dragon_mult(dragons.ally.fire),
            formulas::earth_dragon_mult(dragons.ally.earth),
            game_map,
        )
    }

    /// Prepare a purchase using dragon multipliers shared by all candidates.
    /// `owned` are the items kept after the purchase, and `consumed` the owned
    /// components it used up, whose stats are removed, see
    /// [`ItemId::consume_components`]. `rune_attack_speed` is the percent that the runes
    /// give, which only Jhin reads
    #[allow(clippy::too_many_arguments)]
    pub(crate) const fn simulated_purchase_with_multipliers(
        &self,
        item: ItemId,
        owned: &[ItemId],
        consumed: &[ItemId],
        champion: ChampionId,
        rune_attack_speed: f32,
        fire: f32,
        earth: f32,
        game_map: GameMap,
    ) -> Self {
        let observed = self.current_stats;
        let kept_ap = ApPassives::new(champion, self.stacks).with_items(owned, game_map);
        let owned_ap = kept_ap.with_items(consumed, game_map);

        // Passives that turn some stats into others are undone here, as the observed stats
        // include them, and apply again to the stats after the purchase
        let mut current = observed;
        let mut owned_attack_speed = rune_attack_speed;

        match champion {
            ChampionId::Jhin => {
                core::hint::cold_path();

                // His own attack speed is fixed, so it doesn't show the one of his items
                owned_attack_speed += PlayerStats::of_items(owned, consumed, game_map).attack_speed;
                current.attack_damage *= fire
                    / (fire
                        + formulas::every_moment_matters(
                            self.level.get(),
                            observed.crit_chance,
                            owned_attack_speed,
                        ));
            }
            // His maximum health doesn't show the one of his items
            ChampionId::Pyke => {
                core::hint::cold_path();
                current.max_health += PlayerStats::of_items(owned, consumed, game_map).max_health;
            }
            ChampionId::Vladimir => {
                core::hint::cold_path();

                let (ability_power, bonus_health) = formulas::undo_crimson_pact(
                    observed.ability_power / fire,
                    observed.max_health - self.base_stats.max_health,
                    owned_ap.amplifier,
                    owned_ap.per_health,
                    fire,
                );

                current.ability_power = ability_power * fire;
                current.max_health = self.base_stats.max_health + bonus_health;
            }
            ChampionId::Ryze => {
                core::hint::cold_path();

                let (ability_power, max_mana) = formulas::undo_arcane_mastery(
                    observed.ability_power / fire,
                    observed.max_mana,
                    owned_ap.amplifier,
                    owned_ap.per_mana,
                    fire,
                );

                current.ability_power = ability_power * fire;
                current.max_mana = max_mana;
            }
            _ => {}
        }

        let mut stats = current.with_purchase_stats(item, consumed, fire, earth, game_map);
        let added_attack_speed = stats.attack_speed - current.attack_speed;

        // Mana items give Sett, whose resource is Grit, no mana for Awe to convert
        if matches!(champion, ChampionId::Sett) {
            core::hint::cold_path();
            stats.max_mana = current.max_mana;
            stats.current_mana = current.current_mana;
        }

        let data = champion.data();

        // Item attack speed is a percent bonus, while live attack_speed is attacks/sec.
        let total_attack_speed = match champion.map_stats(game_map) {
            Some(map_stats) => map_stats.total_attack_speed,
            None => 1.0,
        };

        stats.attack_speed = current.attack_speed
            + champion.stats_on(game_map).attack_speed_ratio * added_attack_speed / 100.0
                * total_attack_speed;

        let mut already_owned = false;
        let mut i = 0;

        while i < owned.len() {
            if owned[i] as u16 == item as u16 {
                already_owned = true;
                break;
            }

            i += 1;
        }

        let added_mana = stats.max_mana - current.max_mana;

        // Existing conversion passives also benefit from the candidate's stats.
        i = 0;

        while i < owned.len() {
            let existing = owned[i];

            match existing {
                ItemId::WintersApproach => {
                    core::hint::cold_path();

                    stats.max_health +=
                        items::winters_approach::awe_bonus_mana_ratio(game_map.mode()) * added_mana
                }
                ItemId::Fimbulwinter => {
                    core::hint::cold_path();

                    stats.max_health +=
                        items::fimbulwinter::awe_bonus_mana_ratio(game_map.mode()) * added_mana
                }
                _ => {}
            }

            i += 1;
        }

        if !already_owned {
            match item {
                ItemId::WintersApproach => {
                    core::hint::cold_path();

                    stats.max_health +=
                        items::winters_approach::awe_bonus_mana_ratio(game_map.mode())
                            * (stats.max_mana - self.base_stats.max_mana)
                }
                ItemId::Fimbulwinter => {
                    core::hint::cold_path();

                    stats.max_health += items::fimbulwinter::awe_bonus_mana_ratio(game_map.mode())
                        * (stats.max_mana - self.base_stats.max_mana)
                }
                _ => {}
            }
        }

        // Amplify the entire added health, including mana converted above.
        i = 0;

        while i < owned.len() {
            let existing = owned[i];

            if matches!(existing, ItemId::WarmogsArmor) {
                core::hint::cold_path();

                stats.max_health += items::warmogs_armor::WARMOGS_VITALITY_BONUS_HEALTH_RATIO
                    * (stats.max_health - current.max_health);
            }

            i += 1;
        }

        // Observed health doesn't tell which part came from items, so the whole
        // bonus health is amplified
        if !already_owned && matches!(item, ItemId::WarmogsArmor) {
            core::hint::cold_path();

            stats.max_health += items::warmogs_armor::WARMOGS_VITALITY_BONUS_HEALTH_RATIO
                * (stats.max_health - self.base_stats.max_health);
        }

        let health_delta = stats.max_health - current.max_health;
        let mut added_ap = 0.0;
        let mut added_ad = 0.0;
        let mut owns_bloodmail = false;

        i = 0;

        while i < owned.len() {
            let existing = owned[i];

            match existing {
                ItemId::Riftmaker => {
                    added_ap += items::riftmaker::VOID_INFUSION_BONUS_HEALTH_RATIO * health_delta
                }
                ItemId::ArchangelsStaff => {
                    added_ap +=
                        items::archangels_staff::awe_bonus_mana_ratio(game_map.mode()) * added_mana
                }
                ItemId::SeraphsEmbrace => {
                    added_ap +=
                        items::seraphs_embrace::awe_bonus_mana_ratio(game_map.mode()) * added_mana
                }
                ItemId::Manamune => added_ad += items::manamune::AWE_MAX_MANA_RATIO * added_mana,
                ItemId::Muramana => added_ad += items::muramana::AWE_MAX_MANA_RATIO * added_mana,
                ItemId::OverlordsBloodmail => {
                    core::hint::cold_path();

                    owns_bloodmail = true;
                    added_ad +=
                        items::overlords_bloodmail::tyranny_bonus_health_ratio(game_map.mode())
                            * health_delta
                }
                _ => {}
            }

            i += 1;
        }

        if !already_owned {
            let bonus_health = stats.max_health - self.base_stats.max_health;
            let bonus_mana = stats.max_mana - self.base_stats.max_mana;

            match item {
                ItemId::Riftmaker => {
                    added_ap += items::riftmaker::VOID_INFUSION_BONUS_HEALTH_RATIO * bonus_health
                }
                // Purchases do not change the flat missing health, so an owned
                // Demonic Embrace keeps the ability power already observed
                ItemId::DemonicEmbrace => {
                    core::hint::cold_path();

                    added_ap +=
                        formulas::get_sinister_pact(observed.max_health - observed.current_health)
                }
                ItemId::ArchangelsStaff => {
                    added_ap +=
                        items::archangels_staff::awe_bonus_mana_ratio(game_map.mode()) * bonus_mana
                }
                ItemId::SeraphsEmbrace => {
                    added_ap +=
                        items::seraphs_embrace::awe_bonus_mana_ratio(game_map.mode()) * bonus_mana
                }
                ItemId::Manamune => {
                    added_ad += items::manamune::AWE_MAX_MANA_RATIO * stats.max_mana
                }
                ItemId::Muramana => {
                    added_ad += items::muramana::AWE_MAX_MANA_RATIO * stats.max_mana
                }
                ItemId::OverlordsBloodmail => {
                    core::hint::cold_path();

                    added_ad +=
                        items::overlords_bloodmail::tyranny_bonus_health_ratio(game_map.mode())
                            * bonus_health
                }
                _ => {}
            }
        }

        // All of his bonus health turns into attack damage
        if matches!(champion, ChampionId::Pyke) {
            core::hint::cold_path();

            added_ad += champions::pyke::DROWNED_ONES_BONUS_HEALTH_RATIO * health_delta;
            stats.max_health = observed.max_health;
            stats.current_health = observed.current_health;
        }

        stats.ability_power += added_ap * fire;
        stats.attack_damage += added_ad * fire;

        // Retribution grants a ratio of the attack damage from other sources.
        // Observed attack damage already includes it when Bloodmail is owned,
        // so only the attack damage added by the purchase is amplified
        if owns_bloodmail || matches!(item, ItemId::OverlordsBloodmail) {
            core::hint::cold_path();

            let retribution = 1.0
                + formulas::get_bloodmail_retribution(observed.missing_health_ratio(), game_map);

            stats.attack_damage = match owns_bloodmail {
                true => {
                    current.attack_damage
                        + (stats.attack_damage - current.attack_damage) * retribution
                }
                false => stats.attack_damage * retribution,
            };
        }

        if matches!(champion, ChampionId::Jhin) {
            core::hint::cold_path();

            stats.attack_damage *= (fire
                + formulas::every_moment_matters(
                    self.level.get(),
                    stats.crit_chance,
                    owned_attack_speed + added_attack_speed,
                ))
                / fire;
        }

        let ap = match already_owned {
            true => kept_ap,
            false => kept_ap.with_items(&[item], game_map),
        };

        match champion {
            ChampionId::Vladimir => {
                core::hint::cold_path();

                let (ability_power, bonus_health) = formulas::crimson_pact(
                    stats.ability_power / fire,
                    stats.max_health - self.base_stats.max_health,
                    ap.amplifier,
                    ap.per_health,
                    fire,
                );

                stats.ability_power = ability_power * fire;
                stats.max_health += bonus_health;
            }
            ChampionId::Ryze => {
                core::hint::cold_path();

                let (ability_power, mana) = formulas::arcane_mastery(
                    stats.ability_power / fire,
                    stats.max_mana,
                    ap.amplifier,
                    ap.per_mana,
                    fire,
                );

                stats.ability_power = ability_power * fire;
                stats.max_mana += mana;
            }
            // The observed ability power is already amplified by the owned items
            _ => {
                stats.ability_power = current.ability_power * (ap.amplifier / owned_ap.amplifier)
                    + (stats.ability_power - current.ability_power) * ap.amplifier
            }
        }

        // Sett's resource is Grit, which mana doesn't raise. Its cap grows with
        // his maximum health, and the Grit he holds stays as observed
        if matches!(champion, ChampionId::Sett) {
            core::hint::cold_path();

            stats.max_mana +=
                champions::sett::GRIT_MAX_HEALTH_RATIO * (stats.max_health - current.max_health);
        }

        let bonus_stats = stats.bonus_stats(self.base_stats);
        let adaptive_type =
            match AdaptiveType::try_infer(bonus_stats.attack_damage, stats.ability_power) {
                Some(value) => value,
                None => data.adaptive_type,
            };

        Self {
            bonus_attack_speed_ratio: champion
                .stats_on(game_map)
                .bonus_attack_speed_ratio(stats.attack_speed),
            current_stats: stats,
            adaptive_type,
            infinity_edge: self.infinity_edge || matches!(item, ItemId::InfinityEdge),
            ..*self
        }
    }
}

/// What raises the ability power of a build after every item is added
#[derive(Clone, Copy, Debug)]
struct ApPassives {
    /// Percent amplifiers add up
    amplifier: f32,
    /// Ability power for each bonus health and bonus mana. The champions that gain those
    /// stats from ability power repeat it
    per_health: f32,
    per_mana: f32,
}

impl ApPassives {
    const fn new(champion: ChampionId, stacks: f32) -> Self {
        use champions::syndra::{TRANSCENDENCE_AP_AMPLIFIER, TRANSCENDENCE_STACKS};

        Self {
            amplifier: match champion {
                ChampionId::Syndra if stacks >= TRANSCENDENCE_STACKS => {
                    1.0 + TRANSCENDENCE_AP_AMPLIFIER
                }
                _ => 1.0,
            },
            per_health: 0.0,
            per_mana: 0.0,
        }
    }

    const fn with_items(mut self, items: &[ItemId], game_map: GameMap) -> Self {
        let mode = game_map.mode();
        let mut i = 0;

        while i < items.len() {
            match items[i] {
                ItemId::RabadonsDeathcap => {
                    self.amplifier += items::rabadons_deathcap::MAGICAL_OPUS_AP_AMPLIFIER
                }
                ItemId::WoogletsWitchcap => {
                    self.amplifier += items::wooglets_witchcap::MAGICAL_OPUS_AP_AMPLIFIER
                }
                ItemId::Riftmaker => {
                    self.per_health += items::riftmaker::VOID_INFUSION_BONUS_HEALTH_RATIO
                }
                ItemId::ArchangelsStaff => {
                    self.per_mana += items::archangels_staff::awe_bonus_mana_ratio(mode)
                }
                ItemId::SeraphsEmbrace => {
                    self.per_mana += items::seraphs_embrace::awe_bonus_mana_ratio(mode)
                }
                _ => {}
            }

            i += 1;
        }

        self
    }
}

impl EnemyFullState {
    /// Current health from its share of the maximum, see [`KnownEnemy::health_ratio`].
    /// NaN is as not knowing it
    pub(crate) const fn with_health_ratio(mut self, ratio: f32) -> Self {
        if !ratio.is_nan() {
            self.current_stats.current_health =
                self.current_stats.max_health * ratio.clamp(0.0, 1.0);
        }

        self
    }

    pub(crate) const fn with_shred(mut self, shred: ResistShred) -> Self {
        let accept_negatives = self.target_kind.accepts_negative_resists();

        self.armor_values = ResistValue::new(
            shred.armor_penetration_percent,
            shred.armor_penetration_flat,
            self.current_stats.armor,
            accept_negatives,
        );

        self.magic_values = ResistValue::new(
            shred.magic_penetration_percent,
            shred.magic_penetration_flat,
            self.current_stats.magic_resist,
            accept_negatives,
        );

        self
    }

    pub const fn ctx(&self, self_state: &SelfState, game_map: GameMap) -> Ctx {
        self_state.ctx(self, game_map)
    }

    /// Multiplier of the attacker's runes that depend on the health of this enemy
    /// champion: [`RuneId::CoupDeGrace`] below its health threshold and
    /// [`RuneId::CutDown`] above it. Monsters are not affected by these runes
    pub const fn rune_damage_modifier(&self, owned_runes: &[RuneId]) -> f32 {
        use crate::libgen::runes::{coup_de_grace, cut_down};

        if !matches!(self.target_kind, crate::TargetKind::Champion) {
            return 1.0;
        }

        let health_ratio = self.health_ratio();
        let mut modifier = 1.0;
        let mut i = 0;

        while i < owned_runes.len() {
            match owned_runes[i] {
                RuneId::CoupDeGrace if health_ratio < coup_de_grace::HEALTH_THRESHOLD => {
                    modifier *= formulas::COUP_DE_GRACE_BONUS_DAMAGE
                }
                RuneId::CutDown if health_ratio > cut_down::HEALTH_THRESHOLD => {
                    modifier *= formulas::CUT_DOWN_BONUS_DAMAGE
                }
                _ => {}
            }

            i += 1;
        }

        modifier
    }
}

impl EnemyFullState {
    /// Ratio of the maximum health this enemy still has, from `0.0` to `1.0`.
    /// Computed directly so that exact thresholds such as 60% are not lost to rounding
    const fn health_ratio(&self) -> f32 {
        let EnemyStats {
            current_health,
            max_health,
            ..
        } = self.current_stats;

        (current_health / max_health.max(1.0)).clamp(0.0, 1.0)
    }

    /// Multiplier of [`ItemId::LordDominiksRegards`] on every damage, which grows with
    /// the bonus health of an enemy champion. Monsters are not affected
    pub const fn giant_slayer_modifier(&self, owned_items: &[ItemId]) -> f32 {
        use crate::libgen::items::lord_dominiks_regards::*;

        let mut i = 0;

        while i < owned_items.len() {
            if matches!(owned_items[i], ItemId::LordDominiksRegards) {
                let ratio = self.bonus_stats.max_health / GIANT_SLAYER_MAX_BONUS_HEALTH;
                return 1.0 + GIANT_SLAYER_MAX_DAMAGE * ratio.clamp(0.0, 1.0);
            }

            i += 1;
        }

        1.0
    }

    /// Multiplier of [`ItemId::Shadowflame`] on magic and true damage. Cinderbloom
    /// only applies to enemies below its health threshold, so it is `1.0` otherwise
    pub const fn shadowflame_modifier(&self, owned_items: &[ItemId]) -> f32 {
        use crate::libgen::items::shadowflame::CINDERBLOOM_HEALTH_THRESHOLD;

        if self.health_ratio() >= CINDERBLOOM_HEALTH_THRESHOLD {
            return 1.0;
        }

        let mut i = 0;

        while i < owned_items.len() {
            if matches!(owned_items[i], ItemId::Shadowflame) {
                return formulas::SHADOWFLAME_BONUS_DAMAGE;
            }

            i += 1;
        }

        1.0
    }

    /// Part of [`Ctx`] that comes from this target, the same for every attacker state
    pub(crate) const fn ctx_target(&self) -> CtxTarget {
        let EnemyFullState {
            current_stats:
                EnemyStats {
                    armor: enemy_armor,
                    current_health: enemy_current_health,
                    magic_resist: enemy_magic_resist,
                    max_health: enemy_max_health,
                },
            bonus_stats:
                SimpleStats {
                    max_health: enemy_bonus_health,
                    ..
                },
            steelcaps,
            rocksolid,
            randuin,
            target_kind,
            ..
        } = *self;

        CtxTarget {
            enemy_bonus_health,
            enemy_armor,
            enemy_current_health,
            enemy_max_health,
            enemy_magic_resist,
            flags: CtxFlags::target(steelcaps, randuin, rocksolid, target_kind),
        }
    }
}

impl Modifiers {
    /// Inserts ability modifier buffs or debuffs for each individual ability, based on their
    /// letter discriminant: `P`, `Q`, `W`, `E`, `R`.
    pub(crate) const fn ability_id_mod(
        &self,
        ability_id: AbilityId,
        damage_type: DamageType,
    ) -> f32 {
        let Modifiers { damages, abilities } = self;

        damages.modifier(damage_type) * abilities.modifier(ability_id)
    }
}

impl Attacks {
    /// Evaluates the damage of basic attacks, onhit damages and critical strikes.
    /// `basic_attack` is the champion's, see [`Champion::basic_attack`], and reads
    /// the multipliers of `ctx`, which don't include `global_mod`, see
    /// [`DamageModifiers`]. A critical strike multiplies the whole attack
    pub fn new(
        ctx: &Ctx,
        mut onhit_damage: RangeDamage,
        basic_attack: Closure,
        global_mod: f32,
    ) -> Self {
        let basic_attack = basic_attack(ctx) * global_mod;

        // The target's items reduce each hit as a whole, after the crit multiplier
        let critical_strike =
            round(ctx.attack_taken(basic_attack * ctx.crit_damage() / 100.0, true));

        let basic_attack = round(ctx.attack_taken(basic_attack, false));

        onhit_damage.minimum_damage += basic_attack;
        onhit_damage.maximum_damage += critical_strike;

        Self {
            basic_attack,
            critical_strike,
            onhit_damage,
        }
    }
}

/// Confirms that every single metadata array have the same length as the closures array,
/// for every champion. Also, for every item, the melee and range closures should also have
/// the same number of elements inside. If this is not done, some functions in this module
/// will panic or cause undefined behavior
const _: () = {
    let mut i = 0;

    while i < ChampionId::COUNT {
        let champion_id = ChampionId::from_repr(i as _).unwrap();

        let Champion {
            metadata, closures, ..
        } = champion_id.data();

        assert!(metadata.len() == closures.len());
        i += 1;
    }
};

impl DamageTable {
    /// Evaluates one row. The caller may add the candidate pair afterwards via the returned view.
    pub fn fill(
        &mut self,
        r: usize,
        ctx: Ctx,
        data: &DamageEvalData,
        modifiers: Modifiers,
    ) -> DamagesMut<'_> {
        self.fill_with_batch(r, ctx, data, modifiers, None)
    }

    /// Batch specialization: one indirect call for the whole champion.
    pub fn fill_batch(
        &mut self,
        r: usize,
        ctx: Ctx,
        data: &DamageEvalData,
        modifiers: Modifiers,
        batch: AbilityBatch,
    ) -> DamagesMut<'_> {
        self.fill_with_batch(r, ctx, data, modifiers, Some(batch))
    }

    fn fill_with_batch(
        &mut self,
        r: usize,
        ctx: Ctx,
        data: &DamageEvalData,
        modifiers: Modifiers,
        batch: Option<AbilityBatch>,
    ) -> DamagesMut<'_> {
        // Parts of mixed values read the row's multipliers from the context
        let ctx = ctx.with_multipliers(modifiers.damages.multipliers());

        self.set_ctx(r, &ctx, modifiers);

        // excludes the reserved candidate pair
        let n_items = data.items.closures.len();
        let row = self.row_mut(r);
        let mut onhit = const { RangeDamage::default() };

        if let Some(batch) = batch {
            batch(&ctx, modifiers, &mut onhit, row.abilities);
        } else {
            Self::eval_abilities(
                &ctx,
                &mut onhit,
                modifiers,
                data.abilities.metadata,
                data.abilities.closures,
                row.abilities,
            );
        }

        Self::eval(
            &ctx,
            &mut onhit,
            modifiers,
            &data.items.metadata,
            &data.items.closures,
            &mut row.items[..n_items],
            #[cold]
            |_| None,
        );

        Self::eval(
            &ctx,
            &mut onhit,
            modifiers,
            &data.runes.metadata,
            &data.runes.closures,
            row.runes,
            |rune_id| data.rune_stacks.get(rune_id),
        );

        for (slot, metadata) in row.buffs.iter_mut().zip(&data.buffs) {
            core::hint::cold_path();

            *slot = round(
                modifiers.damages.modifier(metadata.damage_type)
                    * data.dragons.buff_damage(metadata.kind, &ctx),
            );
        }

        let a = Attacks::new(&ctx, onhit, data.basic_attack, modifiers.damages.global_mod);

        *row.attacks = [
            a.basic_attack,
            a.critical_strike,
            a.onhit_damage.minimum_damage,
            a.onhit_damage.maximum_damage,
        ];

        row
    }

    /// Fills a row per monster, from `first_row` on. The rows before it must be
    /// filled already, as a table is filled in order
    #[allow(clippy::too_many_arguments)]
    pub fn fill_monster_damages(
        &mut self,
        first_row: usize,
        self_state: &SelfState,
        eval_data: &DamageEvalData,
        shred: ResistShred,
        modifiers: Modifiers,
        batch: AbilityBatch,
        game_map: GameMap,
        monster_level: u8,
    ) {
        self.fill_monster_damages_with(
            first_row,
            self_state,
            shred,
            modifiers,
            game_map,
            monster_level,
            |damages, r, ctx, _, modifiers| {
                damages.fill_batch(r, ctx, eval_data, modifiers, batch);
            },
        );
    }

    /// [`Self::fill_monster_damages`], filling each monster's row with `fill_row`,
    /// which also receives the monster's state, as a combo reads it
    #[allow(clippy::too_many_arguments)]
    pub(crate) fn fill_monster_damages_with(
        &mut self,
        first_row: usize,
        self_state: &SelfState,
        shred: ResistShred,
        modifiers: Modifiers,
        game_map: GameMap,
        monster_level: u8,
        mut fill_row: impl FnMut(&mut Self, usize, Ctx, &EnemyFullState, Modifiers),
    ) {
        for (i, &monster) in Monster::VARIANTS.iter().enumerate() {
            let full_state = EnemyState {
                base_stats: monster.stats(monster_level),
                target_kind: monster.kind(),
                ..Default::default()
            }
            .full_state(shred);

            let ctx = self_state.ctx(&full_state, game_map);
            let modifiers = modifiers.against(&full_state, self_state.adaptive_type);

            fill_row(self, first_row + i, ctx, &full_state, modifiers);
        }
    }

    /// Evaluates the damages of all requested items or runes. This function causes
    /// `Undefined Behavior` if the length of `closures` is not twice as much as `metadata`
    /// or panic in debug mode. See similar function [`ability_id_eval_damage`].
    /// `own_stacks` returns the stacks an entry reads instead of the champion's,
    /// see [`RuneStacks`]
    pub fn eval<T: Copy>(
        ctx: &Ctx,
        onhit: &mut RangeDamage,
        modifiers: Modifiers,
        metadata: &[TypeMetadata<T>],
        closures: &[Closure],
        result: &mut [i32],
        own_stacks: impl Fn(T) -> Option<f32>,
    ) {
        let out_len = closures.len();

        debug_assert_eq!(out_len, metadata.len() << 1);

        let mut meta_index = 0usize;
        let mut out_index = 0usize;

        while meta_index < metadata.len() {
            let TypeMetadata {
                kind,
                damage_type,
                attributes,
            } = *unsafe { metadata.get_unchecked(meta_index) };

            let modifier = modifiers.damages.modifier(damage_type);
            let ctx = match own_stacks(kind) {
                Some(stacks) => {
                    core::hint::cold_path();
                    &Ctx { stacks, ..*ctx }
                }
                None => ctx,
            };

            let mut j = 0;

            while j < 2 {
                let closure = unsafe { closures.get_unchecked((meta_index << 1) + j) };
                let damage = round(modifier * closure(ctx));

                onhit.inc_attr(attributes, damage);
                result[out_index] = damage;
                out_index += 1;
                j += 1;
            }

            meta_index += 1;
        }

        debug_assert_eq!(out_index, out_len);
    }

    /// Evaluates the damage of all provided metadata of [`AbilityId`]. This function
    /// already multiplies the final damage result by the appropriate armor, or magic
    /// resist multiplier of the enemy, and considers global and local damage modifiers
    /// This function will cause `Undefined Behavior` if the length of `closures` and
    /// `metadata` are not equal.
    pub fn eval_abilities(
        ctx: &Ctx,
        onhit: &mut RangeDamage,
        modifiers: Modifiers,
        metadata: &[TypeMetadata<AbilityId>],
        closures: &[Closure],
        out: &mut [i32],
    ) {
        let len = metadata.len();
        let mut i = 0;

        debug_assert_eq!(len, closures.len());
        debug_assert_eq!(len, out.len());

        while i < len {
            let TypeMetadata {
                kind,
                damage_type,
                attributes,
            } = metadata[i];

            let closure = unsafe { closures.get_unchecked(i) };
            let modifier = modifiers.ability_id_mod(kind, damage_type);
            let damage = round(modifier * closure(ctx));

            onhit.inc_attr(attributes, damage);
            out[i] = damage;

            i += 1;
        }
    }
}

/// Returns an array with the damage against the Outer turret for each number of
/// Bulwark stacks it can have, from zero up to its maximum ([`L_TWRD`] elements)
pub const fn get_tower_damages(
    adaptive_type: AdaptiveType,
    base_attack_damage: f32,
    bonus_attack_damage: f32,
    ability_power: f32,
    shred: ResistShred,
) -> [i32; L_TWRD] {
    let mut tower_damages = MaybeUninit::<[i32; L_TWRD]>::uninit();
    let tower_ptr = tower_damages.as_mut_ptr();
    let mut i = 0;

    let (pen_percent, pen_flat) = match adaptive_type {
        AdaptiveType::Physical => (
            shred.armor_penetration_percent,
            shred.armor_penetration_flat,
        ),
        AdaptiveType::Magic => (
            shred.magic_penetration_percent,
            shred.magic_penetration_flat,
        ),
    };

    while i < L_TWRD {
        let damage = formulas::tower_damage(
            i as _,
            base_attack_damage,
            bonus_attack_damage,
            ability_power,
            pen_percent,
            pen_flat,
        );

        unsafe {
            (&raw mut (*tower_ptr)[i]).write(damage);
        }

        i += 1;
    }

    unsafe { tower_damages.assume_init() }
}

/// Rounds to the nearest integer, halves away from zero, as the game shows its
/// numbers. Values are computed as [`f32`] and only rounded into the output.
/// `const` and without `std`, unlike `f32::round`. Saturates like `as i32`, and
/// is exact: no `+ 0.5` that could round 0.49999997 up
pub const fn round(value: f32) -> i32 {
    let truncated = value as i32;
    // Exact below 2^24, and above it every `f32` is already an integer
    let fraction = value - truncated as f32;

    if fraction >= 0.5 {
        truncated.saturating_add(1)
    } else if fraction <= -0.5 {
        truncated.saturating_sub(1)
    } else {
        truncated
    }
}

/// Arctangent without `std`, which `f32::atan` needs. A minimax polynomial on
/// `[-1, 1]` and `atan(x) = ±π/2 - atan(1/x)` outside it: off by at most about 1e-5
pub const fn atan(x: f32) -> f32 {
    use core::f32::consts::FRAC_PI_2;

    let inverted = x.abs() > 1.0;
    let z = if inverted { 1.0 / x } else { x };
    let z2 = z * z;
    let poly = z
        * (0.999_977_26
            + z2 * (-0.332_623_47
                + z2 * (0.193_543_46
                    + z2 * (-0.116_432_87 + z2 * (0.052_653_32 + z2 * -0.011_721_2)))));

    match inverted {
        true if x > 0.0 => FRAC_PI_2 - poly,
        true => -FRAC_PI_2 - poly,
        false => poly,
    }
}
