//! What the user knows about a live game that Riot never sends, see [`KnownGame`]. What
//! isn't given stays as `realtime` estimates it

#![cfg(feature = "engine")]

use core::num::NonZeroU8;
use math::{
    AdaptiveType, ChampionId, ItemId, RuneId,
    model::*,
    realtime::{RealtimeBuilder, realtime},
    riot::*,
};

const LEVEL: NonZeroU8 = NonZeroU8::new(18).unwrap();
const GAME_TIME: f32 = 1800.0;

#[track_caller]
fn close(actual: f32, expected: f32) {
    assert!((actual - expected).abs() < 0.02, "{actual} != {expected}");
}

/// `champion` with `items` and `rune`, against each of `enemies`, whose Riot IDs are
/// their champions
fn game(
    champion: &'static str,
    items: &[ItemId],
    rune: Option<RuneId>,
    enemies: &[&'static str],
) -> RiotRealtime<'static> {
    let mut stats = RiotChampionStats::default();
    stats.max_health = 3000.0;
    stats.current_health = 3000.0;
    stats.attack_damage = 200.0;
    stats.ability_power = 100.0;
    stats.attack_speed = 1.0;
    stats.crit_damage = 200.0;
    stats.armor_penetration_percent = 1.0;
    stats.magic_penetration_percent = 1.0;

    let abilities = RiotAbilities::from_levels(AbilityLevels {
        q: 5,
        w: 5,
        e: 5,
        r: 3,
    });
    let mut active = RiotActivePlayer::new("self", LEVEL, abilities, stats);

    active.full_runes.general_runes = rune.map(|rune| Box::from([RiotRune::new(rune.riot_id())]));

    let mut player = RiotAllPlayers::new(champion, "self", "ORDER", LEVEL);
    player.items = items
        .iter()
        .map(|item| RiotItems::new(item.riot_id()))
        .collect();

    let players = core::iter::once(player)
        .chain(
            enemies
                .iter()
                .map(|&name| RiotAllPlayers::new(name, name, "CHAOS", LEVEL)),
        )
        .collect();

    RiotRealtime::new(active, players, RiotRealtimeGameData::new(GAME_TIME, 11))
}

fn enemy(known: KnownEnemy) -> KnownGame {
    KnownGame::default().with_enemy(known)
}

#[test]
fn nothing_known_is_realtime() {
    let input = game("Nasus", &[ItemId::Riftmaker], None, &["Sion", "Thresh"]);
    let known = KnownGame::default();

    assert_eq!(input.builder().with_known(&known).eval(), realtime(&input));
}

#[test]
fn known_stacks_of_enemies_replace_the_estimate() {
    let input = game("Garen", &[], None, &["Sion", "Thresh"]);
    let estimated = realtime(&input).unwrap();
    let stats = |known: &KnownGame, e: usize| {
        let output = input.builder().with_known(known).eval().unwrap();
        output.enemies[e].current_stats
    };

    let sion = |stacks| stats(&enemy(KnownEnemy::new("Sion").with_stacks(stacks)), 0).max_health;
    let thresh = |stacks| stats(&enemy(KnownEnemy::new("Thresh").with_stacks(stacks)), 1).armor;

    close(sion(700) - sion(0), 700.0);
    close(thresh(40) - thresh(0), 40.0);
    // Zero is known too, unlike nothing
    close(estimated.enemies[1].current_stats.armor - thresh(0), 150.0);

    // The others keep their estimates
    let known = enemy(KnownEnemy::new("Sion").with_stacks(700));
    assert_eq!(stats(&known, 1), estimated.enemies[1].current_stats);

    // So does everyone if nobody has the Riot ID
    let known = enemy(KnownEnemy::new("Someone else").with_stacks(700));
    assert_eq!(
        input.builder().with_known(&known).eval().unwrap(),
        estimated
    );
}

#[test]
fn known_health_of_enemies_is_a_share_of_their_maximum() {
    let input = game("Garen", &[], Some(RuneId::CoupDeGrace), &["Sion"]);
    let output = |ratio| {
        let known = enemy(KnownEnemy::new("Sion").with_health_ratio(ratio));
        input
            .builder()
            .with_combo(&[ComboStep::Attack])
            .with_known(&known)
            .eval()
            .unwrap()
    };

    for (ratio, share) in [
        (0.25, 0.25),
        (1.0, 1.0),
        (7.0, 1.0),
        (-1.0, 0.0),
        (f32::NAN, 1.0),
    ] {
        let output = output(ratio);
        let stats = output.enemies[0].current_stats;

        close(stats.current_health, share * stats.max_health);
        close(
            output.damages.ctx(0).enemy_current_health,
            stats.current_health,
        );
    }

    // What depends on the health of the target sees it, and so do combos
    let global_mod = |ratio| output(ratio).damages.modifiers(0).damages.global_mod;
    assert!(global_mod(0.25) > global_mod(1.0));

    let left = |ratio| output(ratio).damages.combo(0).unwrap().final_health;
    assert!(left(0.25) < left(1.0));
}

#[test]
fn known_items_of_enemies_raise_their_stats() {
    let input = game("Garen", &[], None, &["Sion"]);
    let crown = [ValueException::pack_item_id(ItemId::DemonKingsCrown, 25)];
    let known = enemy(KnownEnemy::new("Sion").with_item_exceptions(crown));
    let output = input.builder().with_known(&known).eval().unwrap();

    close(
        output.enemies[0].current_stats.armor,
        1.25 * realtime(&input).unwrap().enemies[0].current_stats.armor,
    );
}

#[test]
fn known_stacks_of_the_player_replace_the_estimate() {
    let input = game("Nasus", &[], None, &["Garen"]);
    let stacks = |known: &KnownGame| {
        let output = input.builder().with_known(known).eval().unwrap();
        output.damages.ctx(0).stacks
    };

    close(stacks(&KnownGame::default().with_stacks(321)), 321.0);
    close(stacks(&KnownGame::default().with_stacks(0)), 0.0);
    close(
        stacks(&KnownGame::default()),
        ChampionId::Nasus.avg_stacks(GAME_TIME),
    );
}

/// An exception counts on the rows that have its item: the frames of a game change its
/// items, while what the user knows stays
#[test]
fn known_items_count_while_the_player_has_them() {
    const RIFTMAKER: ItemId = ItemId::Riftmaker;

    let known = KnownGame::default().with_item_exceptions([
        ValueException::pack_item_id(RIFTMAKER, 4),
        ValueException::pack_item_id(ItemId::HorizonFocus, 1),
    ]);
    let global_mods = |items: &[ItemId]| {
        let input = game("Garen", items, None, &["Garen"]);
        let output = RealtimeBuilder::new(&input)
            .with_known(&known)
            .with_candidates(&[RIFTMAKER, ItemId::LongSword])
            .eval()
            .unwrap();

        [0, 1, 2].map(|r| output.damages.modifiers(r).damages.global_mod)
    };

    for (items, expected) in [
        (&[][..], [1.0, 1.08, 1.0]),
        (&[RIFTMAKER], [1.08; 3]),
        (&[ItemId::HorizonFocus], [1.1, 1.1 * 1.08, 1.1]),
    ] {
        for (actual, expected) in global_mods(items).into_iter().zip(expected) {
            assert!((actual - expected).abs() < 1e-4, "{items:?} {actual}");
        }
    }
}

/// An item that a purchase consumes is gone from its row, with its condition
#[test]
fn known_items_leave_with_the_components_of_a_purchase() {
    let input = game("Garen", &[ItemId::HauntingGuise], None, &["Garen"]);
    let known = KnownGame::default()
        .with_item_exceptions([ValueException::pack_item_id(ItemId::HauntingGuise, 1)]);

    for (consume, expected) in [(false, 1.06), (true, 1.0)] {
        let output = RealtimeBuilder::new(&input)
            .with_known(&known)
            .with_candidates(&[ItemId::LiandrysTorment])
            .with_consume_components(consume)
            .eval()
            .unwrap();
        let actual = output.damages.modifiers(1).damages.global_mod;

        assert!((actual - expected).abs() < 1e-4, "{consume} {actual}");
    }
}

#[test]
fn known_runes_count_if_the_player_has_them() {
    let known = KnownGame::default()
        .with_rune_exceptions([ValueException::pack_rune_id(RuneId::PressTheAttack, 1)]);

    for (rune, expected) in [(Some(RuneId::PressTheAttack), 1.08), (None, 1.0)] {
        let input = game("Garen", &[], rune, &["Garen"]);
        let output = input.builder().with_known(&known).eval().unwrap();
        let actual = output.damages.modifiers(0).damages.global_mod;

        assert!((actual - expected).abs() < 1e-4, "{rune:?} {actual}");
    }
}

#[test]
fn known_stacks_of_runes_reach_their_damage() {
    let rune = RuneId::DarkHarvest;
    let input = game("Garen", &[], Some(rune), &["Garen"]);
    let damage = |stacks| {
        let known =
            KnownGame::default().with_rune_exceptions([ValueException::pack_rune_id(rune, stacks)]);
        let output = input.builder().with_known(&known).eval().unwrap();

        output.damages.row(0).runes[0]
    };

    assert!(damage(20) > damage(0));
}

/// Combos start with the stacks of Guinsoo's Rageblade, whose fourth makes every third
/// attack apply on-hit effects twice
#[test]
fn combos_start_with_the_known_stacks_of_items() {
    let input = game("Ashe", &[ItemId::GuinsoosRageblade], None, &["Garen"]);
    let doubled = |stacks| {
        let known = KnownGame::default().with_item_exceptions([ValueException::pack_item_id(
            ItemId::GuinsoosRageblade,
            stacks,
        )]);
        let output = input
            .builder()
            .with_combo(&[ComboStep::Attack; 8])
            .with_known(&known)
            .eval()
            .unwrap();
        let steps = output.damages.combo(0).unwrap().steps;

        (1..=8)
            .filter(|n| steps[n - 1] > steps[0] + 5)
            .collect::<Vec<_>>()
    };

    assert_eq!(doubled(0), [7]);
    assert_eq!(doubled(4), [3, 6]);
}

#[test]
fn a_request_carries_what_is_known() {
    let input = game("Nasus", &[ItemId::Riftmaker], None, &["Sion"]);
    let known = enemy(
        KnownEnemy::new("Sion")
            .with_stacks(700)
            .with_health_ratio(0.5),
    )
    .with_stacks(321)
    .with_item_exceptions([ValueException::pack_item_id(ItemId::Riftmaker, 4)]);
    let request = RealtimeRequest {
        frame: input.clone(),
        combo: Box::default(),
        consume_components: false,
        purchases: false,
        known: known.clone(),
    };

    assert_eq!(
        request.eval(),
        input.builder().with_known(&known).eval(),
        "the request and the builder"
    );
    assert_ne!(request.eval(), realtime(&input));
}

#[cfg(feature = "serde")]
#[test]
fn unknown_fields_may_be_missing() {
    let known = |json| serde_json::from_str::<KnownGame>(json).unwrap();

    assert_eq!(known("{}"), KnownGame::default());
    assert_eq!(
        known(r#"{"enemies":[{"riot_id":"Sion","health_ratio":0.5}]}"#),
        enemy(KnownEnemy::new("Sion").with_health_ratio(0.5))
    );
}

/// Spear of Shojin raises the damage of abilities, and its attack damage passes the ability
/// power. Both only count on the rows that have it, against every enemy
#[test]
fn each_purchase_keeps_its_modifiers_against_every_enemy() {
    const SHOJIN: ItemId = ItemId::SpearOfShojin;

    let input = game("Garen", &[], None, &["Garen", "Lux", "Ahri"]);
    let known =
        KnownGame::default().with_item_exceptions([ValueException::pack_item_id(SHOJIN, 4)]);
    let output = RealtimeBuilder::new(&input)
        .with_known(&known)
        .with_candidates(&[ItemId::Boots, SHOJIN])
        .eval()
        .unwrap();

    assert_eq!(output.damages.rows(), 9);

    for r in 0..9 {
        let Modifiers { damages, abilities } = output.damages.modifiers(r);
        let has_shojin = r % 3 == 2;
        let adaptive_type = match has_shojin {
            true => AdaptiveType::Physical,
            false => AdaptiveType::Magic,
        };

        assert_eq!(abilities.q > 1.0, has_shojin, "row {r}");
        assert_eq!(damages.adaptive_type, adaptive_type, "row {r}");
    }
}
