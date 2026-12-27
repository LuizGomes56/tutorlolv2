//! Champions whose damage the wiki changes or caps against minions and monsters do it
//! inside the formula of the ability, before the resistances. The caps and bonuses
//! here are written by hand from the wiki, so they don't come from the parser that
//! generates them

#![cfg(feature = "engine")]

use math::{AbilityId, AbilityName, ChampionId, Ctx};
use std::collections::BTreeSet;
use types::{
    CtxFields, MapMode,
    TargetGroup::{self, Minions, Monsters, NonChampions},
    TargetKind,
};

use AbilityId::*;
use AbilityName::*;
use Part::*;

const KINDS: [TargetKind; 4] = [
    TargetKind::Champion,
    TargetKind::Minion,
    TargetKind::Monster,
    TargetKind::EpicMonster,
];

/// What a cap limits
#[derive(Clone, Copy, PartialEq)]
enum Part {
    /// The whole damage
    Damage,
    /// Only the damage that scales with the target's health
    Health,
}

/// `start` at level 1 and `end` at level 18, the same amount per level
fn by_level(ctx: &Ctx, start: f32, end: f32) -> f32 {
    start + (end - start) / 17.0 * (ctx.level - 1.0)
}

/// As [`by_level`], growing as base stats do
fn by_level_growth(ctx: &Ctx, start: f32, end: f32) -> f32 {
    let levels = ctx.level - 1.0;
    start + (end - start) / 17.0 * levels * (0.7025 + 0.0175 * levels)
}

/// `start` at rank 1, and `step` more on each rank after it
fn by_rank(rank: f32, start: f32, step: f32) -> f32 {
    start + step * (rank - 1.0)
}

/// Cyclone's cap per second, at levels 6, 11 and 16
fn cyclone(ctx: &Ctx) -> f32 {
    match ctx.level {
        ..11.0 => 200.0,
        ..16.0 => 400.0,
        _ => 600.0,
    }
}

/// The cap of Gwen's passive
fn thousand_cuts(ctx: &Ctx) -> f32 {
    3.0 + 0.05 * ctx.ability_power
}

/// The cap of the target's health in Rumble's Q
fn flamespitter(ctx: &Ctx) -> f32 {
    by_level_growth(ctx, 65.0, 300.0)
}

type Cap = (ChampionId, AbilityId, Part, TargetGroup, fn(&Ctx) -> f32);

const CAPS: &[Cap] = &[
    (ChampionId::Aatrox, P(Void), Damage, Monsters, |c| {
        by_level(c, 100.0, 320.0)
    }),
    (ChampionId::AurelionSol, Q(_2), Health, Monsters, |_| 300.0),
    (ChampionId::Aurora, P(Void), Damage, Monsters, |c| {
        90.0 + 10.0 * c.level
    }),
    (ChampionId::DrMundo, Q(Max), Damage, Monsters, |c| {
        by_rank(c.q_level(), 250.0, 75.0)
    }),
    (ChampionId::Elise, Q(_1), Health, Monsters, |c| {
        by_rank(c.q_level(), 65.0, 20.0) + 0.9 * c.ability_power
    }),
    (ChampionId::Elise, Q(_2), Health, Monsters, |c| {
        by_rank(c.q_level(), 65.0, 20.0) + 0.9 * c.ability_power
    }),
    (ChampionId::Gnar, W(Void), Damage, Monsters, |_| 300.0),
    (ChampionId::Gragas, W(Void), Health, Monsters, |_| 300.0),
    (ChampionId::Gwen, P(Void), Damage, Monsters, thousand_cuts),
    // Each needle applies her passive
    (ChampionId::Gwen, R(Min), Health, Monsters, thousand_cuts),
    (ChampionId::Gwen, R(_1), Health, Monsters, |c| {
        3.0 * thousand_cuts(c)
    }),
    (ChampionId::Gwen, R(_2), Health, Monsters, |c| {
        5.0 * thousand_cuts(c)
    }),
    (ChampionId::Gwen, R(Max), Health, Monsters, |c| {
        9.0 * thousand_cuts(c)
    }),
    (ChampionId::Hwei, Q(_1), Health, Monsters, |_| 250.0),
    (ChampionId::Illaoi, W(Max), Damage, NonChampions, |_| 300.0),
    (ChampionId::JarvanIV, P(Void), Damage, NonChampions, |_| {
        400.0
    }),
    (ChampionId::Jayce, E(Void), Damage, Monsters, |c| {
        by_rank(c.e_level(), 200.0, 100.0)
    }),
    (ChampionId::Jhin, P(Void), Damage, Monsters, |_| 800.0),
    (ChampionId::Jinx, R(Min), Health, Monsters, |_| 1200.0),
    (ChampionId::Jinx, R(Max), Health, Monsters, |_| 1200.0),
    (ChampionId::Jinx, R(_1Min), Health, Monsters, |_| 1200.0),
    (ChampionId::Jinx, R(_1Max), Health, Monsters, |_| 1200.0),
    (ChampionId::KSante, W(Min), Damage, Monsters, |c| {
        by_rank(c.w_level(), 180.0, 80.0)
    }),
    (ChampionId::Kaisa, P(_1), Damage, Monsters, |_| 400.0),
    (ChampionId::Kalista, W(Void), Damage, NonChampions, |c| {
        by_rank(c.w_level(), 100.0, 25.0)
    }),
    (ChampionId::Kayle, E(Void), Damage, Monsters, |_| 400.0),
    (ChampionId::Kindred, E(Void), Health, Monsters, |_| 200.0),
    (ChampionId::Kled, W(Void), Health, Monsters, |_| 200.0),
    (ChampionId::KogMaw, W(Void), Damage, NonChampions, |_| 100.0),
    (ChampionId::Lillia, P(Void), Damage, Monsters, |c| {
        by_level(c, 70.0, 180.0)
    }),
    // 10 ticks
    (ChampionId::Malzahar, R(Min), Damage, NonChampions, |_| {
        120.0
    }),
    (ChampionId::Malzahar, R(Max), Damage, NonChampions, |_| {
        1200.0
    }),
    // Ticks every 0.25 seconds, for 2 seconds, twice
    (ChampionId::MonkeyKing, R(Min), Damage, Monsters, |c| {
        cyclone(c) / 4.0
    }),
    (ChampionId::MonkeyKing, R(Max), Damage, Monsters, |c| {
        cyclone(c) * 2.0
    }),
    (ChampionId::MonkeyKing, R(_1Max), Damage, Monsters, |c| {
        cyclone(c) * 4.0
    }),
    (ChampionId::Mordekaiser, P(Void), Damage, Monsters, |c| {
        by_level(c, 40.0, 200.0)
    }),
    // By the rank of Bellows Breath, from not learned
    (ChampionId::Ornn, P(Void), Damage, Monsters, |c| {
        200.0 + 60.0 * c.w_level()
    }),
    // Hits twice
    (ChampionId::Poppy, Q(Min), Health, NonChampions, |c| {
        by_rank(c.q_level(), 70.0, 35.0)
    }),
    (ChampionId::Poppy, Q(Max), Health, NonChampions, |c| {
        by_rank(c.q_level(), 140.0, 70.0)
    }),
    (ChampionId::Qiyana, R(Void), Health, Monsters, |c| {
        by_rank(c.r_level(), 500.0, 250.0) + 1.25 * c.bonus_ad()
    }),
    (ChampionId::Rell, E(Void), Damage, Monsters, |c| {
        by_level(c, 150.0, 300.0)
    }),
    (ChampionId::Rumble, P(Void), Health, Monsters, |c| {
        by_level_growth(c, 90.0, 175.0)
    }),
    // Each of two attacks
    (ChampionId::Sett, Q(Min), Damage, Monsters, |_| 400.0),
    (ChampionId::Sett, Q(Max), Damage, Monsters, |_| 800.0),
    (ChampionId::Singed, E(Void), Health, NonChampions, |_| 300.0),
    (ChampionId::Sion, P(Void), Damage, NonChampions, |_| 75.0),
    (ChampionId::Sion, W(Void), Damage, NonChampions, |_| 400.0),
    (ChampionId::Skarner, P(Void), Damage, Monsters, |c| {
        by_level(c, 100.0, 300.0)
    }),
    (ChampionId::Skarner, Q(Void), Health, Monsters, |c| {
        by_rank(c.q_level(), 150.0, 50.0)
    }),
    // Each of two attacks
    (ChampionId::Udyr, Q(Min), Damage, Monsters, |c| {
        15.0 + c.bonus_ad() + 0.5 * c.ability_power
    }),
    (ChampionId::Udyr, Q(Max), Damage, Monsters, |c| {
        2.0 * (15.0 + c.bonus_ad() + 0.5 * c.ability_power)
    }),
    (ChampionId::Urgot, P(Void), Damage, Monsters, |c| {
        by_level(c, 100.0, 360.0)
    }),
    (ChampionId::Varus, W(_1Min), Damage, Monsters, |_| 120.0),
    (ChampionId::Varus, W(_1Max), Damage, Monsters, |_| 360.0),
    (ChampionId::Varus, W(_2), Damage, Monsters, |_| 360.0),
    (ChampionId::Varus, W(Min), Damage, Monsters, |_| 360.0),
    (ChampionId::Varus, W(Max), Damage, Monsters, |_| 360.0),
    (ChampionId::Vi, W(Void), Damage, NonChampions, |_| 300.0),
    (ChampionId::Viego, Q(Min), Damage, Monsters, |_| 80.0),
    (ChampionId::Viego, Q(Max), Damage, Monsters, |_| 80.0),
    (ChampionId::Volibear, E(Void), Damage, NonChampions, |c| {
        by_rank(c.e_level(), 150.0, 115.0) + 0.7 * c.ability_power
    }),
    (ChampionId::Warwick, Q(Void), Damage, Monsters, |c| {
        by_rank(c.q_level(), 150.0, 15.0) + 1.2 * c.attack_damage + c.ability_power
    }),
    (ChampionId::XinZhao, R(Void), Damage, NonChampions, |_| {
        600.0
    }),
    (ChampionId::Zaahen, E(Void), Damage, Monsters, |_| 400.0),
    (ChampionId::Zac, W(Void), Health, NonChampions, |_| 200.0),
    (ChampionId::Zeri, P(Max), Health, Monsters, |_| 300.0),
];

/// A context against `target_kind`, with `health` of which it has half left
fn ctx(level: f32, rank: u8, health: f32, map: MapMode, target_kind: TargetKind) -> Ctx {
    CtxFields {
        level,
        q_level: rank,
        w_level: rank,
        e_level: rank,
        r_level: rank.min(3),
        ability_power: 120.0,
        attack_damage: 150.0,
        base_ad: 90.0,
        max_health: 2500.0,
        current_health: 2500.0,
        base_health: 1800.0,
        crit_chance: 25.0,
        stacks: 50.0,
        enemy_max_health: health,
        enemy_current_health: health / 2.0,
        target_kind,
        map,
        ..Default::default()
    }
    .build()
}

#[test]
fn caps_limit_the_damage_against_their_targets_only() {
    for &(champion_id, ability, part, targets, cap) in CAPS {
        let name = format!("{champion_id:?} {ability:?}");
        let mut limited = 0;

        for (level, rank) in [(1.0, 1), (11.0, 3), (18.0, 5)] {
            for map in [MapMode::Default, MapMode::Aram, MapMode::Arena] {
                for health in [100.0, 1500.0, 100_000.0] {
                    let eval = |health, kind| {
                        champion_id.eval(&ctx(level, rank, health, map, kind), ability)
                    };

                    // Champions take the damage that no cap limits
                    let damage = eval(health, TargetKind::Champion);
                    // What a cap of the health part leaves alone
                    let rest = match part {
                        Damage => 0.0,
                        Health => eval(0.0, TargetKind::Champion),
                    };

                    for kind in KINDS {
                        let ctx = ctx(level, rank, health, map, kind);
                        let expected = match targets.contains(kind) {
                            true => rest + (damage - rest).min(cap(&ctx)),
                            false => damage,
                        };
                        let result = eval(health, kind);

                        assert!(
                            (result - expected).abs() <= 0.001 * expected.max(1.0),
                            "{name} against a {kind:?} with {health} health at level {level}, \
                             {map:?}: {result}, expected {expected}"
                        );

                        limited += (expected < damage) as usize;
                    }
                }
            }
        }

        assert!(limited > 0, "{name} is never limited");
    }
}

#[test]
fn no_other_damage_of_these_champions_scales_with_the_health_of_monsters() {
    let champions = CAPS
        .iter()
        .map(|cap| cap.0)
        .chain(BONUSES.iter().map(|bonus| bonus.0))
        .collect::<BTreeSet<_>>();

    let uncapped = champions
        .into_iter()
        .flat_map(|champion_id| {
            champion_id
                .metadata()
                .iter()
                .map(move |metadata| (champion_id, metadata.kind))
        })
        .filter(|&(champion_id, ability)| {
            let [low, high] = [100_000.0, 200_000.0].map(|health| {
                let ctx = ctx(18.0, 5, health, MapMode::Default, TargetKind::Monster);
                champion_id.eval(&ctx, ability)
            });

            high > low
        })
        .collect::<BTreeSet<_>>();

    let known = [
        // Only champions receive these
        (ChampionId::Camille, R(Void)),
        (ChampionId::Kayn, R(_1)),
        (ChampionId::Kled, R(Min)),
        (ChampionId::Kled, R(Max)),
        (ChampionId::Viego, R(Max)),
        // Its physical part is capped, and the wiki doesn't tell about its true damage
        (ChampionId::KSante, W(Max)),
        // Capped at 9999
        (ChampionId::Maokai, Q(Void)),
        // The wiki has no cap for them
        (ChampionId::KSante, P(_1)),
        (ChampionId::Udyr, Q(_1)),
        (ChampionId::Shyvana, E(Void)),
        (ChampionId::Shyvana, E(Min)),
        (ChampionId::Shyvana, E(Max)),
        // Capped against epic monsters only
        (ChampionId::Renata, P(Void)),
        (ChampionId::Sejuani, P(Void)),
        (ChampionId::Zed, P(Void)),
        // Its cap isn't applied yet
        (ChampionId::Smolder, Q(Min)),
        (ChampionId::Smolder, Q(Max)),
    ]
    .into_iter()
    .collect::<BTreeSet<_>>();

    assert_eq!(uncapped, known);
}

/// The physical damage of Path Maker is capped inside its total with All Out
#[test]
fn a_damage_made_from_a_capped_one_is_capped() {
    let eval = |kind, ability| {
        ChampionId::KSante.eval(&ctx(18.0, 5, 100_000.0, MapMode::Default, kind), ability)
    };
    let [champion, monster] =
        [TargetKind::Champion, TargetKind::Monster].map(|kind| eval(kind, W(Max)));
    let physical = eval(TargetKind::Champion, W(Min));

    assert!((monster - (champion - physical + 500.0)).abs() < 1.0);
}

/// A damage against `kind`, as champions take it, and what the formulas read
struct Hit {
    champion_id: ChampionId,
    kind: TargetKind,
    /// Against `kind`
    ctx: Ctx,
    /// The same one against a champion
    champion: Ctx,
    /// The part that scales with the health of the target
    health: f32,
    rest: f32,
}

impl Hit {
    fn total(&self) -> f32 {
        self.rest + self.health
    }

    /// `damage` against `targets`, else the damage of champions
    fn when(&self, targets: TargetGroup, damage: f32) -> f32 {
        match targets.contains(self.kind) {
            true => damage,
            false => self.total(),
        }
    }

    /// The value for `kind`, of minions, monsters and epic monsters. 1 for champions
    fn pick(&self, [minion, monster, epic]: [f32; 3]) -> f32 {
        match self.kind {
            TargetKind::Champion => 1.0,
            TargetKind::Minion => minion,
            TargetKind::Monster => monster,
            TargetKind::EpicMonster => epic,
        }
    }

    fn ratio(&self, ratios: [f32; 3]) -> f32 {
        self.total() * self.pick(ratios)
    }

    /// Another damage of the same champion, as champions take it
    fn other(&self, ability: AbilityId) -> f32 {
        self.champion_id.eval(&self.champion, ability)
    }
}

type Bonus = (ChampionId, &'static [AbilityId], fn(&Hit) -> f32);

/// Only monsters, epic or not
const fn monsters(ratio: f32) -> [f32; 3] {
    [1.0, ratio, ratio]
}

/// Only minions
const fn minions(ratio: f32) -> [f32; 3] {
    [ratio, 1.0, 1.0]
}

/// The Darkin Blade deals 25 more to monsters on the first cast, increased as its base
/// damage: 1.75 by the Sweetspot, and 1.25 and 1.5 by the next casts. Minions take a
/// share of it, at levels 1, 6, 11 and 16
fn darkin_blade(h: &Hit, increase: f32) -> f32 {
    let share = match h.ctx.level {
        ..6.0 => 0.55,
        ..11.0 => 0.6,
        ..16.0 => 0.65,
        _ => 0.7,
    };

    match Monsters.contains(h.kind) {
        true => h.total() + 25.0 * increase,
        false => h.ratio(minions(share)),
    }
}

/// Snip Snip! with `passives` hits of A Thousand Cuts
fn snips(h: &Hit, passives: f32) -> f32 {
    match h.kind {
        TargetKind::Minion => 0.8 * h.total(),
        _ => h.rest + h.health.min(passives * thousand_cuts(&h.ctx)),
    }
}

const BONUSES: &[Bonus] = &[
    (ChampionId::Aatrox, &[Q(_1Min)], |h| darkin_blade(h, 1.0)),
    (ChampionId::Aatrox, &[Q(_1Max)], |h| darkin_blade(h, 1.75)),
    (ChampionId::Aatrox, &[Q(_2Min)], |h| darkin_blade(h, 1.25)),
    (ChampionId::Aatrox, &[Q(_2Max)], |h| {
        darkin_blade(h, 1.25 * 1.75)
    }),
    (ChampionId::Aatrox, &[Q(_3Min)], |h| darkin_blade(h, 1.5)),
    (ChampionId::Aatrox, &[Q(_3Max)], |h| {
        darkin_blade(h, 1.5 * 1.75)
    }),
    (ChampionId::Aatrox, &[Q(Min)], |h| darkin_blade(h, 3.75)),
    (ChampionId::Aatrox, &[Q(Max)], |h| {
        darkin_blade(h, 3.75 * 1.75)
    }),
    // Minions have no tether, whose second hit makes the total of the others
    (ChampionId::Aatrox, &[W(Min)], |h| h.ratio(minions(2.0))),
    (ChampionId::Akshan, &[Q(Min), Q(Max)], |h| {
        h.when(NonChampions, h.total() * by_rank(h.ctx.q_level(), 0.4, 0.1))
    }),
    (
        ChampionId::Ambessa,
        &[Q(Min), Q(Max), Q(_1Min), Q(_1Max)],
        |h| {
            let cap = by_level(&h.ctx, 100.0, 300.0);
            h.when(Monsters, h.rest + 75.0 + h.health.min(cap))
        },
    ),
    (
        ChampionId::Aurora,
        &[Q(Min), Q(Max), Q(_1Min), Q(_1Max)],
        |h| h.ratio([0.4, 0.5, 0.5]),
    ),
    (ChampionId::Belveth, &[Q(Void)], |h| {
        h.when(Monsters, h.total() + 70.0)
    }),
    (ChampionId::Belveth, &[E(Min), E(Max)], |h| {
        h.ratio(monsters(2.0))
    }),
    (ChampionId::Belveth, &[R(Void)], |h| {
        h.when(Monsters, h.total().min(1500.0))
    }),
    // One stack, of 16 ticks
    (ChampionId::Brand, &[P(Void)], |h| {
        let cap = h.pick([0.0, 200.0, 320.0]);
        h.when(Monsters, (h.total() * 2.7).min(cap))
    }),
    (ChampionId::Brand, &[P(_1)], |h| {
        let cap = match h.ctx.level {
            ..6.0 => 270.0,
            ..11.0 => 355.0,
            ..16.0 => 440.0,
            _ => 525.0,
        };
        h.when(Monsters, h.total().min(cap))
    }),
    (ChampionId::Briar, &[W(Void)], |h| {
        h.when(NonChampions, h.rest * 1.1 + (h.health * 1.1).min(400.0))
    }),
    // 110% AD instead of 60% to 80%
    (ChampionId::Caitlyn, &[P(Void)], |h| {
        let ratio = match h.ctx.level {
            ..7.0 => 0.6,
            ..13.0 => 0.7,
            _ => 0.8,
        };
        h.when(
            NonChampions,
            h.total() + (1.1 - ratio) * h.ctx.attack_damage,
        )
    }),
    (ChampionId::Camille, &[W(Min)], |h| h.ratio([1.0, 0.5, 1.0])),
    (ChampionId::Camille, &[W(Max)], |h| {
        let ratio = h.pick([1.0, 0.5, 1.0]);
        h.when(Monsters, h.rest * ratio + (h.health * ratio).min(300.0))
    }),
    (ChampionId::Chogath, &[E(Min)], |h| {
        let damage = by_rank(h.ctx.e_level(), 110.0, 50.0) + 0.3 * h.ctx.ability_power;
        h.when(Monsters, damage)
    }),
    (ChampionId::Chogath, &[E(Max)], |h| {
        let damage = by_rank(h.ctx.e_level(), 330.0, 150.0) + 0.9 * h.ctx.ability_power;
        h.when(Monsters, damage)
    }),
    (ChampionId::Chogath, &[R(Void)], |h| {
        let damage = 1200.0 + 0.5 * h.ctx.ability_power + 0.1 * h.ctx.bonus_health();
        h.when(NonChampions, damage)
    }),
    (ChampionId::Darius, &[P(Min), P(Max)], |h| {
        h.ratio(monsters(2.5))
    }),
    (ChampionId::Diana, &[P(Void)], |h| h.ratio(monsters(2.7))),
    (ChampionId::DrMundo, &[E(Min), E(Max)], |h| {
        h.ratio([1.4; 3])
    }),
    (ChampionId::Ekko, &[P(Void)], |h| h.ratio(monsters(2.7))),
    (ChampionId::Ezreal, &[R(Void)], |h| {
        let ctx = &h.ctx;
        let modified =
            by_rank(ctx.r_level(), 150.0, 75.0) + ctx.bonus_ad() + 1.1 * ctx.ability_power;

        match h.kind {
            TargetKind::Minion | TargetKind::Monster => modified,
            _ => h.total(),
        }
    }),
    (ChampionId::Fiddlesticks, &[Q(Min), Q(Max)], |h| {
        h.when(Monsters, h.total().min(400.0))
    }),
    (ChampionId::Fiddlesticks, &[W(Min)], |h| {
        h.ratio([0.5, 1.35, 1.35])
    }),
    (
        ChampionId::Fiddlesticks,
        &[W(Max), W(_1)],
        |h| match Monsters.contains(h.kind) {
            true => h.rest * 1.35 + (h.health * 1.35).min(400.0),
            false => h.ratio([0.5, 1.0, 1.0]),
        },
    ),
    (ChampionId::Fizz, &[W(Void), W(_1)], |h| {
        h.when(Monsters, h.total() + 90.0)
    }),
    (ChampionId::Galio, &[E(Void)], |h| h.ratio([0.8; 3])),
    (ChampionId::Hwei, &[E(_1)], |h| h.ratio([0.6, 1.35, 1.35])),
    (ChampionId::Hwei, &[W(Min)], |h| h.ratio([0.5, 0.5, 1.0])),
    // The bonus damage of low health targets is capped at 300
    (ChampionId::Hwei, &[W(Max)], |h| {
        let ratio = h.pick([0.5, 0.5, 1.0]);
        let base = h.other(W(Min)) * ratio;
        let bonus = h.total() * ratio - base;

        match Monsters.contains(h.kind) {
            true => base + bonus.min(300.0),
            false => base + bonus,
        }
    }),
    (ChampionId::Jayce, &[Q(_1), Q(Min), Q(Max)], |h| {
        h.when(Monsters, h.total() + 10.0)
    }),
    (ChampionId::Kalista, &[E(Void), E(_1)], |h| {
        h.ratio([1.0, 1.0, 0.5])
    }),
    (ChampionId::Kayn, &[Q(Min)], |h| {
        h.when(NonChampions, h.total() + 40.0)
    }),
    (ChampionId::Kayn, &[Q(Max)], |h| {
        h.when(NonChampions, h.total() + 80.0)
    }),
    (ChampionId::Kennen, &[E(Void)], |h| h.ratio([0.65; 3])),
    (ChampionId::Kindred, &[W(Void)], |h| {
        let cap = 112.5 + 15.0 * h.ctx.stacks;
        h.when(Monsters, h.rest * 1.65 + (h.health * 1.65).min(cap))
    }),
    (ChampionId::Malphite, &[W(_1), W(_2)], |h| {
        h.ratio(monsters(1.8))
    }),
    (ChampionId::Malzahar, &[W(Void)], |h| {
        h.ratio([1.0, 1.0, 0.5])
    }),
    (ChampionId::Maokai, &[Q(Void)], |h| {
        h.when(Monsters, h.total() + by_rank(h.ctx.q_level(), 150.0, 10.0))
    }),
    // The first hit, one of the next at 25%, and all of 1 and 3
    (ChampionId::MasterYi, &[Q(Min)], |h| {
        h.when(Monsters, h.total() + by_rank(h.ctx.q_level(), 60.0, 25.0))
    }),
    (ChampionId::MasterYi, &[Q(_1)], |h| {
        let bonus = 0.25 * by_rank(h.ctx.q_level(), 60.0, 25.0);
        h.when(Monsters, h.total() + bonus)
    }),
    (ChampionId::MasterYi, &[Q(Max)], |h| {
        let bonus = 1.75 * by_rank(h.ctx.q_level(), 60.0, 25.0);
        h.when(Monsters, h.total() + bonus)
    }),
    (
        ChampionId::Morgana,
        &[W(Min), W(Max), W(_1Min), W(_1Max)],
        |h| h.ratio(monsters(1.7)),
    ),
    // Only the first hit
    (ChampionId::Nautilus, &[E(Min), E(Max)], |h| {
        let first = by_rank(h.ctx.e_level(), 125.0, 40.0) + 0.5 * h.ctx.ability_power;
        h.when(Monsters, h.total() - h.other(E(Min)) + first)
    }),
    (ChampionId::Neeko, &[Q(Min), Q(_1)], |h| {
        h.when(Monsters, h.total() + by_rank(h.ctx.q_level(), 35.0, 15.0))
    }),
    (ChampionId::Neeko, &[Q(Max)], |h| {
        let bonus = 3.0 * by_rank(h.ctx.q_level(), 35.0, 15.0);
        h.when(Monsters, h.total() + bonus)
    }),
    (ChampionId::Neeko, &[W(Void)], |h| {
        h.when(Monsters, h.total() + 75.0)
    }),
    (ChampionId::Nunu, &[Q(Void)], |h| {
        h.when(NonChampions, by_rank(h.ctx.q_level(), 400.0, 200.0))
    }),
    (ChampionId::Olaf, &[Q(Void)], |h| {
        h.when(Monsters, h.total() + by_rank(h.ctx.q_level(), 20.0, 25.0))
    }),
    (
        ChampionId::Pantheon,
        &[Q(_1Min), Q(_1Max), Q(_2Min), Q(_2Max), Q(_3Min), Q(_3Max)],
        |h| h.ratio([0.7, 0.8, 0.8]),
    ),
    (
        ChampionId::Qiyana,
        &[Q(Min), Q(Max), Q(_1), Q(_2), Q(_3)],
        |h| h.ratio(monsters(1.6)),
    ),
    (ChampionId::Quinn, &[P(Void)], |h| {
        h.when(Monsters, h.total() + 75.0)
    }),
    (ChampionId::Quinn, &[Q(Void)], |h| h.ratio(monsters(2.0))),
    (ChampionId::Renata, &[P(Void)], |h| {
        h.when(TargetGroup::EpicMonsters, h.total().min(150.0))
    }),
    (ChampionId::Rengar, &[W(Void)], |h| {
        h.when(Monsters, h.total() + by_level(&h.ctx, 65.0, 130.0))
    }),
    (ChampionId::Sejuani, &[P(Void)], |h| {
        h.when(TargetGroup::EpicMonsters, h.total().min(250.0))
    }),
    (ChampionId::Sett, &[E(Void)], |h| {
        h.when(Monsters, h.total() + by_level(&h.ctx, 125.0, 250.0))
    }),
    (ChampionId::Shaco, &[W(Min), W(Max)], |h| {
        h.when(Monsters, h.total() + by_rank(h.ctx.w_level(), 20.0, 15.0))
    }),
    // Each of 3 attacks has the cap
    (ChampionId::Shen, &[Q(Min), Q(_1Min)], |h| {
        let cap = by_rank(h.ctx.q_level(), 120.0, 20.0);
        h.when(Monsters, (h.total() * 2.0).min(cap))
    }),
    (ChampionId::Shen, &[Q(Max), Q(_1Max)], |h| {
        let cap = 3.0 * by_rank(h.ctx.q_level(), 120.0, 20.0);
        h.when(Monsters, (h.total() * 2.0).min(cap))
    }),
    (ChampionId::Shyvana, &[Q(Void)], |h| {
        h.when(Monsters, h.total() + 10.0)
    }),
    (ChampionId::Sion, &[Q(Min), Q(Max)], |h| {
        h.ratio([0.6, 1.65, 1.65])
    }),
    (ChampionId::Smolder, &[R(Min), R(Max)], |h| {
        h.ratio([0.5; 3])
    }),
    (ChampionId::Sylas, &[P(Min), P(Max)], |h| {
        h.ratio(monsters(1.15))
    }),
    // The bonus is of each shard, so it changes as the shard does: 1.8 empowered, 0.4
    // for the ones after the first, and 2.6 all of them
    (ChampionId::Taliyah, &[Q(Min)], |h| {
        h.when(Monsters, h.total() + by_rank(h.ctx.q_level(), 20.0, 5.0))
    }),
    (ChampionId::Taliyah, &[Q(_1)], |h| {
        let bonus = 1.8 * by_rank(h.ctx.q_level(), 20.0, 5.0);
        h.when(Monsters, h.total() + bonus)
    }),
    (ChampionId::Taliyah, &[Q(_2)], |h| {
        let bonus = 0.4 * by_rank(h.ctx.q_level(), 20.0, 5.0);
        h.when(Monsters, h.total() + bonus)
    }),
    (ChampionId::Taliyah, &[Q(Max)], |h| {
        let bonus = 2.6 * by_rank(h.ctx.q_level(), 20.0, 5.0);
        h.when(Monsters, h.total() + bonus)
    }),
    (ChampionId::Taliyah, &[E(Void), E(_1), E(_2)], |h| {
        h.ratio(monsters(2.25))
    }),
    (ChampionId::Teemo, &[E(Void), E(Min), E(Max)], |h| {
        h.ratio(monsters(1.6))
    }),
    (ChampionId::Vayne, &[W(Void)], |h| {
        h.when(Monsters, by_rank(h.ctx.w_level(), 140.0, 15.0))
    }),
    (ChampionId::Vex, &[P(Void)], |h| {
        let damage = match h.ctx.level {
            ..6.0 => 40.0,
            ..9.0 => 45.0,
            ..13.0 => 50.0,
            ..16.0 => 55.0,
            _ => 60.0,
        };
        h.when(NonChampions, damage)
    }),
    (ChampionId::Zaahen, &[Q(Void), Q(Min), Q(Max)], |h| {
        h.ratio(monsters(2.0))
    }),
    (ChampionId::Zaahen, &[E(Min), E(Max)], |h| {
        h.when(Monsters, h.total() + 50.0)
    }),
    (ChampionId::Zed, &[P(Void)], |h| match h.kind {
        TargetKind::EpicMonster => (h.total() * 0.75).min(175.0),
        _ => h.ratio([1.0, 0.75, 1.0]),
    }),
    // Infernum's bolts deal 75% of the attack, 100% from level 9
    (ChampionId::Aphelios, &[P(_4)], |h| {
        h.ratio(minions(match h.ctx.level {
            ..9.0 => 23.0 / 75.0,
            _ => 0.3,
        }))
    }),
    (ChampionId::Evelynn, &[E(Void), E(_1)], |h| {
        h.when(Monsters, h.rest + h.health.clamp(25.0, 450.0))
    }),
    (ChampionId::Gragas, &[Q(Min), Q(Max)], |h| {
        h.ratio(minions(0.7))
    }),
    // The center of each snip applies her passive
    (ChampionId::Gwen, &[Q(_1), Q(_2)], |h| snips(h, 1.0)),
    (ChampionId::Gwen, &[Q(Min)], |h| snips(h, 2.0)),
    (ChampionId::Gwen, &[Q(Max)], |h| snips(h, 6.0)),
    (ChampionId::Gwen, &[Q(_3), Q(_4), Q(_5Min), Q(_5Max)], |h| {
        h.ratio(minions(0.8))
    }),
    (ChampionId::Hecarim, &[Q(Void)], |h| h.ratio(minions(0.6))),
    // The rockets after the first one deal three times their damage
    (ChampionId::Heimerdinger, &[W(Max)], |h| {
        h.when(Minions, 3.0 * h.total() - 2.0 * h.other(W(Min)))
    }),
    // 20 full rockets
    (ChampionId::Heimerdinger, &[W(_1Max)], |h| {
        let rocket = by_rank(h.ctx.r_level(), 135.0, 45.0) + 0.45 * h.ctx.ability_power;
        h.when(Minions, 20.0 * rocket)
    }),
    (ChampionId::Irelia, &[Q(Void)], |h| {
        h.when(Minions, h.total() + 50.0 + 11.0 * (h.ctx.level - 1.0))
    }),
    (ChampionId::Jhin, &[W(Void)], |h| h.ratio(minions(0.75))),
    (ChampionId::Jhin, &[E(Void)], |h| h.ratio(minions(0.65))),
    (ChampionId::KSante, &[P(Void)], |h| match h.kind {
        TargetKind::Minion => h.rest + h.health.max(10.0 + 5.0 * h.ctx.level),
        _ => h.rest + h.health.min(15.0 + 5.0 * h.ctx.level),
    }),
    // Every missile is a full one
    (ChampionId::Kaisa, &[Q(Max)], |h| {
        h.when(Minions, 6.0 * h.other(Q(Min)))
    }),
    (ChampionId::Kaisa, &[Q(_1)], |h| {
        h.when(Minions, 12.0 * h.other(Q(Min)))
    }),
    // Of the orb, not of its mark
    (ChampionId::Leblanc, &[Q(Min), Q(Max)], |h| {
        h.when(Minions, h.total() + 10.0 + 8.0 * (h.ctx.level - 1.0))
    }),
    (ChampionId::Lillia, &[W(Min), W(Max)], |h| {
        h.ratio(minions(0.5))
    }),
    (ChampionId::Lucian, &[P(Void)], |h| {
        h.when(Minions, h.ctx.attack_damage)
    }),
    (ChampionId::Lucian, &[R(Min), R(Max)], |h| {
        h.ratio(minions(2.0))
    }),
    (ChampionId::Lulu, &[Q(Min), Q(Max), Q(_1)], |h| {
        h.ratio(minions(0.7))
    }),
    // The whole explosion, without the two Saplings
    (ChampionId::Maokai, &[E(Max)], |h| {
        h.when(Minions, h.other(E(Min)))
    }),
    (ChampionId::Mel, &[E(Void), E(_1)], |h| {
        h.ratio(minions(0.5))
    }),
    (ChampionId::MissFortune, &[P(Void)], |h| {
        h.ratio(minions(0.5))
    }),
    // Minions take the minimum, whatever their health
    (ChampionId::Ornn, &[W(Min)], |h| {
        let rank = h.ctx.w_level();
        match h.kind {
            TargetKind::Minion => by_rank(rank, 16.0, 10.0),
            _ => h.total().min(by_rank(rank, 52.0, 12.0)),
        }
    }),
    (ChampionId::Ornn, &[W(Max)], |h| {
        let rank = h.ctx.w_level();
        match h.kind {
            TargetKind::Minion => by_rank(rank, 80.0, 50.0),
            _ => h.total().min(by_rank(rank, 260.0, 60.0)),
        }
    }),
    (ChampionId::Pantheon, &[W(Void)], |h| {
        h.when(NonChampions, h.total().clamp(60.0, 150.0))
    }),
    (ChampionId::Rammus, &[E(Void)], |h| {
        h.when(
            Monsters,
            by_rank(h.ctx.e_level(), 80.0, 20.0) + 0.7 * h.ctx.ability_power,
        )
    }),
    // The cap is of the total of a cast
    (
        ChampionId::Rumble,
        &[Q(Min), Q(Max), Q(_1Min), Q(_1Max)],
        |h| match h.kind {
            TargetKind::Minion => 0.7 * h.total(),
            _ => h.rest + h.health.min(flamespitter(&h.ctx)),
        },
    ),
    (ChampionId::Samira, &[R(Min), R(Max)], |h| {
        h.ratio(minions(0.25))
    }),
    // Not increased by their missing health
    (ChampionId::Seraphine, &[Q(Max)], |h| {
        h.when(Minions, h.other(Q(Min)))
    }),
    (ChampionId::Seraphine, &[E(Void)], |h| h.ratio(minions(0.7))),
    (ChampionId::Sivir, &[W(Min), W(Max)], |h| {
        h.ratio(minions(0.65))
    }),
    (ChampionId::Swain, &[W(Void)], |h| h.ratio(minions(0.5))),
    // Only the explosion, not the chains before it
    (ChampionId::Sylas, &[Q(Min)], |h| h.ratio(minions(0.4))),
    (ChampionId::Sylas, &[Q(Max)], |h| {
        h.when(Minions, h.total() - 0.6 * h.other(Q(Min)))
    }),
    (ChampionId::Udyr, &[R(Min), R(Max)], |h| {
        h.ratio(minions(match h.ctx.level {
            ..6.0 => 0.5,
            ..11.0 => 0.6,
            ..16.0 => 0.7,
            _ => 0.8,
        }))
    }),
    (ChampionId::Urgot, &[W(Void)], |h| {
        h.when(NonChampions, h.total().max(50.0))
    }),
    (ChampionId::Xayah, &[E(Void)], |h| h.ratio(minions(0.5))),
    (ChampionId::XinZhao, &[W(Min), W(Max), W(_1)], |h| {
        let share = 0.5 + 0.5 / 15.0 * (h.ctx.level - 1.0);
        h.ratio(minions(share.min(1.0)))
    }),
    // The total of the physical and the magic halves
    (ChampionId::Yone, &[W(Void)], |h| {
        let level = h.ctx.level;
        match h.kind {
            TargetKind::Minion => h.total().max(match level {
                ..=8.0 => 30.0 + 10.0 * level,
                ..=13.0 => 110.0 + 20.0 * (level - 8.0),
                _ => 210.0 + 40.0 * (level - 13.0),
            }),
            _ => h.total().min(140.0 + 10.0 * level),
        }
    }),
    (ChampionId::Yorick, &[E(Void)], |h| {
        let rank = h.ctx.e_level();
        let power = h.ctx.ability_power;
        match h.kind {
            TargetKind::Minion => h.total().max(by_rank(rank, 70.0, 35.0) + power),
            _ => h.total().min(by_rank(rank, 50.0, 25.0) + power),
        }
    }),
    (ChampionId::Yunara, &[W(Void), W(_1), W(_2)], |h| {
        h.ratio(minions(match h.ctx.level {
            ..9.0 => 0.5,
            ..13.0 => 0.75,
            _ => 1.0,
        }))
    }),
    // The laser can't critically strike them
    (ChampionId::Zeri, &[W(_1)], |h| {
        h.when(Minions, h.other(W(Void)))
    }),
];

#[test]
fn damages_change_against_their_targets_only() {
    let mut failures = Vec::new();

    for &(champion_id, abilities, expected) in BONUSES {
        for &ability in abilities {
            let mut changed = false;
            let mut failure = None;

            for (level, rank) in [(1.0, 1), (11.0, 3), (18.0, 5)] {
                for map in [MapMode::Default, MapMode::Aram, MapMode::Arena] {
                    for health in [100.0, 1500.0, 100_000.0] {
                        for kind in KINDS {
                            let eval = |ctx: &Ctx| champion_id.eval(ctx, ability);
                            let champion = ctx(level, rank, health, map, TargetKind::Champion);
                            let rest = eval(&ctx(level, rank, 0.0, map, TargetKind::Champion));
                            let hit = Hit {
                                champion_id,
                                kind,
                                ctx: ctx(level, rank, health, map, kind),
                                champion,
                                health: eval(&champion) - rest,
                                rest,
                            };
                            let expected = match kind {
                                TargetKind::Champion => hit.total(),
                                _ => expected(&hit),
                            };
                            let result = eval(&hit.ctx);

                            changed |= (result - hit.total()).abs() > 0.5;

                            if (result - expected).abs() > 0.001 * expected.max(1.0) {
                                failure.get_or_insert_with(|| {
                                    format!(
                                        "{champion_id:?} {ability:?} against a {kind:?} with \
                                         {health} health at level {level}, {map:?}: {result}, \
                                         expected {expected}"
                                    )
                                });
                            }
                        }
                    }
                }
            }

            if !changed {
                failure.get_or_insert(format!("{champion_id:?} {ability:?} never changes"));
            }

            failures.extend(failure);
        }
    }

    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

/// Consume is magic damage to champions, and true damage to the others
#[test]
fn true_damage_ignores_the_resistance_of_a_magic_ability() {
    let damage = |target_kind| {
        let ctx = CtxFields {
            level: 18.0,
            q_level: 5,
            enemy_max_health: 3000.0,
            enemy_magic_resist: 150.0,
            target_kind,
            ..Default::default()
        }
        .build();

        // As the calculator applies the type of the damage
        ChampionId::Nunu.eval(&ctx, Q(Void)) * ctx.magic_multiplier()
    };

    assert!((damage(TargetKind::Monster) - 1200.0).abs() < 0.5);
    assert!(damage(TargetKind::Champion) < 220.0);
}

/// Damages of the target's health with a minimum against every target, champions included
#[test]
fn minimums_apply_against_every_target() {
    type Minimum = (ChampionId, AbilityId, fn(&Ctx) -> f32);

    let minimums: [Minimum; 7] = [
        (ChampionId::DrMundo, Q(Max), |c| {
            by_rank(c.q_level(), 80.0, 50.0)
        }),
        (ChampionId::Fiddlesticks, Q(Min), |c| {
            by_rank(c.q_level(), 40.0, 20.0)
        }),
        (ChampionId::Fiddlesticks, Q(Max), |c| {
            by_rank(c.q_level(), 80.0, 40.0)
        }),
        (ChampionId::Illaoi, W(Max), |c| {
            by_rank(c.w_level(), 20.0, 10.0)
        }),
        (ChampionId::JarvanIV, P(Void), |_| 20.0),
        (ChampionId::Ornn, W(Min), |c| {
            by_rank(c.w_level(), 16.0, 10.0)
        }),
        (ChampionId::Ornn, W(Max), |c| {
            by_rank(c.w_level(), 80.0, 50.0)
        }),
    ];

    for (champion_id, ability, minimum) in minimums {
        for (level, rank) in [(1.0, 1), (11.0, 3), (18.0, 5)] {
            for kind in KINDS {
                let eval = |health| {
                    let ctx = ctx(level, rank, health, MapMode::Default, kind);
                    (champion_id.eval(&ctx, ability), minimum(&ctx))
                };
                let name = format!("{champion_id:?} {ability:?} against a {kind:?}");
                let (damage, minimum) = eval(10.0);
                assert!((damage - minimum).abs() < 0.01, "{name}: {damage}");

                if kind == TargetKind::Champion {
                    let (damage, minimum) = eval(100_000.0);
                    assert!(damage > 2.0 * minimum, "{name}: {damage}");
                }
            }
        }
    }
}

#[test]
fn frenzying_taunt_damages_monsters_only() {
    let damage = |kind| {
        let ctx = ctx(18.0, 5, 3000.0, MapMode::Default, kind);
        ChampionId::Rammus.eval(&ctx, E(Void))
    };

    assert_eq!(KINDS.map(damage), [0.0, 0.0, 244.0, 244.0]);
}
