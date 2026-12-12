//! Practice tool lists a Target Dummy among the players, with error maps in
//! place of its items, runes, scores and summoner spells

use math::{ChampionId, realtime::realtime, riot::RiotRealtime};

/// Read at runtime: the fixture is missing, so the tests are ignored until it's
/// restored at `tests/fixtures/practice_tool.json`
fn fixture() -> Vec<u8> {
    std::fs::read(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/tests/fixtures/practice_tool.json"
    ))
    .expect("tests/fixtures/practice_tool.json")
}

#[test]
#[ignore = "tests/fixtures/practice_tool.json is missing"]
fn target_dummy_deserializes_with_empty_items_and_scores() {
    let bytes = fixture();
    let input: RiotRealtime = serde_json::from_slice(&bytes).unwrap();
    let dummy = input.all_players.last().unwrap();

    assert!(!dummy.is_champion());
    assert!(dummy.items.is_empty());
    assert_eq!(dummy.scores, Default::default());
}

#[test]
#[ignore = "tests/fixtures/practice_tool.json is missing"]
fn target_dummy_is_not_an_enemy() {
    let bytes = fixture();
    let input: RiotRealtime = serde_json::from_slice(&bytes).unwrap();
    let out = realtime(&input).unwrap();

    assert_eq!(out.enemies.len(), 4);
    assert!(out.enemies.iter().all(|enemy| !enemy.riot_id.is_empty()));
    assert_eq!(out.scoreboard.len(), 8);
    assert_eq!(out.current_player.champion_id, ChampionId::Neeko);
}
