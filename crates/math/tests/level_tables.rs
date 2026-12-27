//! Damages by level that stop growing before level 18, with the values of the wiki

#![cfg(feature = "engine")]

use math::{
    AbilityId::{self, *},
    AbilityName::*,
    ChampionId,
};
use types::CtxFields;

fn damage(champion_id: ChampionId, ability: AbilityId, level: f32) -> f32 {
    let ctx = CtxFields {
        level,
        q_level: 1,
        enemy_max_health: 2000.0,
        enemy_current_health: 1000.0,
        ..Default::default()
    }
    .build();

    champion_id.eval(&ctx, ability)
}

fn check(champion_id: ChampionId, ability: AbilityId, expected: &[(f32, f32)]) {
    for &(level, expected) in expected {
        let result = damage(champion_id, ability, level);
        assert!(
            (result - expected).abs() < 0.01,
            "{champion_id:?} {ability:?} at level {level}: {result}, expected {expected}"
        );
    }
}

/// "1% * level, capped at level 10", of the target's current health
#[test]
fn weakened_soul_stops_at_level_10() {
    let expected = [
        (1.0, 10.0),
        (9.0, 90.0),
        (10.0, 100.0),
        (11.0, 100.0),
        (18.0, 100.0),
    ];
    check(ChampionId::Senna, P(Void), &expected);
}

/// 5 to 60 over 12 levels, which Tongue Lash adds to its damage
#[test]
fn an_acquired_taste_stops_at_level_12() {
    let expected = [
        (1.0, 5.0),
        (11.0, 55.0),
        (12.0, 60.0),
        (13.0, 60.0),
        (18.0, 60.0),
    ];
    check(ChampionId::TahmKench, P(Void), &expected);

    let tongue_lash = expected.map(|(level, damage)| (level, 75.0 + damage));
    check(ChampionId::TahmKench, Q(Min), &tongue_lash);
    check(ChampionId::TahmKench, Q(Max), &tongue_lash);
}
