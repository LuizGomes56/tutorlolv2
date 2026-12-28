//! Buffs of Baron Nashor and the Void Grubs, which only the calculator takes: the stats of
//! a live game already have the first, and turrets aren't in it
#![cfg(feature = "engine")]

use core::num::NonZeroU8;
use math::{ChampionId, ItemId, calculator::calculator, model::*};

fn game(champion_id: ChampionId) -> OwnedInputGame {
    OwnedInputGame::new(champion_id, NonZeroU8::new(18).unwrap())
}

fn close(actual: f32, expected: f32) {
    assert!((actual - expected).abs() < 1e-2, "{actual} != {expected}");
}

/// Attack damage and ability power that the buff adds to `game`
fn gains(game: OwnedInputGame, seconds: u16) -> [f32; 2] {
    let stats = |game: OwnedInputGame| {
        calculator(game.prepare().as_input())
            .current_player
            .current_stats
    };
    let (plain, buffed) = (stats(game.clone()), stats(game.with_hand_of_baron(seconds)));

    [
        buffed.attack_damage - plain.attack_damage,
        buffed.ability_power - plain.ability_power,
    ]
}

#[test]
fn the_hand_of_baron_gives_stats_by_the_minute_it_was_killed() {
    for (minutes, attack_damage, ability_power) in [
        (15, 12.0, 20.0),
        (20, 12.0, 20.0),
        // It grows between the minutes of the wiki, 20 and 22
        (21, 13.0, 21.5),
        (30, 26.0, 43.0),
        (40, 48.0, 80.0),
        (55, 48.0, 80.0),
    ] {
        let [ad, ap] = gains(game(ChampionId::Garen), minutes * 60);

        close(ad, attack_damage);
        close(ap, ability_power);
    }
}

#[test]
fn the_stats_of_baron_are_amplified_as_the_others() {
    let deathcap = game(ChampionId::Lux).with_items([ItemId::RabadonsDeathcap]);
    let [_, ap] = gains(deathcap, 40 * 60);

    close(ap, 80.0 * 1.3);

    let mut dragons = Dragons::default();
    dragons.ally.fire = 2;
    let [ad, ap] = gains(game(ChampionId::Garen).with_dragons(dragons), 40 * 60);

    close(ad, 48.0 * 1.06);
    close(ap, 80.0 * 1.06);
}

#[test]
fn supplied_stats_already_have_the_hand_of_baron() {
    let stats = PlayerStats {
        attack_damage: 200.0,
        ..PlayerStats::default()
    };

    assert_eq!(
        gains(game(ChampionId::Garen).with_stats(stats), 40 * 60),
        [0.0, 0.0]
    );
}

#[test]
fn void_grubs_burn_turrets() {
    for (champion_id, damages) in [
        (ChampionId::Garen, [0, 32, 96, 128, 128]),
        (ChampionId::Lux, [0, 16, 48, 64, 64]),
    ] {
        let plain = game(champion_id).calculate();

        for (void_grubs, tower_burn) in (0..).zip(damages) {
            let out = game(champion_id).with_void_grubs(void_grubs).calculate();

            assert_eq!(out.tower_burn, tower_burn, "{champion_id:?} {void_grubs}");
            assert_eq!(out.tower_damages, plain.tower_damages);
        }
    }
}
