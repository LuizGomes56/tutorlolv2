//! The Riot types read the whole response of the game client
use math::{
    model::{DragonSoul, Dragons, Team, TeamDragons},
    riot::*,
};
use std::path::Path;

const PRACTICE_TOOL: &str = include_str!("fixtures/riot/practice_tool.json");
const ARAM_MAYHEM: &str = include_str!("fixtures/riot/aram_mayhem.json");
const EVENTS: &str = include_str!("fixtures/riot/events.json");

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

fn event(json: &str) -> RealtimeEvent<'_> {
    serde_json::from_str(json).unwrap()
}

#[test]
fn events_have_their_fields() {
    let events: RiotRealtimeEvents = serde_json::from_str(EVENTS).unwrap();
    let events = &events.events;

    assert_eq!(events[0].kind, RiotEventKind::GameStart);
    assert!(
        events
            .iter()
            .all(|e| !matches!(e.kind, RiotEventKind::Other { .. }))
    );
    assert!(events.iter().any(|e| matches!(
        &e.kind,
        RiotEventKind::ChampionKill { killer_name, victim_name, .. }
            if killer_name.starts_with("Player") && victim_name.starts_with("Player")
    )));
    assert!(events.iter().any(|e| matches!(
        e.kind,
        RiotEventKind::Multikill {
            kill_streak: 2..,
            ..
        }
    )));
    assert!(events.iter().any(|e| matches!(
        e.kind,
        RiotEventKind::GameEnd {
            result: "Win" | "Lose"
        }
    )));
}

#[test]
fn dragon_kill_reads_stolen() {
    let dragon = event(
        r#"{"EventID": 9, "EventName": "DragonKill", "EventTime": 600.5, "DragonType": "Fire",
            "Stolen": "True", "KillerName": "Player1#TAG", "Assisters": ["Player2#TAG"]}"#,
    );

    assert_eq!(dragon.event_id, 9);
    assert_eq!(dragon.event_time, 600.5);
    assert_eq!(
        dragon.kind,
        RiotEventKind::DragonKill {
            dragon_type: "Fire",
            kill: RiotMonsterKill::new("Player1#TAG", Box::new(["Player2#TAG"]), true),
        }
    );
}

#[test]
fn unknown_events_keep_their_name() {
    let unknown = event(r#"{"EventID": 3, "EventName": "AtakhanKill", "EventTime": 1.0, "X": 1}"#);

    assert_eq!(
        unknown.kind,
        RiotEventKind::Other {
            event_name: "AtakhanKill"
        }
    );
}

/// Serializing gives back Riot's shape
#[test]
fn events_round_trip_as_json() {
    let events: RiotRealtimeEvents = serde_json::from_str(EVENTS).unwrap();
    let json = serde_json::to_string(&events).unwrap();
    let again: RiotRealtimeEvents = serde_json::from_str(&json).unwrap();

    assert_eq!(again, events);

    let dragon = r#"{"EventID":9,"EventName":"DragonKill","EventTime":600.5,"Assisters":[],"DragonType":"Earth","KillerName":"A","Stolen":"False"}"#;
    assert_eq!(serde_json::to_string(&event(dragon)).unwrap(), dragon);
}

/// Events name players without the tag of their Riot ID
#[test]
fn dragons_count_for_the_killer_team() {
    let mut game = parse(PRACTICE_TOOL);
    let killer = game.all_players[0].riot_id_game_name;
    let team = game.all_players[0].team.parse().unwrap();
    let kill = |dragon_type| {
        let kill = RiotMonsterKill::new(killer, Box::new([]), false);
        RealtimeEvent::new(0, 0.0, RiotEventKind::DragonKill { dragon_type, kill })
    };
    game.events.events = Box::new([kill("Earth"), kill("Fire"), kill("Water")]);

    let dragons = math::realtime::get_dragons(&game.events.events, &game.all_players, team);

    assert_eq!(dragons.ally.earth, 1);
    assert_eq!(dragons.ally.fire, 1);
}

#[test]
fn enemy_dragons_count_for_the_enemy_team() {
    let mut game = parse(PRACTICE_TOOL);
    let team = game.all_players[0].team.parse().unwrap();
    let kill = RiotMonsterKill::new(game.all_players[1].riot_id_game_name, Box::new([]), false);
    let dragon_type = "Earth";
    let kind = RiotEventKind::DragonKill { dragon_type, kill };
    game.events.events = Box::new([RealtimeEvent::new(0, 0.0, kind)]);

    let dragons = math::realtime::get_dragons(&game.events.events, &game.all_players, team);

    assert_eq!(dragons.enemy.earth, 1);
    assert_eq!(dragons.ally.earth, 0);
}

#[test]
fn players_are_named_with_or_without_their_tag() {
    let game = parse(PRACTICE_TOOL);
    let player = &game.all_players[0];

    assert!(player.is_named("Player1"));
    assert!(player.is_named("Player1#TAG"));
    assert!(!player.is_named("Player"));
    assert!(!player.is_named("Player2"));
    // Minions and turrets kill too, and entities without a Riot ID have an empty one
    assert!(!RiotAllPlayers::default().is_named(""));
}

/// Riot's names of the dragons, from a capture of a game with one of each
#[test]
fn every_dragon_counts_for_the_team_that_killed_it() {
    let kill = |dragon_type: &str, killer: &str| {
        format!(
            r#"{{"EventID":1,"EventName":"DragonKill","EventTime":1.0,"DragonType":"{dragon_type}","Stolen":"False","KillerName":"{killer}","Assisters":[]}}"#
        )
    };
    let types = [
        "Air", "Chemtech", "Earth", "Elder", "Fire", "Hextech", "Water",
    ];
    // One of each for the allies, and two for the enemies
    let events = types
        .iter()
        .flat_map(|name| [kill(name, "ally"), kill(name, "enemy"), kill(name, "enemy")])
        .collect::<Vec<_>>()
        .join(",");
    let events = format!("[{events}]");
    let events = serde_json::from_str::<Vec<RealtimeEvent<'_>>>(&events).unwrap();
    let level = core::num::NonZeroU8::MIN;
    let players = [
        RiotAllPlayers::new("Garen", "ally#1", "ORDER", level),
        RiotAllPlayers::new("Garen", "enemy#1", "CHAOS", level),
    ];
    let dragons = math::realtime::get_dragons(&events, &players, Team::Blue);

    assert_eq!(
        dragons,
        Dragons {
            ally: TeamDragons {
                air: 1,
                chemtech: 1,
                earth: 1,
                elder: 1,
                fire: 1,
                hextech: 1,
                water: 1,
                // The fourth elemental one
                soul: Some(DragonSoul::Fire),
            },
            enemy: TeamDragons {
                air: 2,
                chemtech: 2,
                earth: 2,
                elder: 2,
                fire: 2,
                hextech: 2,
                water: 2,
                soul: Some(DragonSoul::Chemtech),
            },
            aspect: None,
        }
    );
}

/// An input only names the dragons that a team has
#[test]
fn missing_dragons_are_none() {
    let dragons = serde_json::from_str::<Dragons>(r#"{"ally":{"fire":2}}"#).unwrap();

    assert_eq!(
        dragons,
        Dragons {
            ally: TeamDragons {
                fire: 2,
                ..TeamDragons::default()
            },
            ..Dragons::default()
        }
    );
}

/// The client reports them in `0..1`, as critical strike chance
#[test]
fn healing_stats_are_converted_to_percent() {
    let mut stats = RiotChampionStats::default();
    stats.life_steal = 0.35;
    stats.omnivamp = 0.1;
    stats.heal_shield_power = 0.06;

    let stats = stats.base100();

    for (actual, expected) in [
        (stats.life_steal, 35.0),
        (stats.omnivamp, 10.0),
        (stats.heal_shield_power, 6.0),
    ] {
        assert!((actual - expected).abs() < 1e-3, "{actual} != {expected}");
    }
}
