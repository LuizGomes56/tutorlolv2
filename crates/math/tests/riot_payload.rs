//! The Riot types read the whole response of the game client
use math::riot::RiotRealtime;
use std::path::Path;

const PRACTICE_TOOL: &str = include_str!("fixtures/riot/practice_tool.json");
const ARAM_MAYHEM: &str = include_str!("fixtures/riot/aram_mayhem.json");

fn parse(json: &str) -> RiotRealtime<'_> {
    serde_json::from_str(json).unwrap()
}

#[test]
fn practice_tool_reads_every_field() {
    let game = parse(PRACTICE_TOOL);
    let active = &game.active_player;

    assert_eq!(game.game_data.game_mode, "PRACTICETOOL");
    assert_eq!(game.game_data.map_name, "Map11");
    assert_eq!(game.game_data.map_terrain, "Default");
    assert_eq!(active.champion_stats.resource_type, "MANA");
    assert!(active.champion_stats.attack_range > 0.0);
    assert!(!active.abilities.passive.id.is_empty());
    assert!(!active.abilities.q.display_name.is_empty());
    assert!(active.full_runes.keystone.is_some());
    assert_eq!(
        active.full_runes.stat_runes.as_ref().map(|s| s.len()),
        Some(3)
    );

    let player = &game.all_players[0];
    assert!(
        !player
            .summoner_spells
            .summoner_spell_one
            .raw_display_name
            .is_empty()
    );
    assert!(!player.skin_name.is_empty() || player.skin_id == 0);
    assert!(player.runes.is_some());
}

#[test]
fn aram_mayhem_has_no_runes() {
    let game = parse(ARAM_MAYHEM);

    assert_eq!(game.game_data.game_mode, "KIWI");
    assert_eq!(game.active_player.full_runes, Default::default());
    assert!(game.all_players.iter().all(|p| p.runes.is_none()));
    assert!(game.all_players.iter().any(|p| !p.items.is_empty()));

    let item = game
        .all_players
        .iter()
        .flat_map(|p| &p.items)
        .next()
        .unwrap();
    assert!(item.item_id > 0 && !item.raw_display_name.is_empty());
}

/// A patch that removes a field the engine doesn't need still parses
#[test]
fn missing_fields_default() {
    let mut value: serde_json::Value = serde_json::from_str(PRACTICE_TOOL).unwrap();
    let stats = value["activePlayer"]["championStats"]
        .as_object_mut()
        .unwrap();
    stats.remove("tenacity");
    stats.remove("resourceType");
    value["allPlayers"][0]
        .as_object_mut()
        .unwrap()
        .remove("summonerSpells");
    value["gameData"]
        .as_object_mut()
        .unwrap()
        .remove("mapTerrain");

    let json = serde_json::to_string(&value).unwrap();
    let game = parse(&json);

    assert_eq!(game.active_player.champion_stats.tenacity, 0.0);
    assert_eq!(game.active_player.champion_stats.resource_type, "");
    assert_eq!(game.game_data.map_terrain, "");
}

/// A patch that adds a field parses as before
#[test]
fn unknown_fields_are_ignored() {
    let mut value: serde_json::Value = serde_json::from_str(PRACTICE_TOOL).unwrap();
    value["activePlayer"]["championStats"]["newStat"] = 1.into();
    value["allPlayers"][0]["newField"] = "x".into();

    let json = serde_json::to_string(&value).unwrap();
    assert_eq!(parse(&json), parse(PRACTICE_TOOL));
}

#[cfg(feature = "bincode")]
#[test]
fn bincode_round_trip() {
    let game = parse(PRACTICE_TOOL);
    let bytes = bincode::encode_to_vec(&game, types::BINCODE_CONFIG).unwrap();
    let (decoded, _): (RiotRealtime, _) =
        bincode::borrow_decode_from_slice(&bytes, types::BINCODE_CONFIG).unwrap();

    assert_eq!(decoded, game);
}

/// Every response saved in `captures/`, when that folder exists. It is not
/// in the repository because it holds real players' names
#[test]
fn every_capture_parses() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../captures");
    let mut stack = vec![root];
    let mut parsed = 0;

    while let Some(dir) = stack.pop() {
        let Ok(entries) = std::fs::read_dir(&dir) else {
            continue;
        };

        for path in entries.map(|entry| entry.unwrap().path()) {
            if path.is_dir() {
                stack.push(path);
                continue;
            }

            let Ok(json) = std::fs::read_to_string(&path) else {
                continue;
            };
            let Ok(value) = serde_json::from_str::<serde_json::Value>(&json) else {
                continue;
            };

            // Spectators get an error in place of the active player
            if value["activePlayer"]["error"].is_string() || !value["allPlayers"].is_array() {
                continue;
            }

            if let Err(error) = serde_json::from_str::<RiotRealtime>(&json) {
                panic!("{}: {error}", path.display());
            }

            parsed += 1;
        }
    }

    eprintln!("parsed {parsed} captures");
}
