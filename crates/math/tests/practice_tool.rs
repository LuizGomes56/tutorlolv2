//! Practice tool lists a Target Dummy among the players, with error maps in
//! place of its items, runes, scores and summoner spells

use math::{ChampionId, realtime::realtime, riot::RiotRealtime};

const FIXTURE: &[u8] = include_bytes!("fixtures/practice_tool.json");

#[test]
fn target_dummy_deserializes_with_empty_items_and_scores() {
    let input: RiotRealtime = serde_json::from_slice(FIXTURE).unwrap();
    let dummy = input.all_players.last().unwrap();

    assert!(!dummy.is_champion());
    assert!(dummy.items.is_empty());
    assert_eq!(dummy.scores, Default::default());
}

#[test]
fn target_dummy_is_not_an_enemy() {
    let input: RiotRealtime = serde_json::from_slice(FIXTURE).unwrap();
    let out = realtime(&input).unwrap();

    assert_eq!(out.enemies.len(), 4);
    assert!(out.enemies.iter().all(|enemy| !enemy.riot_id.is_empty()));
    assert_eq!(out.scoreboard.len(), 8);
    assert_eq!(out.current_player.champion_id, ChampionId::Neeko);
}
