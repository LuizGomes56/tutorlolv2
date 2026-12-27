//! Damage increases that only apply while a condition is met, which the user turns
//! on with an exception of any stacks but zero. Only the calculator has them: a live
//! game doesn't say whether they are active
#![cfg(feature = "engine")]

use core::num::NonZeroU8;
use math::{
    AbilityId, AbilityName, ChampionId, Ctx, GameMap, ItemId, L_MSTR, RuneId,
    calculator::{calculator, calculator_with_combo},
    model::*,
    realtime::RealtimeBuilder,
    riot::*,
};

const LEVEL: NonZeroU8 = NonZeroU8::new(18).unwrap();
const MELEE: ChampionId = ChampionId::Garen;
const RANGED: ChampionId = ChampionId::Ahri;

const ENEMY: [InputMinData<'static, EnemyStats>; 1] = [InputMinData {
    stats: None,
    items: &[],
    item_exceptions: &[],
    stacks: 0,
    level: LEVEL,
    champion_id: ChampionId::Garen,
    is_mega_gnar: false,
}];

fn game<'a>(
    champion_id: ChampionId,
    items: &'a [ValueException],
    runes: &'a [ValueException],
) -> InputGame<'a> {
    InputGame {
        active_player: InputActivePlayer {
            data: InputMinData {
                champion_id,
                level: LEVEL,
                item_exceptions: items,
                ..Default::default()
            },
            rune_exceptions: runes,
            abilities: AbilityLevels {
                q: 5,
                w: 5,
                e: 5,
                r: 3,
            },
            ..Default::default()
        },
        enemy_players: &ENEMY,
        monsters: true,
        ..Default::default()
    }
}

/// How much more physical, magic and true damage a row takes than its resists alone
fn increase(ctx: Ctx) -> [f32; 3] {
    [
        ctx.physical_multiplier() / ctx.physical_resist(),
        ctx.magic_multiplier() / ctx.magic_resist(),
        ctx.true_multiplier(),
    ]
}

#[track_caller]
fn close(actual: [f32; 3], expected: [f32; 3], context: &str) {
    for (a, b) in actual.into_iter().zip(expected) {
        assert!(
            (a - b).abs() < 1e-4,
            "{context}: {actual:?} != {expected:?}"
        );
    }
}

/// Every condition of an item, with the increase against champions and monsters
const ITEMS: [(ItemId, ChampionId, [f32; 3], [f32; 3]); 8] = [
    (ItemId::AbyssalMask, MELEE, [1.0, 1.12, 1.0], [1.0; 3]),
    (ItemId::HorizonFocus, MELEE, [1.1; 3], [1.0; 3]),
    (ItemId::LiandrysTorment, MELEE, [1.06; 3], [1.06; 3]),
    (ItemId::HauntingGuise, MELEE, [1.06; 3], [1.06; 3]),
    (ItemId::Bloodsong, MELEE, [1.08; 3], [1.0; 3]),
    (ItemId::Bloodsong, RANGED, [1.05; 3], [1.0; 3]),
    (ItemId::ImperialMandate, MELEE, [1.07; 3], [1.0; 3]),
    (ItemId::ImmortalPath, MELEE, [1.04; 3], [1.04; 3]),
];

#[test]
fn active_conditions_of_items_increase_damage() {
    for (item, champion, champions, monsters) in ITEMS {
        let active = [ValueException::pack_item_id(item, 1)];
        let mut input = game(champion, &active, &[]);

        // Supplied stats say nothing of the increases, so they count there too
        for stats in [None, Some(PlayerStats::default())] {
            input.active_player.data.stats = stats;

            let output = calculator(input);
            let context = format!("{item:?} {champion:?} {}", stats.is_some());

            close(increase(output.damages.ctx(0)), champions, &context);
            for r in 1..=L_MSTR {
                close(increase(output.damages.ctx(r)), monsters, &context);
            }
        }
    }
}

#[test]
fn press_the_attack_increases_damage_against_champions() {
    let active = [ValueException::pack_rune_id(RuneId::PressTheAttack, 1)];
    let output = calculator(game(MELEE, &[], &active));

    close(increase(output.damages.ctx(0)), [1.08; 3], "champion");
    close(increase(output.damages.ctx(1)), [1.0; 3], "monster");
}

#[test]
fn stacks_of_a_condition_are_a_boolean() {
    for (stacks, expected) in [(0, 1.0), (1, 1.1), (7, 1.1)] {
        let exceptions = [ValueException::pack_item_id(ItemId::HorizonFocus, stacks)];
        let output = calculator(game(MELEE, &exceptions, &[]));

        close(increase(output.damages.ctx(0)), [expected; 3], "stacks");
    }
}

#[test]
fn different_conditions_multiply() {
    let active = [
        ValueException::pack_item_id(ItemId::HorizonFocus, 1),
        ValueException::pack_item_id(ItemId::AbyssalMask, 1),
    ];
    let output = calculator(game(MELEE, &active, &[]));

    close(
        increase(output.damages.ctx(0)),
        [1.1, 1.1 * 1.12, 1.1],
        "both",
    );
}

/// Attacks, abilities and combos all take the increase, once
#[test]
fn conditions_reach_every_damage() {
    use ComboStep::{Ability, Attack, Crit};

    let combo = [Attack, Crit, Ability(AbilityId::E(AbilityName::Void))];
    let combo = match MELEE.index_of_ability(AbilityId::E(AbilityName::Void)) {
        Some(_) => &combo[..],
        None => &combo[..2],
    };
    let active = [ValueException::pack_item_id(ItemId::HorizonFocus, 1)];
    let plain = calculator_with_combo(game(MELEE, &[], &[]), combo).unwrap();
    let output = calculator_with_combo(game(MELEE, &active, &[]), combo).unwrap();

    let increased = |before: i32, after: i32| {
        let expected = before as f32 * 1.1;
        assert!(
            (after as f32 - expected).abs() <= 1.5,
            "{before} -> {after}"
        );
    };

    let (a, b) = (plain.damages.row(0), output.damages.row(0));
    increased(a.attacks.basic_attack, b.attacks.basic_attack);
    increased(a.attacks.critical_strike, b.attacks.critical_strike);
    assert!(a.abilities.iter().any(|&damage| damage > 0));
    for (&a, &b) in a.abilities.iter().zip(b.abilities) {
        increased(a, b);
    }

    // The condition is active since the first step
    let (a, b) = (plain.damages.combo(0), output.damages.combo(0));
    for (&a, &b) in a.unwrap().steps.iter().zip(b.unwrap().steps) {
        assert!(a > 0);
        increased(a, b);
    }
}

#[test]
fn terminus_penetration_is_a_stat() {
    let active = [ValueException::pack_item_id(ItemId::Terminus, 1)];

    for (game_map, penetration) in [(GameMap::SummonersRift, 30.0), (GameMap::Arena, 24.0)] {
        let mut input = game(MELEE, &active, &[]);
        input.game_map = game_map;
        let stats = calculator(input).current_player.current_stats;

        assert!((stats.armor_penetration_percent - penetration).abs() < 1e-3);
        assert!((stats.magic_penetration_percent - penetration).abs() < 1e-3);
    }

    // Supplied stats already include it
    let supplied = PlayerStats {
        armor_penetration_percent: 12.0,
        ..PlayerStats::default()
    };
    let mut input = game(MELEE, &active, &[]);
    input.active_player.data.stats = Some(supplied);

    assert_eq!(calculator(input).current_player.current_stats, supplied);
}

#[test]
#[cfg(feature = "client-data")]
fn conditions_are_listed_as_exceptions() {
    for (item, ..) in ITEMS {
        assert!(
            ItemId::exceptions(true).contains_const(item as _),
            "{item:?}"
        );
    }

    assert!(ItemId::exceptions(true).contains_const(ItemId::Terminus as _));
    assert!(RuneId::exceptions().contains_const(RuneId::PressTheAttack as _));
}

/// Lord Dominik's Regards against an enemy of `items`: 1% every 100 bonus health
fn giant_slayer(bonus_health: f32) -> f32 {
    1.0 + 0.0001 * bonus_health.min(1500.0)
}

/// It depends on nothing but the target, so it needs no exception
#[test]
fn lord_dominiks_regards_grows_with_the_health_of_champions() {
    for items in [
        &[][..],
        &[ItemId::GiantsBelt],
        &[
            ItemId::WarmogsArmor,
            ItemId::Heartsteel,
            ItemId::SteraksGage,
        ],
    ] {
        let enemies = [InputMinData { items, ..ENEMY[0] }];
        let mut input = game(MELEE, &[], &[]);
        input.active_player.data.items = &[ItemId::LordDominiksRegards];
        input.enemy_players = &enemies;

        let output = calculator(input);
        let expected = giant_slayer(output.enemies[0].bonus_stats.max_health);

        assert_eq!(items.is_empty(), expected == 1.0);
        close(increase(output.damages.ctx(0)), [expected; 3], "champion");
        close(increase(output.damages.ctx(1)), [1.0; 3], "monster");
    }
}

#[test]
fn lord_dominiks_regards_applies_in_live_games() {
    let player = |name, id, team, items: &[ItemId]| {
        let mut player = RiotAllPlayers::new(name, id, team, LEVEL);
        player.position = "TOP";
        player.items = items
            .iter()
            .map(|item| RiotItems::new(item.riot_id()))
            .collect();
        player
    };

    for owned in [true, false] {
        let mut stats = RiotChampionStats::default();
        stats.attack_damage = 200.0;
        stats.max_health = 2000.0;
        stats.current_health = 2000.0;
        stats.armor_penetration_percent = 1.0;
        stats.magic_penetration_percent = 1.0;

        let items: &[ItemId] = match owned {
            true => &[ItemId::LordDominiksRegards],
            false => &[],
        };
        let input = RiotRealtime::new(
            RiotActivePlayer::new(
                "self",
                LEVEL,
                RiotAbilities::from_levels(AbilityLevels::default()),
                stats,
            ),
            Box::new([
                player("Garen", "self", "ORDER", items),
                player("Garen", "enemy", "CHAOS", &[ItemId::WarmogsArmor]),
            ]),
            RiotRealtimeGameData::new(1800.0, 11),
        );
        let output = RealtimeBuilder::new(&input)
            .with_candidates(&[ItemId::LordDominiksRegards, ItemId::LongSword])
            .eval()
            .unwrap();
        let expected = giant_slayer(output.enemies[0].bonus_stats.max_health);
        let own = match owned {
            true => expected,
            false => 1.0,
        };

        close(increase(output.enemy_damages(0).ctx), [own; 3], "own row");

        // The purchase counts on its own row, once
        for (i, item) in output.siml_items.iter().enumerate() {
            let expected = match item {
                ItemId::LordDominiksRegards => expected,
                _ => own,
            };
            let [physical, _, _] = increase(output.siml_damages(0, i).ctx);
            assert!((physical - expected).abs() < 1e-3, "{item:?} {physical}");
        }

        assert_eq!(output.siml_items.len(), 2);
    }
}

/// Damage of each step of `combo` with and without Focused Will, on a champion who
/// owns Spear of Shojin. The stats are supplied, so the item changes nothing else
fn focused_will(champion_id: ChampionId, combo: &[ComboStep]) -> Vec<(i32, i32)> {
    let steps = |items| {
        let mut input = game(champion_id, &[], &[]);
        input.active_player.data.items = items;
        input.active_player.data.stats = Some(PlayerStats {
            attack_damage: 1000.0,
            ability_power: 1000.0,
            max_health: 3000.0,
            current_health: 3000.0,
            crit_damage: 175.0,
            ..PlayerStats::default()
        });

        let output = calculator_with_combo(input, combo).unwrap();
        output.damages.combo(0).unwrap().steps.to_vec()
    };

    steps(&[])
        .into_iter()
        .zip(steps(&[ItemId::SpearOfShojin]))
        .collect()
}

#[track_caller]
fn stacked(steps: &[(i32, i32)], stacks: &[i32]) {
    assert_eq!(steps.len(), stacks.len());

    for (i, (&(plain, damage), &stacks)) in steps.iter().zip(stacks).enumerate() {
        let expected = plain as f32 * (1.0 + 0.03 * stacks as f32);

        assert!(
            (damage as f32 - expected).abs() <= 2.0,
            "step {i}: {plain} -> {damage}, not {expected}"
        );
    }
}

#[test]
fn spear_of_shojin_gains_a_stack_on_every_ability_of_a_combo() {
    let w = ComboStep::Ability(AbilityId::W(AbilityName::Void));
    let steps = focused_will(ChampionId::Riven, &[w; 7]);

    assert!(steps.iter().all(|&(plain, _)| plain > 500));
    stacked(&steps, &[0, 1, 2, 3, 4, 4, 4]);
}

/// Attacks, passives and abilities that only grant attack damage are not casts that
/// deal ability damage, and none of the attacks is increased
#[test]
fn only_damaging_casts_stack_spear_of_shojin() {
    use AbilityName::Void;
    use ComboStep::{Ability, Attack};

    let w = Ability(AbilityId::W(Void));
    let passive = Ability(AbilityId::P(Void));
    let buff = Ability(AbilityId::R(Void));

    let steps = focused_will(ChampionId::Riven, &[w, Attack, buff, passive, Attack, w, w]);

    stacked(&steps, &[0, 0, 0, 0, 0, 1, 2]);
}

/// The bonus damage of an empowered attack is the ability's, and the attack isn't
#[test]
fn empowered_attacks_stack_spear_of_shojin() {
    use AbilityName::Void;
    use ComboStep::{Ability, Attack};

    let q = Ability(AbilityId::Q(Void));
    let steps = focused_will(ChampionId::Vayne, &[q, Attack, q, Attack]);

    stacked(&steps[..3], &[0, 0, 1]);
}

/// Outside of combos nothing says how many abilities were cast
#[test]
fn spear_of_shojin_is_fully_stacked_in_the_rows() {
    let w = ChampionId::Riven
        .index_of_ability(AbilityId::W(AbilityName::Void))
        .unwrap();
    let damage = |items| {
        let mut input = game(ChampionId::Riven, &[], &[]);
        input.active_player.data.items = items;
        input.active_player.data.stats = Some(PlayerStats {
            attack_damage: 1000.0,
            ..PlayerStats::default()
        });
        calculator(input).damages.row(0).abilities[w]
    };

    stacked(&[(damage(&[]), damage(&[ItemId::SpearOfShojin]))], &[4]);
}
