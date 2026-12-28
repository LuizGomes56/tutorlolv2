//! Dragon Souls and the Aspect of the Dragon. The calculator takes them as inputs, and a
//! live game tells who has them from the kills of dragons
#![cfg(feature = "engine")]

use core::num::NonZeroU8;
use math::{
    AbilityLevels, ChampionId, DamageType, ItemId, L_MSTR,
    calculator::{calculator, calculator_with_combo},
    model::*,
    realtime::{get_dragons, realtime},
    riot::*,
};

const LEVEL: NonZeroU8 = NonZeroU8::new(18).unwrap();

fn enemies() -> &'static [InputMinData<'static, EnemyStats>] {
    Box::leak(Box::new([ChampionId::Garen, ChampionId::Ahri].map(
        |champion_id| InputMinData {
            champion_id,
            level: LEVEL,
            ..Default::default()
        },
    )))
}

fn input(dragons: Dragons, level: u8) -> InputGame<'static> {
    InputGame {
        active_player: InputActivePlayer {
            data: InputMinData {
                champion_id: ChampionId::Riven,
                items: &[ItemId::BlackCleaver, ItemId::NashorsTooth],
                level: NonZeroU8::new(level).unwrap(),
                ..Default::default()
            },
            ..Default::default()
        },
        enemy_players: enemies(),
        dragons,
        monsters: true,
        ..Default::default()
    }
}

fn soul(soul: DragonSoul) -> Dragons {
    let mut dragons = Dragons::default();
    dragons.ally.soul = Some(soul);
    dragons
}

fn aspect(seconds: u16) -> Dragons {
    let mut dragons = Dragons::default();
    dragons.aspect = Some(seconds);
    dragons
}

fn kinds(out: &OutputGame) -> Vec<BuffId> {
    out.buffs_meta.iter().map(|meta| meta.kind).collect()
}

fn close(actual: i32, expected: f32) {
    assert!(
        (actual as f32 - expected).abs() <= 1.0,
        "{actual} != {expected}"
    );
}

#[test]
fn the_infernal_soul_deals_adaptive_damage() {
    let out = calculator(input(soul(DragonSoul::Fire), 18));

    assert_eq!(kinds(&out), [BuffId::InfernalSoul]);

    for r in 0..2 + L_MSTR {
        let ctx = out.damages.ctx(r);
        let modifier = out
            .damages
            .modifiers(r)
            .damages
            .modifier(DamageType::Adaptive);
        let damage = 100.0
            + 0.225 * ctx.bonus_ad()
            + 0.135 * ctx.ability_power
            + 0.0275 * ctx.bonus_health();

        assert!(ctx.bonus_ad() > 0.0 && ctx.ability_power > 0.0 && ctx.bonus_health() > 0.0);
        close(out.damages.row(r).buffs[0], modifier * damage);
    }
}

#[test]
fn the_hextech_soul_deals_true_damage_by_level() {
    for (level, damage) in [(1, 25.0), (18, 50.0)] {
        let out = calculator(input(soul(DragonSoul::Hextech), level));

        assert_eq!(kinds(&out), [BuffId::HextechSoul]);
        close(out.damages.row(0).buffs[0], damage);
    }
}

#[test]
fn the_other_souls_deal_no_damage() {
    let plain = calculator(input(Dragons::default(), 18));

    for soul_type in [
        DragonSoul::Air,
        DragonSoul::Chemtech,
        DragonSoul::Earth,
        DragonSoul::Water,
    ] {
        assert_eq!(calculator(input(soul(soul_type), 18)), plain);
    }

    let mut dragons = Dragons::default();
    dragons.enemy.soul = Some(DragonSoul::Fire);

    assert_eq!(calculator(input(dragons, 18)), plain);
}

#[test]
fn the_aspect_of_the_dragon_burns_more_with_the_minutes() {
    // Measured in game, but for the first and the last
    for (minutes, seconds, damage) in [
        (3, 0, 75),
        (25, 0, 75),
        (27, 0, 90),
        (38, 50, 180),
        (40, 0, 195),
        (41, 10, 195),
        (42, 30, 210),
        (44, 20, 225),
        (60, 0, 225),
    ] {
        let out = calculator(input(aspect(minutes * 60 + seconds), 18));

        assert_eq!(kinds(&out), [BuffId::AspectOfTheDragon]);
        assert_eq!(out.damages.row(0).buffs[0], damage, "{minutes}:{seconds}");
    }
}

#[test]
fn buffs_only_add_their_own_damage() {
    let mut dragons = soul(DragonSoul::Fire);
    dragons.aspect = Some(0);

    let plain = calculator(input(Dragons::default(), 18));
    let out = calculator(input(dragons, 18));

    assert_eq!(
        kinds(&out),
        [BuffId::InfernalSoul, BuffId::AspectOfTheDragon]
    );
    assert!(plain.damages.row(0).buffs.is_empty());

    for r in 0..2 + L_MSTR {
        let (row, base) = (out.damages.row(r), plain.damages.row(r));

        assert_eq!(row.attacks, base.attacks);
        assert_eq!(row.abilities, base.abilities);
        assert_eq!(row.items, base.items);
        assert_eq!(row.sum(), base.sum() + row.buffs.iter().sum::<i32>());
    }

    let view = out.enemy_view(0).unwrap();

    assert_eq!(
        view.buff(BuffId::InfernalSoul),
        Some(out.damages.row(0).buffs[0])
    );
    assert_eq!(view.buff(BuffId::HextechSoul), None);
}

/// Their cooldowns and the duration of the burn are longer than most combos, whose steps
/// have no time
#[test]
fn a_combo_counts_each_buff_once_on_its_first_damage() {
    let mut dragons = soul(DragonSoul::Hextech);
    dragons.aspect = Some(45 * 60);

    let combo = &[ComboStep::Attack; 3];
    let plain = calculator_with_combo(input(Dragons::default(), 18), combo).unwrap();
    let out = calculator_with_combo(input(dragons, 18), combo).unwrap();

    for r in 0..2 + L_MSTR {
        let (row, base) = (
            out.damages.combo(r).unwrap(),
            plain.damages.combo(r).unwrap(),
        );

        close(row.steps[0], (base.steps[0] + 50 + 225) as f32);
        assert_eq!(row.steps[1..], base.steps[1..]);
        close(row.total, (base.total + 50 + 225) as f32);
    }
}

fn kill(time: f32, dragon_type: &'static str, killer: &'static str) -> RealtimeEvent<'static> {
    let kill = RiotMonsterKill::new(killer, Box::new([]), false);

    RealtimeEvent::new(0, time, RiotEventKind::DragonKill { dragon_type, kill })
}

fn death(time: f32, victim_name: &'static str) -> RealtimeEvent<'static> {
    RealtimeEvent::new(
        0,
        time,
        RiotEventKind::ChampionKill {
            killer_name: "enemy",
            victim_name,
            assisters: Box::new([]),
        },
    )
}

fn frame(time: f32, events: Vec<RealtimeEvent<'static>>) -> RiotRealtime<'static> {
    let mut stats = RiotChampionStats::default();
    stats.attack_damage = 200.0;
    stats.max_health = 2000.0;
    stats.current_health = 2000.0;

    let levels = AbilityLevels {
        q: 5,
        w: 5,
        e: 5,
        r: 3,
    };
    let active = RiotActivePlayer::new("self#1", LEVEL, RiotAbilities::from_levels(levels), stats);
    let players = [
        ("self#1", "ORDER"),
        ("ally#1", "ORDER"),
        ("enemy#1", "CHAOS"),
    ]
    .map(|(id, team)| RiotAllPlayers::new("Garen", id, team, LEVEL));
    let mut game = RiotRealtime::new(
        active,
        Box::new(players),
        RiotRealtimeGameData::new(time, 11),
    );

    game.events.events = events.into_boxed_slice();
    game
}

#[test]
fn the_fourth_elemental_dragon_of_a_team_gives_its_soul() {
    let mut events = vec![
        kill(300.0, "Earth", "ally"),
        kill(600.0, "Water", "self"),
        kill(900.0, "Fire", "enemy"),
        kill(1200.0, "Fire", "ally"),
    ];
    let players = frame(0.0, vec![]).all_players;
    let souls = |events: &[_]| {
        let dragons = get_dragons(events, &players, Team::Blue);
        (dragons.ally.soul, dragons.enemy.soul)
    };

    assert_eq!(souls(&events), (None, None));

    // The Elder Dragon isn't elemental
    events.push(kill(1300.0, "Elder", "ally"));
    assert_eq!(souls(&events), (None, None));

    events.push(kill(1500.0, "Fire", "ally"));
    assert_eq!(souls(&events), (Some(DragonSoul::Fire), None));

    events.extend([1600.0, 1700.0, 1800.0].map(|time| kill(time, "Hextech", "enemy")));
    assert_eq!(
        souls(&events),
        (Some(DragonSoul::Fire), Some(DragonSoul::Hextech))
    );
}

#[test]
fn a_live_game_knows_who_has_the_aspect_of_the_dragon() {
    let aspect = |time, events| realtime(&frame(time, events)).unwrap().dragons.aspect;
    let elder = || kill(2100.0, "Elder", "ally");

    assert_eq!(aspect(2101.0, vec![elder()]), Some(2101));
    // Its burn grows while the player has it
    assert_eq!(aspect(2249.0, vec![elder()]), Some(2249));
    // It lasts 150 seconds, and ends with the death of the player
    assert_eq!(aspect(2251.0, vec![elder()]), None);
    assert_eq!(aspect(2150.0, vec![elder(), death(2120.0, "self")]), None);
    assert_eq!(
        aspect(2150.0, vec![elder(), death(2120.0, "ally")]),
        Some(2150)
    );
    // Those who were dead when it was killed don't get it
    let mut dead = frame(2101.0, vec![death(2090.0, "self"), elder()]);
    dead.all_players[0].is_dead = true;
    assert_eq!(realtime(&dead).unwrap().dragons.aspect, None);

    assert_eq!(aspect(2101.0, vec![kill(2100.0, "Elder", "enemy")]), None);
    assert_eq!(aspect(2101.0, vec![kill(2100.0, "Fire", "ally")]), None);
}

#[test]
fn live_buffs_deal_damage() {
    let mut events = (1..=4)
        .map(|n| kill(n as f32 * 300.0, "Hextech", "ally"))
        .collect::<Vec<_>>();
    events.push(kill(2100.0, "Elder", "ally"));

    let game = frame(2110.0, events);
    let out = realtime(&game).unwrap();

    assert_eq!(
        out.buffs_meta
            .iter()
            .map(|meta| meta.kind)
            .collect::<Vec<_>>(),
        [BuffId::HextechSoul, BuffId::AspectOfTheDragon]
    );
    close(out.enemy_damages(0).buffs[0], 50.0);
    close(out.enemy_damages(0).buffs[1], 150.0);
}
