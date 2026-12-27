//! The builders give the same input and results as the structs written whole

#![cfg(feature = "engine")]

use core::num::NonZeroU8;
use math::{ChampionId, ItemId, RuneId, calculator::calculator, model::*};

fn level(level: u8) -> NonZeroU8 {
    NonZeroU8::new(level).unwrap()
}

#[test]
fn builder_matches_the_struct() {
    let built = OwnedInputGame::new(ChampionId::Lux, level(18))
        .with_items([ItemId::NashorsTooth])
        .with_runes([RuneId::Electrocute])
        .with_abilities(AbilityLevels::new(5, 5, 5, 3))
        .with_enemy(OwnedInputMinData::new(ChampionId::Garen, level(16)))
        .with_enemy(
            OwnedInputMinData::new(ChampionId::Ahri, level(17)).with_items([ItemId::Thornmail]),
        )
        .with_combo([ComboStep::Attack])
        .with_monsters(true);

    let whole = OwnedInputGame {
        active_player: OwnedInputActivePlayer {
            runes: Box::new([RuneId::Electrocute]),
            abilities: AbilityLevels {
                q: 5,
                w: 5,
                e: 5,
                r: 3,
            },
            data: OwnedInputMinData {
                champion_id: ChampionId::Lux,
                level: level(18),
                items: Box::new([ItemId::NashorsTooth]),
                ..Default::default()
            },
            ..Default::default()
        },
        enemy_players: Box::new([
            OwnedInputMinData {
                champion_id: ChampionId::Garen,
                level: level(16),
                ..Default::default()
            },
            OwnedInputMinData {
                champion_id: ChampionId::Ahri,
                level: level(17),
                items: Box::new([ItemId::Thornmail]),
                ..Default::default()
            },
        ]),
        combo: Box::new([ComboStep::Attack]),
        monsters: true,
        ..Default::default()
    };

    assert_eq!(built, whole);
    assert_eq!(built.calculate(), calculator(whole.prepare().as_input()));
    assert_eq!(built.calculate_with_combo().unwrap(), built.calculate());
}
