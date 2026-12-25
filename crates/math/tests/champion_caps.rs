//! Champions whose damage the wiki caps against monsters apply the cap inside the
//! formula of the ability, before the resistances. The caps here are written by
//! hand from the wiki, so they don't come from the parser that generates them

#![cfg(feature = "engine")]

use math::{AbilityId, AbilityName, ChampionId, Ctx};
use types::{
    CapTargets::{self, Monsters, NonChampions},
    CtxFields, MapMode, TargetKind,
};

use AbilityId::*;
use AbilityName::*;
use Part::*;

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

type Cap = (ChampionId, AbilityId, Part, CapTargets, fn(&Ctx) -> f32);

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
    // The center of each snip applies her passive
    (ChampionId::Gwen, Q(_1), Health, Monsters, thousand_cuts),
    (ChampionId::Gwen, Q(_2), Health, Monsters, thousand_cuts),
    (ChampionId::Gwen, Q(Min), Health, Monsters, |c| {
        2.0 * thousand_cuts(c)
    }),
    (ChampionId::Gwen, Q(Max), Health, Monsters, |c| {
        6.0 * thousand_cuts(c)
    }),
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
    (ChampionId::KSante, P(Void), Health, Monsters, |c| {
        15.0 + 5.0 * c.level
    }),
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
    (ChampionId::Ornn, W(Min), Damage, Monsters, |c| {
        by_rank(c.w_level(), 52.0, 12.0)
    }),
    (ChampionId::Ornn, W(Max), Damage, Monsters, |c| {
        by_rank(c.w_level(), 260.0, 60.0)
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
    // The total of a cast
    (ChampionId::Rumble, Q(Min), Health, Monsters, flamespitter),
    (ChampionId::Rumble, Q(Max), Health, Monsters, flamespitter),
    (ChampionId::Rumble, Q(_1Min), Health, Monsters, flamespitter),
    (ChampionId::Rumble, Q(_1Max), Health, Monsters, flamespitter),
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
    (ChampionId::Yorick, E(Void), Damage, Monsters, |c| {
        by_rank(c.e_level(), 50.0, 25.0) + c.ability_power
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
    const KINDS: [TargetKind; 4] = [
        TargetKind::Champion,
        TargetKind::Minion,
        TargetKind::Monster,
        TargetKind::EpicMonster,
    ];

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
    let mut champions = CAPS.iter().map(|cap| cap.0).collect::<Vec<_>>();
    champions.dedup();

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
        .collect::<Vec<_>>();

    let known = [
        // Its physical part is capped, and the wiki doesn't tell about its true damage
        (ChampionId::KSante, W(Max)),
        // Capped after the damage that monsters receive is increased, not written yet
        (ChampionId::Kindred, W(Void)),
        // Only champions receive these
        (ChampionId::Kled, R(Min)),
        (ChampionId::Kled, R(Max)),
        (ChampionId::Viego, R(Max)),
    ];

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
