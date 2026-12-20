use ::api::{Calculator, Realtime as RealtimeEndpoint};
use actix_web::{App, http::StatusCode, test};
use math::{ChampionId, model::*, riot::*};
use server::server::endpoint::EndpointExt;
use server::server::{codec::OCTET_STREAM, games::*};
use std::num::NonZeroU8;

fn request(combo: &[ComboStep]) -> RealtimeRequest<'static> {
    RealtimeRequest {
        frame: live_game(),
        combo: combo.into(),
        consume_components: false,
    }
}

fn live_game() -> RiotRealtime<'static> {
    let scores = RiotScoreboard {
        kills: 0,
        deaths: 0,
        assists: 0,
        creep_score: 0,
        ..Default::default()
    };

    let player = |champion_name, riot_id, team| RiotAllPlayers {
        champion_name,
        raw_champion_name: "",
        raw_skin_name: "",
        riot_id,
        team,
        position: "TOP",
        level: NonZeroU8::MIN,
        items: Box::new([]),
        scores,
        ..Default::default()
    };

    RiotRealtime {
        active_player: RiotActivePlayer {
            abilities: RiotAbilities {
                passive: Default::default(),
                q: RiotAbility {
                    ability_level: 1,
                    ..Default::default()
                },
                w: RiotAbility {
                    ability_level: 1,
                    ..Default::default()
                },
                e: RiotAbility {
                    ability_level: 1,
                    ..Default::default()
                },
                r: RiotAbility {
                    ability_level: 1,
                    ..Default::default()
                },
            },
            champion_stats: RiotChampionStats {
                max_health: 1000.0,
                current_health: 1000.0,
                attack_damage: 100.0,
                crit_damage: 200.0,
                attack_speed: 1.0,
                armor_penetration_percent: 1.0,
                magic_penetration_percent: 1.0,
                ..RiotChampionStats::default()
            },
            full_runes: RiotFullRunes {
                general_runes: None,
                ..Default::default()
            },
            level: NonZeroU8::MIN,
            riot_id: "self",
            ..Default::default()
        },
        all_players: vec![
            player("Gnar", "self", "ORDER"),
            player("Aatrox", "enemy", "CHAOS"),
        ]
        .into_boxed_slice(),
        events: RiotRealtimeEvents {
            events: Box::new([]),
        },
        game_data: RiotRealtimeGameData {
            game_time: 1800.0,
            map_number: 11,
            ..Default::default()
        },
    }
}

#[actix_web::test]
async fn calculator_accepts_bincode_borrowed_input_and_returns_decodable_output() {
    let app = test::init_service(App::new().service(
        Calculator::resource("/api/games").route(Calculator::route().to(calculator_handler)),
    ))
    .await;
    let enemies = [InputMinData {
        champion_id: ChampionId::Aatrox,
        ..Default::default()
    }];
    let input = InputGame {
        enemy_players: &enemies,
        ..Default::default()
    };
    let bytes = bincode::encode_to_vec(input, types::BINCODE_CONFIG).unwrap();
    let response = test::call_service(
        &app,
        test::TestRequest::post()
            .uri("/calculator")
            .set_payload(bytes)
            .to_request(),
    )
    .await;
    assert_eq!(response.status(), StatusCode::OK);
    assert_eq!(
        response.headers().get("content-type").unwrap(),
        OCTET_STREAM
    );
    let body = test::read_body(response).await;
    let output = protocol::ApiResponse::<OutputGame>::decode(&body, 200)
        .unwrap()
        .result
        .unwrap();
    assert_eq!(output.enemies.len(), 1);
    assert_eq!(output.enemies[0].champion_id, ChampionId::Aatrox);
}

#[actix_web::test]
async fn realtime_accepts_bincode_and_returns_borrowable_output() {
    let app = test::init_service(
        App::new().service(
            RealtimeEndpoint::resource("/api/games")
                .route(RealtimeEndpoint::route().to(realtime_handler)),
        ),
    )
    .await;
    let bytes = bincode::encode_to_vec(request(&[]), types::BINCODE_CONFIG).unwrap();
    let response = test::call_service(
        &app,
        test::TestRequest::post()
            .uri("/realtime")
            .set_payload(bytes)
            .to_request(),
    )
    .await;
    assert_eq!(response.status(), StatusCode::OK);
    let body = test::read_body(response).await;
    let output = protocol::ApiResponse::<Realtime<'_>>::borrow_decode(&body, 200)
        .unwrap()
        .result
        .unwrap();
    assert_eq!(output.enemies.len(), 1);
    assert_eq!(output.current_player.riot_id, "self");
    assert_eq!(output.damages.rows(), output.rows_per_enemy());
    if !output.siml_items.is_empty() {
        assert_eq!(output.siml_damages(0, 0).items.len(), 2);
    }
}

#[actix_web::test]
async fn realtime_evaluates_the_requested_combo() {
    let app = test::init_service(
        App::new().service(
            RealtimeEndpoint::resource("/api/games")
                .route(RealtimeEndpoint::route().to(realtime_handler)),
        ),
    )
    .await;
    let combo = [ComboStep::Attack, ComboStep::Attack];
    let bytes = bincode::encode_to_vec(request(&combo), types::BINCODE_CONFIG).unwrap();
    let response = test::call_service(
        &app,
        test::TestRequest::post()
            .uri("/realtime")
            .set_payload(bytes)
            .to_request(),
    )
    .await;
    assert_eq!(response.status(), StatusCode::OK);
    let body = test::read_body(response).await;
    let output = protocol::ApiResponse::<Realtime<'_>>::borrow_decode(&body, 200)
        .unwrap()
        .result
        .unwrap();
    assert_eq!(&*output.combo, &combo);
    let row = output
        .damages
        .combo(0)
        .expect("the enemy row has combo columns");
    assert_eq!(row.steps.len(), combo.len());
    assert!(row.total > 0);
}

#[actix_web::test]
async fn malformed_and_trailing_bytes_return_bad_request_for_both_endpoints() {
    let app = test::init_service(
        App::new()
            .service(
                Calculator::resource("/api/games")
                    .route(Calculator::route().to(calculator_handler)),
            )
            .service(
                RealtimeEndpoint::resource("/api/games")
                    .route(RealtimeEndpoint::route().to(realtime_handler)),
            ),
    )
    .await;
    let mut calc = bincode::encode_to_vec(InputGame::default(), types::BINCODE_CONFIG).unwrap();
    calc.push(0);
    let mut live = bincode::encode_to_vec(request(&[]), types::BINCODE_CONFIG).unwrap();
    live.push(0);
    for (path, bytes) in [
        ("/calculator", vec![255]),
        ("/calculator", calc),
        ("/realtime", vec![255]),
        ("/realtime", live),
    ] {
        let response = test::call_service(
            &app,
            test::TestRequest::post()
                .uri(path)
                .set_payload(bytes)
                .to_request(),
        )
        .await;
        assert_eq!(response.status(), StatusCode::BAD_REQUEST);
    }
}
