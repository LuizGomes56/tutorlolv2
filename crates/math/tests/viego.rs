//! Viego's Blade of the Ruined King in combos: its passive's 170% critical
//! damage and the second strike of an attack against a marked target, checked
//! against the game: level 1, 62 AD, Q at rank 1 and Wit's End, against a target
//! without resistances at 1 of 1000 health

#![cfg(feature = "engine")]

use core::num::NonZeroU8;
use math::{
    AbilityId, AbilityName, ChampionId, ItemId, L_MSTR,
    calculator::calculator_with_combo,
    model::*,
};

const ATTACK_DAMAGE: f32 = 62.0;

fn input(abilities: AbilityLevels) -> InputGame<'static> {
    let enemies = Box::leak(Box::new([InputMinData {
        champion_id: ChampionId::Garen,
        level: NonZeroU8::new(1).unwrap(),
        stats: Some(EnemyStats {
            armor: 0.0,
            current_health: 1.0,
            magic_resist: 0.0,
            max_health: 1000.0,
        }),
        ..Default::default()
    }]));

    InputGame {
        active_player: InputActivePlayer {
            data: InputMinData {
                champion_id: ChampionId::Viego,
                items: &[ItemId::WitsEnd],
                level: NonZeroU8::new(1).unwrap(),
                stats: Some(PlayerStats {
                    attack_damage: ATTACK_DAMAGE,
                    attack_speed: 1.0,
                    crit_damage: 200.0,
                    max_health: 1000.0,
                    current_health: 1000.0,
                    armor_penetration_percent: 1.0,
                    magic_penetration_percent: 1.0,
                    ..PlayerStats::default()
                }),
                ..Default::default()
            },
            abilities,
            ..Default::default()
        },
        enemy_players: enemies,
        ..Default::default()
    }
}

const Q_ONLY: AbilityLevels = AbilityLevels {
    q: 1,
    w: 0,
    e: 0,
    r: 0,
};

/// The steps of `combo` against the enemy
fn steps(abilities: AbilityLevels, combo: &[ComboStep]) -> Vec<i32> {
    let output = calculator_with_combo(input(abilities), combo).unwrap();

    output.damages.combo(L_MSTR).unwrap().steps.to_vec()
}

/// The damage of `id` in the enemy's table
fn ability(id: AbilityId) -> i32 {
    let output = calculator_with_combo(input(Q_ONLY), &[]).unwrap();
    let index = ChampionId::Viego.index_of_ability(id).unwrap();

    output.damages.row(L_MSTR).abilities[index]
}

fn close(actual: i32, expected: i32, tolerance: i32) {
    assert!(
        (actual - expected).abs() <= tolerance,
        "damage {actual}, expected {expected} (+/- {tolerance})"
    );
}

#[test]
fn the_passive_deals_its_minimum_and_170_percent_of_it_on_a_critical_strike() {
    use AbilityName::{Max, Min};
    // 2% of 1 health is under the 10 minimum
    assert_eq!(ability(AbilityId::Q(Min)), 10);
    assert_eq!(ability(AbilityId::Q(Max)), 17);

    // The critical variant takes the place of the passive, it isn't added to it
    let attack = steps(Q_ONLY, &[ComboStep::Attack])[0];
    let crit = steps(Q_ONLY, &[ComboStep::Crit])[0];
    close(crit - attack, ATTACK_DAMAGE as i32 + 17 - 10, 1);
}

#[test]
fn an_attack_after_an_ability_strikes_again_with_on_hit_effects() {
    use ComboStep::{Ability, Attack};
    let q = Ability(AbilityId::Q(AbilityName::_1));
    let plain = steps(Q_ONLY, &[Attack])[0];
    let marked = steps(Q_ONLY, &[q, Attack])[1];

    // 20% AD (12), the passive's minimum (10) and Wit's End (45) again
    assert_eq!(ability(AbilityId::Q(AbilityName::_2)), 12);
    close(marked - plain, 12 + 10 + 45, 2);

    // The ability alone deals no second strike, and a mark is used once
    let twice = steps(Q_ONLY, &[q, q, Attack, Attack]);
    close(twice[2], marked, 1);
    close(twice[3], plain, 1);
}

#[test]
fn a_critical_second_strike_deals_critical_damage() {
    use ComboStep::{Ability, Crit};
    let q = Ability(AbilityId::Q(AbilityName::_1));
    let crit = steps(Q_ONLY, &[Crit])[0];
    let marked = steps(Q_ONLY, &[q, Crit])[1];

    // 12 doubled, the passive's critical 17 and Wit's End again
    close(marked - crit, 2 * 12 + 17 + 45, 2);
}

#[test]
fn the_second_strike_needs_blade_of_the_ruined_king() {
    use ComboStep::{Ability, Attack};
    let w_only = AbilityLevels {
        q: 0,
        w: 1,
        e: 0,
        r: 0,
    };
    let w = Ability(AbilityId::W(AbilityName::Void));

    // Spectral Maw marks, but without Q there is no second strike or passive
    let plain = steps(w_only, &[Attack])[0];
    let marked = steps(w_only, &[w, Attack])[1];
    close(marked, plain, 1);
}
