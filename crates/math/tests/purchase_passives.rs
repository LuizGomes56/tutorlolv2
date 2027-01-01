//! Simulated purchases of the champions whose passive turns some stats into others. The
//! stats of a live game already include it, so each purchase has to end with the stats that
//! the calculator infers for the whole build

#![cfg(feature = "engine")]

use core::num::NonZeroU8;
use math::{
    ChampionId, GameMap, ItemId, RuneId, calculator::calculator, model::*,
    realtime::RealtimeBuilder, riot::*,
};
use types::{AbilityLevels, StatName};

const LEVEL: NonZeroU8 = NonZeroU8::new(18).unwrap();
const ABILITY_LEVELS: AbilityLevels = AbilityLevels {
    q: 5,
    w: 5,
    e: 5,
    r: 3,
};

/// A champion with a build, whose stats are inferred
#[derive(Clone, Copy, Debug)]
struct Build<'a> {
    champion: ChampionId,
    items: &'a [ItemId],
    runes: &'a [RuneId],
    rune_exceptions: &'a [ValueException],
    stacks: u32,
    fire_dragons: u16,
}

impl<'a> Build<'a> {
    fn new(champion: ChampionId, items: &'a [ItemId]) -> Self {
        Self {
            champion,
            items,
            runes: &[],
            rune_exceptions: &[],
            stacks: 0,
            fire_dragons: 0,
        }
    }

    fn dragons(&self) -> Dragons {
        let mut dragons = Dragons::default();
        dragons.ally.fire = self.fire_dragons;
        dragons
    }

    fn player(&self) -> SelfState {
        let game = InputGame {
            active_player: InputActivePlayer {
                abilities: ABILITY_LEVELS,
                runes: self.runes,
                rune_exceptions: self.rune_exceptions,
                data: InputMinData {
                    champion_id: self.champion,
                    level: LEVEL,
                    items: self.items,
                    stacks: self.stacks,
                    ..Default::default()
                },
                ..Default::default()
            },
            dragons: self.dragons(),
            ..Default::default()
        };
        let player = calculator(game).current_player;

        SelfState {
            bonus_attack_speed_ratio: types::AttackSpeedRatio::new(0.0),
            stacks: self.stacks as f32,
            bonus_move_speed: 0.0,
            ability_levels: ABILITY_LEVELS,
            current_stats: player.current_stats,
            base_stats: player.base_stats,
            level: LEVEL,
            adaptive_type: player.adaptive_type,
            infinity_edge: false,
        }
    }

    fn stats(&self) -> PlayerStats {
        self.player().current_stats
    }

    fn buy(&self, item: ItemId) -> PlayerStats {
        self.player()
            .simulated_purchase(
                item,
                self.items,
                self.champion,
                self.dragons(),
                GameMap::SummonersRift,
            )
            .current_stats
    }

    /// Buying each item last ends with the stats of the whole build
    #[track_caller]
    fn check(&self) {
        let expected = self.stats();

        for (i, &item) in self.items.iter().enumerate() {
            let mut items = self.items.to_vec();
            items.remove(i);

            let before = Build {
                items: &items,
                ..*self
            };

            same(
                &before.buy(item),
                &expected,
                &format!("{self:?} + {item:?}"),
            );
        }
    }

    /// [`Self::check`] with and without Fire dragons
    #[track_caller]
    fn check_with_dragons(mut self) {
        for fire_dragons in [0, 3] {
            self.fire_dragons = fire_dragons;
            self.check();
        }
    }
}

#[track_caller]
fn close(actual: f32, expected: f32, what: &str) {
    let tolerance = 0.02_f32.max(expected.abs() * 2e-5);
    assert!(
        (actual - expected).abs() < tolerance,
        "{what}: {actual} != {expected}"
    );
}

#[track_caller]
fn same(actual: &PlayerStats, expected: &PlayerStats, what: &str) {
    for (name, stat) in [
        (
            "attack damage",
            (|s| s.attack_damage) as fn(&PlayerStats) -> f32,
        ),
        ("ability power", |s| s.ability_power),
        ("health", |s| s.max_health),
        ("mana", |s| s.max_mana),
        ("critical strike chance", |s| s.crit_chance),
    ] {
        close(stat(actual), stat(expected), &format!("{what}, {name}"));
    }
}

fn stat(item: ItemId, name: StatName) -> f32 {
    item.stats()
        .iter()
        .find(|(stat, _)| *stat == name)
        .map(|&(_, value)| value as f32)
        .unwrap()
}

/// No passive of these turns a stat into another
#[test]
fn other_champions_only_gain_the_stats_of_the_item() {
    use ItemId::*;

    Build::new(ChampionId::Garen, &[GiantsBelt, LongSword, Trailblazer]).check_with_dragons();
    Build::new(
        ChampionId::Ahri,
        &[RabadonsDeathcap, SeraphsEmbrace, Riftmaker],
    )
    .check_with_dragons();
}

/// The amplifiers of ability power add up
#[test]
fn amplifiers_of_ability_power_add_up() {
    use ItemId::*;

    Build::new(
        ChampionId::Ahri,
        &[NeedlesslyLargeRod, RabadonsDeathcap, WoogletsWitchcap],
    )
    .check_with_dragons();
}

/// An attack damage for every 14 health of the item, which he doesn't gain
#[test]
fn pyke_turns_the_health_of_the_item_into_attack_damage() {
    let build = Build::new(ChampionId::Pyke, &[]);
    let before = build.stats();
    let after = build.buy(ItemId::GiantsBelt);
    let belt = stat(ItemId::GiantsBelt, StatName::Health);

    close(
        after.attack_damage,
        before.attack_damage + belt / 14.0,
        "attack damage",
    );
    assert_eq!(after.max_health, before.max_health);
    assert_eq!(after.current_health, before.current_health);
}

/// The items that read his bonus health count the one that his other items gave
#[test]
fn pyke_keeps_the_health_of_his_items_for_their_passives() {
    use ItemId::*;

    for items in [
        &[EdgeOfNight, DeathsDance, GiantsBelt][..],
        &[GiantsBelt, WarmogsArmor],
        &[GiantsBelt, OverlordsBloodmail],
        &[GiantsBelt, Fimbulwinter],
    ] {
        Build::new(ChampionId::Pyke, items).check_with_dragons();
    }
}

/// At level 18, 44% of his attack damage, with more for critical strike chance and for the
/// attack speed of his items, which his own doesn't show
#[test]
fn jhin_raises_the_attack_damage_of_the_item() {
    use ItemId::*;

    let build = Build::new(ChampionId::Jhin, &[]);
    let sword = stat(LongSword, StatName::AttackDamage);
    close(
        build.buy(LongSword).attack_damage,
        build.stats().attack_damage + 1.44 * sword,
        "attack damage",
    );

    for items in [
        &[LongSword, CloakOfAgility, Dagger][..],
        &[
            InfinityEdge,
            RapidFirecannon,
            PhantomDancer,
            LordDominiksRegards,
        ],
        // Over 100% critical strike chance
        &[
            InfinityEdge,
            RapidFirecannon,
            PhantomDancer,
            Stormrazor,
            TheCollector,
        ],
        &[LongSword, OverlordsBloodmail],
    ] {
        Build::new(ChampionId::Jhin, items).check_with_dragons();
    }
}

/// 15% at 120 splinters, added to the 30% of Rabadon's Deathcap
#[test]
fn syndra_amplifies_the_ability_power_of_the_item() {
    use ItemId::*;

    for stacks in [119, 120] {
        Build {
            stacks,
            ..Build::new(
                ChampionId::Syndra,
                &[NeedlesslyLargeRod, RabadonsDeathcap, LudensEcho],
            )
        }
        .check_with_dragons();
    }
}

/// Health and ability power give each other, and Riftmaker repeats it
#[test]
fn vladimir_shares_the_health_and_ability_power_of_the_item() {
    use ItemId::*;

    for items in [
        &[GiantsBelt][..],
        &[NeedlesslyLargeRod],
        &[GiantsBelt, NeedlesslyLargeRod, RabadonsDeathcap],
        &[Riftmaker, CosmicDrive, RabadonsDeathcap, LiandrysTorment],
    ] {
        Build::new(ChampionId::Vladimir, items).check_with_dragons();
    }
}

/// Ability power raises his mana, which Awe turns into ability power again
#[test]
fn ryze_gains_mana_from_the_ability_power_of_the_item() {
    use ItemId::*;

    for items in [
        &[NeedlesslyLargeRod][..],
        &[RodOfAges, RabadonsDeathcap, VoidStaff],
        &[SeraphsEmbrace, RabadonsDeathcap, RodOfAges],
        &[ArchangelsStaff, SapphireCrystal],
    ] {
        Build::new(ChampionId::Ryze, items).check_with_dragons();
    }
}

impl Build<'_> {
    /// Buys `item` in a live game with the stats of this build, consuming its components.
    /// It has to end with the stats of `expected`
    #[track_caller]
    fn check_live(&self, item: ItemId, expected: &Self) {
        let live = self.stats();
        let mut stats = RiotChampionStats::default();

        stats.attack_damage = live.attack_damage;
        stats.ability_power = live.ability_power;
        stats.max_health = live.max_health;
        stats.current_health = live.max_health;
        stats.resource_max = live.max_mana;
        stats.resource_value = live.max_mana;
        stats.attack_speed = live.attack_speed;
        stats.crit_chance = live.crit_chance / 100.0;
        stats.armor_penetration_percent = 1.0;
        stats.magic_penetration_percent = 1.0;

        let abilities = RiotAbilities::from_levels(ABILITY_LEVELS);
        let mut active = RiotActivePlayer::new("self", LEVEL, abilities, stats);

        // Riot lists the shards apart from the other runes
        let (shards, runes) = self
            .runes
            .iter()
            .partition::<Vec<RuneId>, _>(|rune| (5000..6000).contains(&rune.riot_id()));

        active.full_runes.general_runes = Some(
            runes
                .iter()
                .map(|rune| RiotRune::new(rune.riot_id()))
                .collect(),
        );
        active.full_runes.stat_runes = Some(
            shards
                .iter()
                .map(|shard| {
                    let mut rune = RiotStatRune::default();
                    rune.id = shard.riot_id();
                    rune
                })
                .collect(),
        );

        let mut player = RiotAllPlayers::new(self.champion.name(), "self", "ORDER", LEVEL);
        player.items = self
            .items
            .iter()
            .map(|item| RiotItems::new(item.riot_id()))
            .collect();

        let game = RiotRealtime::new(
            active,
            Box::new([
                player,
                RiotAllPlayers::new("Aatrox", "enemy", "CHAOS", LEVEL),
            ]),
            RiotRealtimeGameData::new(600.0, 11),
        );
        let known = KnownGame::default()
            .with_stacks(self.stacks)
            .with_rune_exceptions(self.rune_exceptions);

        let out = RealtimeBuilder::new(&game)
            .with_candidates(&[item])
            .with_consume_components(true)
            .with_known(&known)
            .eval()
            .unwrap();

        let ctx = out.siml_damages(0, 0).ctx;
        let expected = expected.stats();

        for (name, actual, expected) in [
            ("attack damage", ctx.attack_damage, expected.attack_damage),
            ("ability power", ctx.ability_power, expected.ability_power),
            ("health", ctx.max_health, expected.max_health),
            ("mana", ctx.max_mana, expected.max_mana),
        ] {
            close(actual, expected, &format!("{self:?} + {item:?}, {name}"));
        }
    }
}

#[test]
fn consumed_components_take_what_the_passive_made_of_them() {
    use ItemId::*;

    for (champion, components, item) in [
        (ChampionId::Pyke, &[GiantsBelt][..], WarmogsArmor),
        (ChampionId::Jhin, &[CloakOfAgility, Dagger], PhantomDancer),
        (ChampionId::Syndra, &[NeedlesslyLargeRod], RabadonsDeathcap),
        (ChampionId::Vladimir, &[GiantsBelt], RylaisCrystalScepter),
        (ChampionId::Ryze, &[NeedlesslyLargeRod], RabadonsDeathcap),
    ] {
        let mut owned = components.to_vec();
        item.consume_components(&mut owned);
        assert!(owned.is_empty(), "{item:?} keeps {owned:?}");

        Build::new(champion, components).check_live(item, &Build::new(champion, &[item]));
    }
}

/// The attack speed of his runes raises his attack damage, and his own doesn't show it.
/// Riot sends the shard and the rune, but not the stacks: they count if they are known
#[test]
fn jhin_counts_the_attack_speed_of_his_runes() {
    use {ItemId::InfinityEdge, RuneId::*};

    let stacks = [ValueException::pack_rune_id(LegendAlacrity, 10)];

    for (runes, rune_exceptions) in [
        (&[AttackSpeed][..], &[][..]),
        (&[LegendAlacrity], &[]),
        (&[LegendAlacrity, AttackSpeed], &stacks),
    ] {
        let before = Build {
            runes,
            rune_exceptions,
            ..Build::new(ChampionId::Jhin, &[])
        };
        let after = Build {
            items: &[InfinityEdge],
            ..before
        };

        before.check_live(InfinityEdge, &after);
    }
}
