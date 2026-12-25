//! `calculator_with_combo` evaluates a combo on every row of the calculator,
//! monsters included, the same way `RealtimeBuilder::with_combo` does

#![cfg(feature = "engine")]

use core::num::NonZeroU8;
use math::{
    AbilityId, AbilityName, ChampionId, ItemId, L_MSTR,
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
