//! The monster rows of the calculator and the simulated purchases of realtime
//! are only evaluated when asked for, and asking for them changes no other row

#![cfg(feature = "engine")]

use core::num::NonZeroU8;
use math::{
    ChampionId, ItemId, L_MSTR, Monster,
    calculator::calculator,
    model::*,
    realtime::{RealtimeBuilder, realtime},
    riot::*,
};
use strum::VariantArray;

fn level() -> NonZeroU8 {
    NonZeroU8::new(18).unwrap()
}

fn game() -> OwnedInputGame {
    OwnedInputGame::new(ChampionId::Lux, level())
        .with_abilities(AbilityLevels::new(5, 5, 5, 3))
        .with_items([ItemId::LudensEcho])
        .with_enemy(OwnedInputMinData::new(ChampionId::Garen, level()))
        .with_enemy(OwnedInputMinData::new(ChampionId::Ahri, level()))
        .with_combo([ComboStep::Attack])
}

fn frame() -> RiotRealtime<'static> {
    let player = |name, id, team| RiotAllPlayers::new(name, id, team, level());
    let mut me = player("Lux", "self", "ORDER");
    me.items = Box::new([RiotItems::new(ItemId::LudensEcho.riot_id())]);

    RiotRealtime::new(
        RiotActivePlayer::new(
            "self",
            level(),
            RiotAbilities::from_levels(AbilityLevels::new(5, 5, 5, 3)),
            RiotChampionStats::default(),
        ),
        Box::new([
            me,
            player("Garen", "garen#TAG", "CHAOS"),
            player("Ahri", "ahri#TAG", "CHAOS"),
        ]),
        RiotRealtimeGameData::new(1800.0, 11),
    )
}

#[test]
fn the_calculator_has_only_the_enemies_by_default() {
    let game = game();
    let output = calculator(game.prepare().as_input());

    assert_eq!(output.damages.rows(), 2);
    assert_eq!(output.monster_rows().count(), 0);
    assert!(output.monster_groups().is_empty());

    for (m, &monster) in Monster::VARIANTS.iter().enumerate() {
        assert!(output.monster_damages(m).is_none());
        assert!(output.monster_view(monster).is_none());
        assert!(output.monster_combo(monster).is_none());
    }
}

#[test]
fn monsters_come_after_the_enemies_and_change_none_of_their_rows() {
    let plain = game().calculate();
    let output = game().with_monsters(true).calculate();

    assert_eq!(output.damages.rows(), 2 + L_MSTR);
    assert_eq!(output.monster_rows().count(), L_MSTR);

    for e in 0..2 {
        assert_eq!(output.enemy_damages(e), plain.enemy_damages(e));
        assert_eq!(output.damages.row(e), output.enemy_damages(e));
        assert_eq!(
            output.enemy_combo(e).unwrap().total(),
            plain.enemy_combo(e).unwrap().total()
        );
    }

    for (m, &monster) in Monster::VARIANTS.iter().enumerate() {
        let damages = output.monster_damages(m).unwrap();

        assert_eq!(damages, output.damages.row(2 + m));
        assert_eq!(output.monster_view(monster).unwrap().damages, damages);
        assert!(output.monster_combo(monster).is_some());
    }

    assert!(output.monster_damages(L_MSTR).is_none());
}

#[test]
fn a_calculator_without_targets_has_no_rows() {
    let output = OwnedInputGame::new(ChampionId::Lux, level()).calculate();

    assert_eq!(output.damages.rows(), 0);
    assert!(output.current_player.current_stats.max_health > 0.0);
}

#[test]
fn realtime_has_one_row_per_enemy_by_default() {
    let input = frame();
    let output = realtime(&input).unwrap();

    assert!(output.siml_items.is_empty());
    assert_eq!(output.rows_per_enemy(), 1);
    assert_eq!(output.damages.rows(), 2);
    assert!(output.item_ranking(0).is_empty());
    // No pair is reserved for a purchase
    assert_eq!(
        output.enemy_damages(0).items.len(),
        2 * output.items_meta.len()
    );
}

#[test]
fn purchases_change_nothing_of_the_owned_rows() {
    let input = frame();
    let combo = [ComboStep::Attack];
    let builder = RealtimeBuilder::new(&input).with_combo(&combo);
    let plain = builder.eval().unwrap();
    let output = builder.with_purchases(true).eval().unwrap();

    assert!(!output.siml_items.is_empty());
    assert_eq!(output.damages.rows(), 2 * output.rows_per_enemy());

    for e in 0..2 {
        assert_eq!(
            output.enemy_damages(e).attacks,
            plain.enemy_damages(e).attacks
        );
        assert_eq!(
            output.enemy_damages(e).abilities,
            plain.enemy_damages(e).abilities
        );
        assert!(
            output
                .enemy_view(e)
                .unwrap()
                .items()
                .eq(plain.enemy_view(e).unwrap().items())
        );
        assert_eq!(
            output.enemy_combo(e).unwrap().total(),
            plain.enemy_combo(e).unwrap().total()
        );
        assert_eq!(output.combo_ranking(e).len(), output.siml_items.len());
        assert!(plain.combo_ranking(e).is_empty());
    }
}

#[test]
fn a_request_asks_for_its_purchases() {
    let request = |purchases| RealtimeRequest {
        frame: frame(),
        combo: Box::default(),
        consume_components: false,
        purchases,
        known: KnownGame::default(),
    };

    assert!(request(false).eval().unwrap().siml_items.is_empty());
    assert!(!request(true).eval().unwrap().siml_items.is_empty());
}
