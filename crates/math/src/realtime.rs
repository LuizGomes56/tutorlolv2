//! This module exports functions related to the `livegame` feature,
//! and data that is obtained through Riot's endpoint for realtime
//! game data. In local port 2999, you can find a json output that
//! look like the struct [`RiotRealtime`], in which you can use
//! `serde_json` library to turn it into a Rust's struct and call the
//! function `realtime` exported in this module, obtaining a [`Realtime`]
//! struct that contains the evaluated damage against every enemy in that
//! live game.
//!
//! Check the module [`math::riot`] for more information about the
//! types extracted from the json file in port 2999

use {
    crate::{
        ChampionId, ItemId, RuneId,
        combo::{ComboError, ComboSource, ComboTarget, MAX_TABLE_BYTES},
        helpers::*,
        model::*,
        riot::*,
    },
    alloc::boxed::Box,
    core::{num::NonZeroU8, str::FromStr},
    strum::{EnumCount, VariantArray},
    types::{AdaptiveType, GameMap, Position},
};

/// Ensure that all champions have at least one position, so the unchecked
/// access does not cause a panic or undefined behavior
const _: () = {
    let mut i = 0;

    while i < ChampionId::COUNT {
        let champion_id = ChampionId::VARIANTS[i];
        assert!(!champion_id.positions().is_empty());
        i += 1;
    }
};

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RealtimeError<'a> {
    UnrecognizedCurrentPlayer(&'a str),
    Combo(ComboError),
}

impl core::fmt::Display for RealtimeError<'_> {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            RealtimeError::UnrecognizedCurrentPlayer(id) => write!(
                f,
                "Unable to find current player with `riot_id`: {id} in field `all_players`"
            ),
            RealtimeError::Combo(error) => write!(f, "Invalid combo: {error}"),
        }
    }
}

impl core::error::Error for RealtimeError<'_> {}

/// Receives a reference to the current player's game, defined by the struct [`RiotRealtime`]
/// and returns a new [`Option<Realtime>`], which contains all the information that could be
/// extracted from the input struct. See [`Realtime`] for more information
///
/// This function assumes that the data in the input struct is valid, and does several
/// memory assumptions and use unsafe blocks to avoid unnecessary branches, making this
/// code faster, but requires the use of unsafe features.
///
/// You can get these input values from port `2999` in the user's local machine if they're
/// in an active League of Legends game. You may fetch the bytes contained in this route
/// and deserialize them into [`RiotRealtime`] struct, and call this function afterwards
/// to get the calculated data.
///
/// The table has one row per enemy, with the items the player owns. The simulated
/// purchases, a row each per enemy, have to be asked for, see
/// [`RealtimeBuilder::with_purchases`]
///
/// ## Example of usage with `livegame` or `serde` features
/// ```rs
/// use reqwest::Client;
/// use math::realtime;
///
/// // If feature `livegame` is enabled
/// let port_2999_bytes = Client::get(
///     "http://127.0.0.1:2999/liveclientdata/allgamedata"
/// )
/// .await?
/// .bytes()
/// .await?;
/// let game = serde_json::from_slice(&port_2999_bytes)?;
/// let data = realtime(&game).ok_or("Failed to run `math::realtime`")?;
/// ```
///
/// If feature `livegame` or `serde` are not enabled, it is your job to get a
/// struct [`RiotRealtime`] and call this function
pub fn realtime<'a>(game: &'a RiotRealtime) -> Result<Realtime<'a>, RealtimeError<'a>> {
    RealtimeBuilder::new(game).eval()
}

impl RealtimeRequest<'_> {
    pub fn eval(&self) -> Result<Realtime<'_>, RealtimeError<'_>> {
        RealtimeBuilder::new(&self.frame)
            .with_combo(&self.combo)
            .with_consume_components(self.consume_components)
            .with_purchases(self.purchases)
            .with_known(&self.known)
            .eval()
    }
}

/// The options of [`realtime`]: starts as it, with no combo and no purchases
///
/// ```rs
/// let output = RealtimeBuilder::new(&game)
///     .with_combo(&[ComboStep::Attack])
///     .with_purchases(true)
///     .with_consume_components(true)
///     .eval()?;
/// ```
#[derive(Clone, Copy, Debug)]
#[must_use = "a builder does nothing until `eval`"]
pub struct RealtimeBuilder<'a, 'c> {
    game: &'a RiotRealtime<'a>,
    combo: &'c [ComboStep],
    consume_components: bool,
    purchases: Purchases<'c>,
    known: Option<&'c KnownGame>,
}

/// Items whose purchase is simulated against every enemy
#[derive(Clone, Copy, Debug)]
enum Purchases<'c> {
    None,
    /// The ones commonly built, see [`ChampionId::siml_items`]
    Common,
    These(&'c [ItemId]),
}

impl<'a, 'c> RealtimeBuilder<'a, 'c> {
    pub const fn new(game: &'a RiotRealtime<'a>) -> Self {
        Self {
            game,
            combo: &[],
            consume_components: false,
            purchases: Purchases::None,
            known: None,
        }
    }

    /// Steps evaluated on every row of the table, see [`crate::combo`]. The
    /// expanded steps are in [`Realtime::combo`] and each row's results in
    /// [`DamageTable::combo`]. A combo it rejects is an error of [`Self::eval`]
    pub const fn with_combo(mut self, combo: &'c [ComboStep]) -> Self {
        self.combo = combo;
        self
    }

    /// Simulates the purchase of each item commonly built by the player's
    /// champion, see [`ChampionId::siml_items`]. Each adds a row per enemy, and
    /// they are in [`Realtime::siml_items`]. Off by default
    pub const fn with_purchases(mut self, purchases: bool) -> Self {
        self.purchases = match purchases {
            true => Purchases::Common,
            false => Purchases::None,
        };
        self
    }

    /// Each simulated purchase consumes the owned items it builds from: their
    /// stats, passives and damage are gone from its rows, see
    /// [`ItemId::consume_components`]. Does nothing without
    /// [`Self::with_purchases`]
    pub const fn with_consume_components(mut self, consume_components: bool) -> Self {
        self.consume_components = consume_components;
        self
    }

    /// What the user knows about the game that its frame doesn't say, such as the
    /// current health and the stacks of each enemy. It replaces what [`realtime`]
    /// estimates, and what isn't in `known` is still estimated
    pub const fn with_known(mut self, known: &'c KnownGame) -> Self {
        self.known = Some(known);
        self
    }

    /// [`Self::with_purchases`], of `candidates` rather than the items commonly
    /// built by the player's champion
    #[doc(hidden)]
    pub const fn with_candidates(mut self, candidates: &'c [ItemId]) -> Self {
        self.purchases = Purchases::These(candidates);
        self
    }

    /// See [`realtime`]
    pub fn eval(self) -> Result<Realtime<'a>, RealtimeError<'a>> {
        eval(
            self.game,
            self.combo,
            self.consume_components,
            self.purchases,
            self.known.unwrap_or(&KnownGame::default()),
        )
    }
}

fn eval<'a>(
    game: &'a RiotRealtime,
    combo: &[ComboStep],
    consume_components: bool,
    purchases: Purchases<'_>,
    known: &KnownGame,
) -> Result<Realtime<'a>, RealtimeError<'a>> {
    let RiotRealtime {
        active_player:
            RiotActivePlayer {
                abilities,
                champion_stats,
                full_runes:
                    RiotFullRunes {
                        ref general_runes,
                        ref stat_runes,
                        ..
                    },
                level,
                riot_id,
                ..
            },
        ref all_players,
        events: RiotRealtimeEvents { ref events },
        game_data:
            RiotRealtimeGameData {
                game_time,
                map_number,
                ..
            },
    } = *game;

    let current_player_stats = champion_stats.base100();

    // Defaults to Unknown, which doesn't  make much difference
    let game_map = GameMap::from_code(map_number);

    let current_player = all_players
        .iter()
        .find(|player| player.riot_id == riot_id)
        .ok_or(RealtimeError::UnrecognizedCurrentPlayer(riot_id))?;

    // Neeko's disguises and Gnar's forms change `champion_name`, while
    // `raw_skin_name` keeps the real champion
    let current_player_champion_id = current_player.champion_id();
    let current_player_cache = current_player_champion_id.data();
    let is_mega_gnar = current_player.is_mega_gnar(current_player_champion_id);

    // Disguised as a non-champion entity, Neeko reports the entity's level. Her
    // ability points can't exceed her real level, so they give a lower bound
    let level = if current_player.is_disguised_neeko(current_player_champion_id) {
        core::hint::cold_path();

        let RiotAbilities { q, w, e, r, .. } = abilities;
        let points = [q, w, e, r].iter().fold(0u8, |sum, ability| {
            sum.saturating_add(ability.ability_level)
        });

        NonZeroU8::new(points).map_or(level, |points| level.max(points))
    } else {
        level
    };

    // Health granted by the map is base health, so bonus health scalings
    // exclude it from the observed health
    let current_player_base_stats =
        current_player_champion_id.map_base_stats(level, is_mega_gnar, game_map);

    // This is the difference between the current stats and the base values
    let current_player_bonus_stats = current_player_stats.bonus_stats(current_player_base_stats);

    // If the player hasn't bought any damaging items, the function defaults,
    // but since we have the champion's adaptive damage, we can use that instead
    let adaptive_type = AdaptiveType::try_infer(
        current_player_bonus_stats.attack_damage,
        current_player_stats.ability_power,
    )
    .unwrap_or(current_player_cache.adaptive_type);

    let owned_items = current_player
        .items
        .iter()
        .filter_map(|item| ItemId::from_riot_id(item.item_id))
        .collect::<Box<[_]>>();

    let current_player_items = get_damaging_items(&owned_items);

    // If we don't know his team, put in team `Team::default()`, which by now is `Team::Blue`.
    // Note that it may lead to incorrect results, but it is better than not giving any results
    let current_player_team = current_player.team.parse().unwrap_or_default();
    let mut dragons = get_dragons(events, all_players, current_player_team);

    dragons.aspect = current_player
        .has_aspect_of_the_dragon(events, all_players, game_time)
        .then_some(game_time as u16);

    let enemy_earth_dragons = dragons.enemy.earth;

    let ability_levels = abilities.ability_levels();

    // If we don't know the player's position as in practice mode, we assume he is playing in the
    // most common position for his champion
    let current_player_position = Position::from_str(current_player.position)
        .unwrap_or(current_player_champion_id.main_position());

    // Simulated purchases: the items commonly built in the player's position. ARAM has
    // no positions, so the champion's main one stands for it
    let siml_position = match game_map {
        GameMap::Aram | GameMap::AramMayhem => current_player_champion_id.main_position(),
        _ => current_player_position,
    };

    let siml_items = match purchases {
        Purchases::None => Box::default(),
        Purchases::Common => current_player_champion_id.siml_items(siml_position),
        Purchases::These(candidates) => Box::from(candidates),
    };

    let rows_per_enemy = 1 + siml_items.len();

    // Assume champion attack types cannot change. Mayhem and Arena have augments that change it,
    // but there's no way to know
    let current_player_cache_attack_type =
        current_player_champion_id.effective_attack_type(is_mega_gnar);

    let shred = ResistShred::new(&current_player_stats);

    let self_state = SelfState {
        bonus_attack_speed_ratio: current_player_champion_id
            .stats_on(game_map)
            .bonus_attack_speed_ratio(current_player_stats.attack_speed),
        bonus_move_speed: current_player_champion_id
            .stats_on(game_map)
            .bonus_move_speed(current_player_stats.move_speed),
        current_stats: current_player_stats,
        base_stats: current_player_base_stats,
        adaptive_type,
        ability_levels,
        level,
        stacks: match known.stacks {
            Some(stacks) => {
                core::hint::cold_path();
                stacks as _
            }
            None => current_player_champion_id.avg_stacks(game_time),
        },
        infinity_edge: owned_items.contains(&ItemId::InfinityEdge),
    };

    let owned_runes = general_runes
        .iter()
        .flatten()
        .filter_map(|rune| RuneId::from_riot_id(rune.id))
        .collect::<Box<[_]>>();

    let current_player_runes = get_damaging_runes(&owned_runes);
    let mut base_modifiers = const { Modifiers::default() };

    base_modifiers.apply_runes(&owned_runes, &current_player_stats);

    let rune_exceptions = known
        .rune_exceptions
        .iter()
        .copied()
        .filter(|exception| {
            exception
                .get_rune_id()
                .is_some_and(|rune| owned_runes.contains(&rune))
        })
        .collect::<Box<[_]>>();

    // Jhin's own attack speed is fixed, so it doesn't show the one of his runes
    let rune_attack_speed = match current_player_champion_id {
        ChampionId::Jhin => {
            core::hint::cold_path();

            let shards = stat_runes
                .iter()
                .flatten()
                .filter_map(|shard| RuneId::from_riot_id(shard.id));

            let runes = owned_runes
                .iter()
                .copied()
                .chain(shards)
                .collect::<Box<[_]>>();

            let mut stats = PlayerStats::default();

            stats.get_rune_bonus_stats(
                &runes,
                &owned_items,
                &mut Modifiers::default(),
                &mut 0.0,
                level,
                game_map,
            );

            // Riot doesn't send their stacks
            stats.assign_rune_exceptions_on(
                &rune_exceptions,
                &mut 0.0,
                current_player_cache_attack_type,
                level,
                game_map,
            );

            stats.attack_speed
        }
        _ => 0.0,
    };

    // Conditions that the user knows are met, on the rows that have their items
    let apply_known = |modifiers: &mut Modifiers, owned: &[ItemId], candidate: Option<ItemId>| {
        let item_exceptions = known
            .item_exceptions
            .iter()
            .copied()
            .filter(|exception| {
                exception
                    .get_item_id()
                    .is_some_and(|item| owned.contains(&item) || candidate == Some(item))
            })
            .collect::<Box<[_]>>();

        modifiers.apply_conditions(&item_exceptions);
        modifiers.apply_champion_conditions(
            &item_exceptions,
            &rune_exceptions,
            current_player_cache_attack_type,
        );
    };

    apply_known(&mut base_modifiers, &owned_items, None);

    let fire = formulas::fire_dragon_mult(dragons.ally.fire);
    let earth = formulas::earth_dragon_mult(dragons.ally.earth);

    // Prepare attacker-side inputs once; target defenses and contexts remain per enemy.
    let simulated_candidates = siml_items
        .iter()
        .map(|&candidate| {
            // Items kept after the purchase, only allocated when something is consumed
            let mut kept = ::alloc::vec::Vec::new();
            let consumed = match consume_components {
                true => {
                    kept.extend_from_slice(&owned_items);
                    candidate.consume_components(&mut kept)
                }
                false => ::alloc::vec::Vec::new(),
            };

            let owned: &[ItemId] = match consumed.is_empty() {
                true => &owned_items,
                false => &kept,
            };

            let state = self_state.simulated_purchase_with_multipliers(
                candidate,
                owned,
                &consumed,
                current_player_champion_id,
                rune_attack_speed,
                fire,
                earth,
                game_map,
            );

            let shred = ResistShred::new(&state.current_stats);
            let mut buffs = Modifiers::default();

            buffs.apply_runes(&owned_runes, &state.current_stats);
            apply_known(&mut buffs, owned, Some(candidate));

            let extra_item = if candidate.deals_damage()
                && !current_player_items.contains_const(candidate as _)
            {
                let closures = candidate.closures(current_player_cache_attack_type);
                Some((candidate.metadata(), closures))
            } else {
                None
            };

            let kept = match consumed.is_empty() {
                true => ::alloc::vec::Vec::new(),
                false => kept,
            };

            (state, shred, buffs, extra_item, kept, consumed)
        })
        .collect::<::alloc::vec::Vec<_>>();

    let eval_data = DamageEvalData {
        abilities: StaticDamageKind {
            metadata: current_player_cache.metadata,
            closures: current_player_cache.closures,
        },
        items: DamageKind::kind(&current_player_items, current_player_cache_attack_type),
        runes: DamageKind::kind(&current_player_runes, current_player_cache_attack_type),
        // Rune stacks are not in the live game data, so they are zero unless known
        rune_stacks: RuneStacks::from_exceptions(&rune_exceptions),
        dragons,
        buffs: dragons.buffs(),
        basic_attack: current_player_champion_id.data().basic_attack,
    };

    // Practice tool's Target Dummy is listed among the players, but it is not
    // a champion
    let players = all_players
        .iter()
        .filter(|player| player.is_champion())
        .collect::<::alloc::vec::Vec<_>>();

    let mut enemy_idx = ::alloc::vec::Vec::with_capacity(players.len());

    let scoreboard = players
        .iter()
        .enumerate()
        .map(|(i, player)| {
            let e_champion_id = player.champion_id();
            let team = player.team.parse().unwrap_or_default();

            if team != current_player_team {
                enemy_idx.push(i);
            }

            Scoreboard {
                riot_id: player.riot_id,
                assists: player.scores.assists as _,
                deaths: player.scores.deaths,
                kills: player.scores.kills,
                creep_score: player.scores.creep_score,
                champion_id: e_champion_id,
                position: player
                    .position
                    .parse()
                    .unwrap_or(e_champion_id.main_position()),
                team,
            }
        })
        .collect::<Box<[_]>>();

    let combo_source = ComboSource {
        champion_id: current_player_champion_id,
        data: &eval_data,
        owned_items: &owned_items,
        candidates: &siml_items,
        owned_runes: &owned_runes,
        attack_type: current_player_cache_attack_type,
        level,
        focused_will: ValueException::stacks_of(&known.item_exceptions, ItemId::SpearOfShojin),
        seething_strike: ValueException::stacks_of(
            &known.item_exceptions,
            ItemId::GuinsoosRageblade,
        ),
    };

    let combo = combo_source.expand(combo).map_err(RealtimeError::Combo)?;
    let layout = DamageLayout::new(&eval_data, !siml_items.is_empty()).with_combo(combo.len());
    let table_bytes = enemy_idx.len() * rows_per_enemy * layout.stride() * 4;

    if !combo.is_empty() && table_bytes > MAX_TABLE_BYTES {
        return Err(RealtimeError::Combo(ComboError::TooLarge(table_bytes)));
    }

    let mut damages = DamageTable::zeroed(layout, enemy_idx.len(), rows_per_enemy);
    // candidate simulated purchase pair lives at [n_items..n_items + 2]
    let n_items = eval_data.items.closures.len();

    let enemies = enemy_idx
        .iter()
        .enumerate()
        .map(|(e, &i)| {
            let player = players[i];
            let sb = &scoreboard[i];
            let e_champion_id = sb.champion_id;
            let e_level = player.level;
            let e_is_mega_gnar = player.is_mega_gnar(e_champion_id);

            let RiotAllPlayers {
                items: ref e_riot_items,
                riot_id,
                position: e_raw_position,
                ..
            } = *player;

            let e_position = e_raw_position
                .parse()
                .unwrap_or(e_champion_id.main_position());

            // Filter enemy items that we know about
            let e_items = e_riot_items
                .iter()
                .filter_map(|riot_item| ItemId::from_riot_id(riot_item.item_id))
                .collect::<Box<[_]>>();

            // Works the same as the current player basic stats inference, but with less fields
            // since the other ones are unnecessary
            let e_base_stats = e_champion_id
                .base_stats_on(e_level, e_is_mega_gnar, game_map)
                .simple();

            let known_enemy = known.enemy(riot_id);

            // Holds a collection of more detailed information about this enemy player
            let mut full_state = EnemyState {
                base_stats: e_base_stats,
                items: &e_items,
                champion_id: e_champion_id,
                level: e_level,
                stacks: known_enemy
                    .and_then(|enemy| enemy.stacks)
                    .unwrap_or_else(|| player.estimated_stacks(e_champion_id, game_time)),
                item_exceptions: known_enemy.map_or(&[], |enemy| &enemy.item_exceptions),
                earth_dragons: enemy_earth_dragons,
                game_map,
                ..Default::default()
            }
            .full_state(shred);

            if let Some(health_ratio) = known_enemy.and_then(|enemy| enemy.health_ratio) {
                core::hint::cold_path();
                full_state = full_state.with_health_ratio(health_ratio);
            }

            let map_mod = current_player_champion_id.map_damage_modifier(&e_champion_id, game_map);
            let base_row = e * rows_per_enemy;

            {
                let mut modifiers = base_modifiers;

                modifiers.damages.global_mod *= map_mod
                    * full_state.rune_damage_modifier(&owned_runes)
                    * full_state.giant_slayer_modifier(&owned_items);

                let shadowflame = full_state.shadowflame_modifier(&owned_items);

                modifiers.damages.magic_mod *= shadowflame;
                modifiers.damages.true_mod *= shadowflame;

                let modifiers = modifiers.against(&full_state, adaptive_type);
                let ctx = self_state.ctx(&full_state, game_map);
                let row = damages.fill_batch(
                    base_row,
                    ctx,
                    &eval_data,
                    modifiers,
                    current_player_champion_id.data().ability_batch,
                );

                if !combo.is_empty() {
                    combo_source.eval(
                        &combo,
                        ComboTarget {
                            ctx,
                            state: full_state,
                            modifiers,
                            shred,
                            shadowflame_items: &owned_items,
                            extra_item: None,
                            candidate: None,
                            consumed: &[],
                        },
                        row.combo,
                    );
                }
            }

            for (k, (state, shred, buffs, extra_item, kept, consumed)) in
                simulated_candidates.iter().enumerate()
            {
                let owned: &[ItemId] = match consumed.is_empty() {
                    true => &owned_items,
                    false => kept,
                };

                let target = full_state.with_shred(*shred);
                let ctx = state.ctx(&target, game_map);
                let mut buffs = *buffs;

                buffs.damages.global_mod *= map_mod * target.rune_damage_modifier(&owned_runes);

                // The candidate counts as owned while it is being simulated
                let shadowflame_items: &[ItemId] = match siml_items[k] {
                    ItemId::Shadowflame => &[ItemId::Shadowflame],
                    _ => owned,
                };

                let shadowflame = target.shadowflame_modifier(shadowflame_items);

                buffs.damages.magic_mod *= shadowflame;
                buffs.damages.true_mod *= shadowflame;

                let giant_slayer_items: &[ItemId] = match siml_items[k] {
                    ItemId::LordDominiksRegards => &[ItemId::LordDominiksRegards],
                    _ => owned,
                };

                buffs.damages.global_mod *= target.giant_slayer_modifier(giant_slayer_items);

                let modifiers = buffs.against(&target, state.adaptive_type);
                let ctx = ctx.with_multipliers(modifiers.damages.multipliers());
                let mut row = damages.fill_batch(
                    base_row + 1 + k,
                    ctx,
                    &eval_data,
                    modifiers,
                    current_player_champion_id.data().ability_batch,
                );

                // Write the candidate pair in place without realloc
                if let Some((metadata, closures)) = extra_item {
                    let modifier = modifiers.damages.modifier(metadata.damage_type);
                    let pair = &mut row.items[n_items..n_items + 2];

                    for (slot, closure) in pair.iter_mut().zip(*closures) {
                        *slot = crate::helpers::round(modifier * closure(&ctx));
                    }

                    let [a, b] = [pair[0], pair[1]];

                    row.inc_onhit(metadata.attributes, a);
                    row.inc_onhit(metadata.attributes, b);
                }

                // Consumed components deal no damage on this row
                for (j, metadata) in eval_data.items.metadata.iter().enumerate() {
                    if consumed.contains(&metadata.kind) {
                        core::hint::cold_path();

                        for slot in j << 1..(j << 1) + 2 {
                            let damage = core::mem::take(&mut row.items[slot]);
                            row.inc_onhit(metadata.attributes, -damage);
                        }
                    }
                }

                if !combo.is_empty() {
                    combo_source.eval(
                        &combo,
                        ComboTarget {
                            ctx,
                            state: target,
                            modifiers,
                            shred: *shred,
                            shadowflame_items,
                            extra_item: *extra_item,
                            candidate: Some(siml_items[k]),
                            consumed,
                        },
                        row.combo,
                    );
                }
            }

            Enemy {
                champion_id: e_champion_id,
                position: e_position,
                team: sb.team,
                riot_id,
                base_stats: e_base_stats,
                bonus_stats: full_state.bonus_stats,
                current_stats: full_state.current_stats,
                real_armor: full_state.armor_values.real as _,
                real_magic_resist: full_state.magic_values.real as _,
                level: e_level,
            }
        })
        .collect::<Box<[_]>>();

    // F3: the candidates of each enemy, by the total damage of the combo
    let combo_ranking = match combo.is_empty() {
        true => Box::default(),
        false => (0..enemies.len())
            .flat_map(|e| {
                let base_row = e * rows_per_enemy;
                let total = |k: usize| damages.combo(base_row + 1 + k).map_or(0, |row| row.total);

                let mut ranking = (0..siml_items.len() as u16).collect::<::alloc::vec::Vec<_>>();

                // Stable, so ties keep the order of `siml_items`
                ranking.sort_by_key(|&k| core::cmp::Reverse(total(k as usize)));
                ranking
            })
            .collect(),
    };

    Ok(Realtime {
        combo_ranking,
        siml_items,
        current_player: CurrentPlayer {
            riot_id,
            base_stats: current_player_base_stats,
            bonus_stats: current_player_bonus_stats,
            current_stats: current_player_stats,
            level,
            team: current_player_team,
            adaptive_type,
            position: current_player_position,
            champion_id: current_player_champion_id,
            game_map,
        },
        enemies,
        damages,
        combo,
        scoreboard,
        items_meta: eval_data.items.metadata,
        runes_meta: eval_data.runes.metadata,
        buffs_meta: eval_data.buffs,
        game_time: game_time as _,
        ability_levels,
        dragons,
    })
}

impl RiotAllPlayers<'_> {
    /// Whether the player still has the buff of an Elder Dragon, see [`Dragons::aspect`].
    /// It ends with its duration or the player's death. It counts for one who was dead when the dragon was killed but
    /// is alive by now, as the events don't say when players respawn
    pub fn has_aspect_of_the_dragon(
        &self,
        events: &[RealtimeEvent],
        players: &[RiotAllPlayers],
        game_time: f32,
    ) -> bool {
        if self.is_dead {
            return false;
        }

        let mut killed_at = None;

        for event in events {
            match event.kind {
                RiotEventKind::DragonKill {
                    dragon_type: "Elder",
                    kill: RiotMonsterKill { killer_name, .. },
                } if players
                    .iter()
                    .any(|player| player.team == self.team && player.is_named(killer_name)) =>
                {
                    killed_at = Some(event.event_time)
                }
                RiotEventKind::ChampionKill { victim_name, .. } if self.is_named(victim_name) => {
                    killed_at = None
                }
                _ => {}
            }
        }

        killed_at
            .is_some_and(|time| game_time - time < crate::rules::aspect_of_the_dragon::DURATION)
    }
}

/// Reads all game events and looks for dragon kills, returning a struct with
/// the number of killed dragons for each team. A slice with information about
/// all players in the game needs to be provided so the dragon kill per team
/// can be assigned correctly. Kills by anything but a player are ignored.
/// [`Dragons::aspect`] is left out, as it depends on the player, see
/// [`RiotAllPlayers::has_aspect_of_the_dragon`]
pub fn get_dragons(events: &[RealtimeEvent], players: &[RiotAllPlayers], team: Team) -> Dragons {
    let mut dragons = Dragons::default();

    for event in events {
        if let RiotEventKind::DragonKill {
            dragon_type: dragon,
            kill: RiotMonsterKill { killer_name, .. },
        } = event.kind
            // We need to know the player's team
            && let Some(player) = players.iter().find(|p| p.is_named(killer_name))
        {
            let player_team = Team::from_str(player.team).unwrap_or_default();

            match player_team == team {
                true => dragons.ally.add(dragon),
                false => dragons.enemy.add(dragon),
            }
        }
    }

    dragons
}
