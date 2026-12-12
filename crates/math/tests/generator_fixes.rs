//! Generated damages fixed by the audit of the champion generators against the
//! wiki: mixed damages that each part takes against its own resistance, and
//! on-hit passives that apply on every attack

#![cfg(feature = "engine")]

use core::num::NonZeroU8;
use math::{
    AbilityId, AbilityName, ChampionId, L_MSTR, calculator::calculator_with_combo, model::*,
};

fn input(champion_id: ChampionId) -> InputGame<'static> {
    let enemies = Box::leak(Box::new([InputMinData {
        champion_id: ChampionId::Garen,
        level: NonZeroU8::new(18).unwrap(),
        ..Default::default()
    }]));

    InputGame {
        active_player: InputActivePlayer {
            data: InputMinData {
                champion_id,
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
        enemy_players: enemies,
        ..Default::default()
    }
}

/// The damage of `id` against the enemy, and the steps of `combo`
fn damages(champion_id: ChampionId, id: AbilityId, combo: &[ComboStep]) -> (i32, Vec<i32>) {
    let output = calculator_with_combo(input(champion_id), combo).unwrap();
    let row = output.damages.row(L_MSTR);
    let index = champion_id.index_of_ability(id).unwrap();
    let steps = output
        .damages
        .combo(L_MSTR)
        .map_or(Vec::new(), |row| row.steps.to_vec());

    (row.abilities[index], steps)
}

#[test]
fn syndra_w_total_is_its_magic_and_true_parts() {
    use AbilityName::{Max, Min, Void};
    let total = damages(ChampionId::Syndra, AbilityId::W(Max), &[]).0;
    let magic = damages(ChampionId::Syndra, AbilityId::W(Min), &[]).0;
    let bonus = damages(ChampionId::Syndra, AbilityId::W(Void), &[]).0;

    assert!(bonus > 0);
    assert!(
        (total - (magic + bonus)).abs() <= 1,
        "{total} != {magic} + {bonus}"
    );
}

#[test]
fn on_hit_passives_apply_on_every_attack() {
    use AbilityName::Void;
    for (champion_id, passive) in [
        (ChampionId::Gwen, AbilityId::P(Void)),
        (ChampionId::Locke, AbilityId::P(Void)),
        (ChampionId::Warwick, AbilityId::P(Void)),
        (ChampionId::Varus, AbilityId::W(Void)),
        (ChampionId::Yunara, AbilityId::Q(Void)),
        (ChampionId::Kassadin, AbilityId::W(AbilityName::_1)),
    ] {
        let (proc, _) = damages(champion_id, passive, &[]);
        let output = calculator_with_combo(input(champion_id), &[ComboStep::Attack]).unwrap();
        let basic = output.damages.row(L_MSTR).attacks.basic_attack;
        let (_, steps) = damages(champion_id, passive, &[ComboStep::Attack]);

        assert!(proc > 0, "{champion_id:?}");
        assert!((steps[0] - (basic + proc)).abs() <= 2, "{champion_id:?}");
    }
}
