//! Simulated purchases are the items each champion commonly builds, see
//! `ChampionId::siml_items`

#![cfg(feature = "engine")]

use core::num::NonZeroU8;
use math::{ChampionId, ItemId, realtime::realtime, riot::*};
use strum::VariantArray;
use types::Position;

fn game(position: &'static str, map_number: u8) -> RiotRealtime<'static> {
    let player = |name, id, team| RiotAllPlayers {
        champion_name: name,
        raw_champion_name: "",
        raw_skin_name: "",
        riot_id: id,
        team,
        position,
        level: NonZeroU8::new(18).unwrap(),
        items: Box::new([]),
        scores: RiotScoreboard::default(),
        ..Default::default()
    };

    RiotRealtime {
        active_player: RiotActivePlayer {
            abilities: RiotAbilities {
                passive: Default::default(),
                q: RiotAbility {
                    ability_level: 5,
                    ..Default::default()
                },
                w: RiotAbility {
                    ability_level: 5,
                    ..Default::default()
                },
                e: RiotAbility {
                    ability_level: 5,
                    ..Default::default()
                },
                r: RiotAbility {
                    ability_level: 3,
                    ..Default::default()
                },
            },
            champion_stats: RiotChampionStats::default(),
            full_runes: RiotFullRunes {
                general_runes: None,
                ..Default::default()
            },
            level: NonZeroU8::new(18).unwrap(),
            riot_id: "self",
            ..Default::default()
        },
        all_players: vec![
            player("Ahri", "self", "ORDER"),
            player("Garen", "enemy", "CHAOS"),
        ]
        .into_boxed_slice(),
        events: RiotRealtimeEvents {
            events: Box::new([]),
        },
        game_data: RiotRealtimeGameData {
            game_time: 1800.0,
            map_number,
            ..Default::default()
        },
    }
}

#[test]
fn simulated_items_are_damaging_recommendations() {
    for &champion_id in ChampionId::VARIANTS {
        for &position in champion_id.positions() {
            let items = champion_id.siml_items(position);
            let recommended = champion_id.recommended_items(position);

            assert!(items.iter().all(|item| item.is_siml()));
            assert!(items.iter().all(|item| recommended.contains(item)));
        }
    }
}

#[test]
fn the_player_position_picks_the_candidates() {
    let input = game("BOTTOM", 11);
    let out = realtime(&input).unwrap();

    assert_eq!(
        out.siml_items,
        ChampionId::Ahri.siml_items(Position::Bottom)
    );
    assert_eq!(out.rows_per_enemy(), 1 + out.siml_items.len());
    assert_eq!(out.damages.rows(), out.rows_per_enemy());
}

#[test]
fn aram_uses_the_main_position() {
    for map_number in [12, 14] {
        let input = game("", map_number);
        let main = ChampionId::Ahri.main_position();

        assert_eq!(
            realtime(&input).unwrap().siml_items,
            ChampionId::Ahri.siml_items(main)
        );
    }
}

#[test]
fn gold_efficiency_values_stats_against_the_price() {
    // The wiki prices each stat by a basic item, which is then worth its price
    for item in [
        ItemId::LongSword,
        ItemId::AmplifyingTome,
        ItemId::RubyCrystal,
    ] {
        let efficiency = item.gold_efficiency();
        assert!(
            (0.99..=1.01).contains(&efficiency),
            "{item:?}: {efficiency}"
        );
    }

    // Some items' stats are worth more than their price
    assert!(ItemId::NeedlesslyLargeRod.gold_efficiency() > 1.0);

    for &item in ItemId::VARIANTS {
        let efficiency = item.gold_efficiency();
        assert!(efficiency.is_finite() && efficiency >= 0.0, "{item:?}");
    }
}

#[test]
fn the_item_ranking_is_sorted_by_score() {
    let input = game("MIDDLE", 11);
    let out = realtime(&input).unwrap();
    let ranking = out.item_ranking(0);

    assert_eq!(ranking.len(), out.siml_items.len());
    assert!(
        ranking
            .windows(2)
            .all(|pair| pair[0].damage >= pair[1].damage)
    );
    assert!(ranking.iter().all(|rank| rank.score == 0));
}

#[test]
fn adaptive_force_is_priced_between_ability_power_and_attack_damage() {
    use types::StatName;

    let expected = (math::stat_gold_value(StatName::AbilityPower)
        + 0.6 * math::stat_gold_value(StatName::AttackDamage))
        / 2.0;

    assert!((math::stat_gold_value(StatName::AdaptiveForce) - expected).abs() < 1e-4);
    assert!(expected > 0.0);
}
