//! `calculator_with_combo` evaluates a combo on every row of the calculator,
//! monsters included, the same way `RealtimeBuilder::with_combo` does

#![cfg(feature = "engine")]

use core::num::NonZeroU8;
use math::{
    AbilityId, AbilityName, ChampionId, GameMap, ItemId, L_MSTR,
    calculator::{calculator, calculator_with_combo},
    combo::ComboError,
    model::*,
};

/// Enemies of every input, against which the combo is evaluated
fn enemies() -> &'static [InputMinData<'static, EnemyStats>] {
    Box::leak(Box::new([ChampionId::Garen, ChampionId::Ahri].map(
        |champion_id| InputMinData {
            champion_id,
            level: NonZeroU8::new(18).unwrap(),
            ..Default::default()
        },
    )))
}

fn input(champion_id: ChampionId, items: &'static [ItemId]) -> InputGame<'static> {
    InputGame {
        active_player: InputActivePlayer {
            data: InputMinData {
                champion_id,
                items,
                level: NonZeroU8::new(18).unwrap(),
                ..Default::default()
            },
            abilities: AbilityLevels {
                q: 5,
                w: 5,
                e: 5,
                r: 3,
            },
            ..Default::default()
        },
        enemy_players: enemies(),
        monsters: true,
        ..Default::default()
    }
}

#[test]
fn an_empty_combo_matches_the_calculator() {
    let input = input(ChampionId::Gnar, &[]);

    assert_eq!(
        calculator_with_combo(input, &[]).unwrap(),
        calculator(input)
    );
}

#[test]
fn every_row_has_the_combo_and_its_total() {
    use ComboStep::Attack;
    let output = calculator_with_combo(input(ChampionId::Gnar, &[]), &[Attack; 3]).unwrap();
    let w = AbilityId::W(AbilityName::Void);
    let w_index = ChampionId::Gnar.index_of_ability(w).unwrap();

    assert_eq!(&*output.combo, &[Attack; 3]);

    // Hyper procs on the third attack, against monsters and champions alike
    for r in 0..2 + L_MSTR {
        let damages = output.damages.row(r);
        let combo = output.damages.combo(r).unwrap();
        let basic = damages.attacks.basic_attack;
        let hyper = damages.abilities[w_index];

        assert_eq!(combo.steps.len(), 3);
        assert!((combo.steps[0] - basic).abs() <= 1, "row {r}");
        assert!((combo.steps[2] - (basic + hyper)).abs() <= 2, "row {r}");
        assert!(
            (combo.total - combo.steps.iter().sum::<i32>()).abs() <= 3,
            "row {r}"
        );
    }
}

#[test]
fn invalid_combos_are_rejected() {
    use ComboStep::Item;
    let error = calculator_with_combo(input(ChampionId::Gnar, &[]), &[Item(ItemId::NashorsTooth)]);

    assert!(matches!(error, Err(ComboError::NotOwned(_))));
}

#[test]
fn the_calculator_evaluates_the_input_combo() {
    use ComboStep::Attack;
    let input = InputGame {
        combo: &[Attack; 3],
        ..input(ChampionId::Gnar, &[])
    };

    assert_eq!(
        calculator(input),
        calculator_with_combo(input, &[Attack; 3]).unwrap()
    );
}

#[test]
fn the_calculator_drops_a_rejected_combo() {
    let input = InputGame {
        combo: &[ComboStep::Item(ItemId::NashorsTooth)],
        ..input(ChampionId::Gnar, &[])
    };
    let output = calculator(input);

    assert!(output.combo.is_empty());
    assert_eq!(output, calculator_with_combo(input, &[]).unwrap());
}

const FINAL_HOUR: AbilityId = AbilityId::R(AbilityName::Void);

/// What Vayne's R adds to a basic attack of a combo against the first enemy, before
/// its armor
fn final_hour(input: InputGame<'_>) -> f32 {
    use ComboStep::{Ability, Attack};

    let output = calculator_with_combo(input, &[Attack, Ability(FINAL_HOUR), Attack]).unwrap();
    let steps = output.damages.combo(0).unwrap().steps;
    let multiplier = output.damages.row(0).ctx.physical_multiplier();

    (steps[2] - steps[0]) as f32 / multiplier
}

#[test]
fn buffs_raise_inferred_and_supplied_attack_damage_alike() {
    let inferred = input(ChampionId::Vayne, &[ItemId::InfinityEdge]);
    let mut supplied = inferred;
    supplied.active_player.data.stats = Some(PlayerStats {
        attack_damage: 200.0,
        ..PlayerStats::default()
    });

    for input in [inferred, supplied] {
        let granted = final_hour(input);
        assert!((granted - 65.0).abs() <= 3.0, "{granted}");
    }
}

#[test]
fn buffs_change_no_row_of_the_calculator() {
    use ComboStep::{Ability, Attack};

    let inferred = input(ChampionId::Vayne, &[ItemId::InfinityEdge]);
    let mut supplied = inferred;
    supplied.active_player.data.stats = Some(PlayerStats {
        attack_damage: 200.0,
        ..PlayerStats::default()
    });

    for input in [inferred, supplied] {
        let plain = calculator(input);
        let output = calculator_with_combo(input, &[Ability(FINAL_HOUR), Attack]).unwrap();

        assert_eq!(plain.current_player, output.current_player);
        for r in 0..plain.damages.rows() {
            assert_eq!(plain.damages.row(r), output.damages.row(r), "row {r}");
        }
    }
}

#[test]
fn buffs_have_the_values_of_the_map() {
    let mut arena = input(ChampionId::Vayne, &[]);
    arena.game_map = GameMap::Arena;

    let granted = final_hour(arena);
    assert!((granted - 30.0).abs() <= 3.0, "{granted}");
}

#[test]
fn an_unlearned_buff_grants_nothing() {
    let mut input = input(ChampionId::Vayne, &[]);
    input.active_player.abilities.r = 0;

    assert_eq!(final_hour(input), 0.0);
}
