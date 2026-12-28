//! Damage increases that only apply while a condition is met, which the user turns
//! on with an exception of any stacks but zero. A live game doesn't say whether they are
//! active, so there they only count if the user knows it, see `known_game.rs`
#![cfg(feature = "engine")]

use core::num::NonZeroU8;
use math::{
    AbilityId, AbilityName, ChampionId, GameMap, ItemId, L_MSTR, RuneId,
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
fn increase(table: &DamageTable, r: usize) -> [f32; 3] {
    let ctx = table.ctx(r);
    let damages = table.modifiers(r).damages;

    [
        damages.global_mod * damages.physical_mod / ctx.physical_resist(),
        damages.global_mod * damages.magic_mod / ctx.magic_resist(),
        damages.global_mod * damages.true_mod,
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

            close(increase(&output.damages, 0), champions, &context);
            for r in 1..=L_MSTR {
                close(increase(&output.damages, r), monsters, &context);
            }
        }
    }
}

#[test]
fn press_the_attack_increases_damage_against_champions() {
    let active = [ValueException::pack_rune_id(RuneId::PressTheAttack, 1)];
    let output = calculator(game(MELEE, &[], &active));

    close(increase(&output.damages, 0), [1.08; 3], "champion");
    close(increase(&output.damages, 1), [1.0; 3], "monster");
}

#[test]
fn stacks_of_a_condition_are_a_boolean() {
    for (stacks, expected) in [(0, 1.0), (1, 1.1), (7, 1.1)] {
        let exceptions = [ValueException::pack_item_id(ItemId::HorizonFocus, stacks)];
        let output = calculator(game(MELEE, &exceptions, &[]));

        close(increase(&output.damages, 0), [expected; 3], "stacks");
    }
}

#[test]
fn different_conditions_multiply() {
    let active = [
        ValueException::pack_item_id(ItemId::HorizonFocus, 1),
        ValueException::pack_item_id(ItemId::AbyssalMask, 1),
    ];
    let output = calculator(game(MELEE, &active, &[]));

    close(increase(&output.damages, 0), [1.1, 1.1 * 1.12, 1.1], "both");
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
    assert!(ItemId::exceptions(true).contains_const(ItemId::SpearOfShojin as _));
    assert!(ItemId::exceptions(true).contains_const(ItemId::Riftmaker as _));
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
        close(increase(&output.damages, 0), [expected; 3], "champion");
        close(increase(&output.damages, 1), [1.0; 3], "monster");
    }
}

/// A live game of `champion` with `items` and `runes` against a Garen of 1000 bonus
/// health from an item
fn live_game(
    champion: &'static str,
    items: &[ItemId],
    runes: &[RuneId],
    current_health: f32,
) -> RiotRealtime<'static> {
    let player = |name, id, team, items: &[ItemId]| {
        let mut player = RiotAllPlayers::new(name, id, team, LEVEL);
        player.position = "TOP";
        player.items = items
            .iter()
            .map(|item| RiotItems::new(item.riot_id()))
            .collect();
        player
    };

    let mut stats = RiotChampionStats::default();
    stats.attack_damage = 1000.0;
    stats.max_health = 2000.0;
    stats.current_health = current_health;
    stats.crit_damage = 175.0;
    stats.armor_penetration_percent = 1.0;
    stats.magic_penetration_percent = 1.0;

    let abilities = RiotAbilities::from_levels(AbilityLevels {
        q: 5,
        w: 5,
        e: 5,
        r: 3,
    });
    let mut active = RiotActivePlayer::new("self", LEVEL, abilities, stats);

    active.full_runes.general_runes = Some(
        runes
            .iter()
            .map(|rune| RiotRune::new(rune.riot_id()))
            .collect(),
    );

    RiotRealtime::new(
        active,
        Box::new([
            player(champion, "self", "ORDER", items),
            player("Garen", "enemy", "CHAOS", &[ItemId::WarmogsArmor]),
        ]),
        RiotRealtimeGameData::new(1800.0, 11),
    )
}

#[test]
fn lord_dominiks_regards_applies_in_live_games() {
    const CANDIDATES: &[ItemId] = &[ItemId::LordDominiksRegards, ItemId::LongSword];

    for (items, owned) in [(&CANDIDATES[..1], true), (&[], false)] {
        let input = live_game("Garen", items, &[], 2000.0);
        let output = RealtimeBuilder::new(&input)
            .with_candidates(CANDIDATES)
            .eval()
            .unwrap();
        let expected = giant_slayer(output.enemies[0].bonus_stats.max_health);
        let own = match owned {
            true => expected,
            false => 1.0,
        };

        close(increase(&output.damages, 0), [own; 3], "own row");

        // The purchase counts on its own row, once
        for (i, expected) in [expected, own].into_iter().enumerate() {
            let [physical, _, _] = increase(&output.damages, 1 + i);
            assert!((physical - expected).abs() < 1e-3, "{i} {physical}");
        }
    }
}

/// A live game doesn't say how long the fight has been, nor how many abilities were
/// cast, so counting these items as stacked would overestimate the damage
#[test]
fn live_games_never_assume_that_an_item_is_stacked() {
    const STACKED: &[ItemId] = &[ItemId::Riftmaker, ItemId::SpearOfShojin];

    for items in [STACKED, &[]] {
        let input = live_game("Riven", items, &[], 2000.0);
        let output = RealtimeBuilder::new(&input)
            .with_candidates(STACKED)
            .eval()
            .unwrap();

        for r in 0..output.damages.rows() {
            let modifiers = output.damages.modifiers(r);

            assert_eq!(modifiers.damages.global_mod, 1.0, "row {r}");
            assert_eq!(modifiers.abilities, AbilityModifiers::default(), "row {r}");
        }
    }
}

#[test]
fn combos_of_live_games_count_the_stacks_of_spear_of_shojin() {
    let w = ComboStep::Ability(AbilityId::W(AbilityName::Void));
    let steps = |items| {
        let input = live_game("Riven", items, &[], 2000.0);
        let output = RealtimeBuilder::new(&input)
            .with_purchases(false)
            .with_combo(&[w; 6])
            .eval()
            .unwrap();

        output.damages.combo(0).unwrap().steps.to_vec()
    };
    let steps = steps(&[])
        .into_iter()
        .zip(steps(&[ItemId::SpearOfShojin]))
        .collect::<Vec<_>>();

    stacked(&steps, &[0, 1, 2, 3, 4, 4]);
}

/// Damages of an attack, a critical strike and both on-hit columns, and of the steps of
/// `[Attack, Crit]`
fn attacks(table: &DamageTable, r: usize) -> Vec<i32> {
    let attacks = table.row(r).attacks;
    let mut damages = vec![
        attacks.basic_attack,
        attacks.critical_strike,
        attacks.onhit_damage.minimum_damage,
        attacks.onhit_damage.maximum_damage,
    ];

    damages.extend(table.combo(r).unwrap().steps);
    damages
}

#[track_caller]
fn increased(before: &[i32], after: &[i32], ratio: f32) {
    assert_eq!(before.len(), after.len());

    for (&a, &b) in before.iter().zip(after) {
        let expected = a as f32 * ratio;
        assert!(
            (b as f32 - expected).abs() <= 1.5,
            "{a} -> {b}, not {expected}"
        );
    }
}

const ATTACKS: &[ComboStep] = &[ComboStep::Attack, ComboStep::Crit];

/// Last Stand deals 11% more damage below 30% health, and Cut Down 8% more to
/// champions above 60%
#[test]
fn runes_increase_attacks_in_live_games() {
    let damages = |runes| {
        let input = live_game("Garen", &[], runes, 200.0);
        let output = RealtimeBuilder::new(&input)
            .with_purchases(false)
            .with_combo(ATTACKS)
            .eval()
            .unwrap();

        attacks(&output.damages, 0)
    };
    let plain = damages(&[]);

    increased(&plain, &damages(&[RuneId::LastStand]), 1.11);

    // The critical strike of the combo finds the enemy below the threshold
    let cut_down = damages(&[RuneId::CutDown]);
    increased(&plain[..5], &cut_down[..5], 1.08);
}

#[test]
fn runes_and_maps_increase_attacks_in_the_calculator() {
    let damages = |runes, game_map| {
        let mut input = game(MELEE, &[], &[]);
        input.active_player.runes = runes;
        input.game_map = game_map;
        input.active_player.data.stats = Some(PlayerStats {
            attack_damage: 1000.0,
            max_health: 2000.0,
            current_health: 200.0,
            crit_damage: 175.0,
            ..PlayerStats::default()
        });

        let output = calculator_with_combo(input, ATTACKS).unwrap();
        (attacks(&output.damages, 0), attacks(&output.damages, 1))
    };
    let rift = GameMap::SummonersRift;
    let (champion, monster) = damages(&[], rift);
    let (with_rune, monster_with_rune) = damages(&[RuneId::LastStand], rift);

    increased(&champion, &with_rune, 1.11);
    increased(&monster, &monster_with_rune, 1.11);

    // A map changes the damage each champion deals and takes
    let mut input = game(MELEE, &[], &[]);
    input.game_map = GameMap::Aram;
    let output = calculator(input);
    let row = output.damages.row(0);
    let modifier = output.damages.modifiers(0).damages.global_mod;
    let expected = row.ctx.attack_damage * row.ctx.physical_resist() * modifier;

    assert_ne!(modifier, 1.0);
    assert!((row.attacks.basic_attack as f32 - expected).abs() <= 1.0);
}

/// Coup de Grace and Cut Down only increase the damage to champions, whatever the
/// health of the monster during the combo
#[test]
fn runes_that_need_a_champion_ignore_monsters_in_combos() {
    let steps = |runes| {
        let mut input = game(MELEE, &[], &[]);
        input.active_player.runes = runes;
        let output = calculator_with_combo(input, &[ComboStep::Attack; 60]).unwrap();

        (1..=L_MSTR)
            .flat_map(|r| output.damages.combo(r).unwrap().steps.to_vec())
            .collect::<Vec<_>>()
    };
    let plain = steps(&[]);

    assert_eq!(plain, steps(&[RuneId::CoupDeGrace]));
    assert_eq!(plain, steps(&[RuneId::CutDown]));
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

/// [`stacked`], for the damage that abilities add to the attacks of `steps`. The attacks
/// themselves, which don't increase, deal what the plain combo `[Attack]` does
#[track_caller]
fn empowered(champion_id: ChampionId, steps: &[ComboStep], stacks: &[i32]) {
    let attack = focused_will(champion_id, &[ComboStep::Attack])[0].0;
    let bonuses = focused_will(champion_id, steps)
        .into_iter()
        .zip(steps)
        .filter(|(_, step)| matches!(step, ComboStep::Attack))
        .map(|((plain, damage), _)| (plain - attack, damage - attack))
        .collect::<Vec<_>>();

    assert!(bonuses.iter().all(|&(plain, _)| plain > 100), "{bonuses:?}");
    stacked(&bonuses, stacks);
}

/// Preparing the next attacks deals nothing: the stack comes with the first of them,
/// once for each cast
#[test]
fn prepared_attacks_stack_spear_of_shojin_once_they_hit() {
    use ComboStep::{Ability, Attack};

    let q = Ability(AbilityId::Q(AbilityName::Min));

    empowered(ChampionId::Shen, &[q, Attack, Attack, Attack], &[0, 1, 1]);
    empowered(ChampionId::Shen, &[q, q, q, q, Attack, Attack], &[0, 1]);
    empowered(
        ChampionId::Shen,
        &[q, Attack, q, Attack, Attack],
        &[0, 1, 2],
    );
}

/// Same for abilities that stay on, however often they are turned on before a hit
#[test]
fn toggled_abilities_stack_spear_of_shojin_once_they_hit() {
    use ComboStep::{Ability, Attack};

    let w = Ability(AbilityId::W(AbilityName::Void));

    empowered(ChampionId::KogMaw, &[w, Attack, Attack, Attack], &[0, 1, 1]);
    empowered(ChampionId::KogMaw, &[w, w, w, Attack, Attack], &[0, 1]);
    empowered(
        ChampionId::KogMaw,
        &[w, Attack, w, w, Attack, Attack],
        &[0, 1, 2],
    );
}

/// An ability that wasn't learned deals nothing, so it gives no stack
#[test]
fn unlearned_abilities_do_not_stack_spear_of_shojin() {
    use ComboStep::{Ability, Attack};

    let w = AbilityId::W(AbilityName::Void);
    let steps = |items| {
        let mut input = game(ChampionId::KogMaw, &[], &[]);
        input.active_player.abilities.w = 0;
        input.active_player.data.items = items;
        input.active_player.data.stats = Some(PlayerStats {
            ability_power: 1000.0,
            ..PlayerStats::default()
        });

        let q = Ability(AbilityId::Q(AbilityName::Void));
        let output = calculator_with_combo(input, &[Ability(w), Attack, q]).unwrap();
        output.damages.combo(0).unwrap().steps[2]
    };

    stacked(&[(steps(&[]), steps(&[ItemId::SpearOfShojin]))], &[0]);
}

/// The exception holds the stacks before the combo, which adds its own up to 4
#[test]
fn the_exception_of_spear_of_shojin_holds_its_stacks() {
    let w = AbilityId::W(AbilityName::Void);
    let index = ChampionId::Riven.index_of_ability(w).unwrap();
    let damages = |items, exceptions: &[ValueException]| {
        let mut input = game(ChampionId::Riven, exceptions, &[]);
        input.active_player.data.items = items;
        input.active_player.data.stats = Some(PlayerStats {
            attack_damage: 1000.0,
            ..PlayerStats::default()
        });

        let output = calculator_with_combo(input, &[ComboStep::Ability(w); 3]).unwrap();
        let mut damages = vec![output.damages.row(0).abilities[index]];
        damages.extend(output.damages.combo(0).unwrap().steps);
        damages
    };
    let compare = |exceptions: &[ValueException]| {
        damages(&[], &[])
            .into_iter()
            .zip(damages(&[ItemId::SpearOfShojin], exceptions))
            .collect::<Vec<_>>()
    };
    let stacks = |stacks| compare(&[ValueException::pack_item_id(ItemId::SpearOfShojin, stacks)]);

    // The row, then each step
    stacked(&compare(&[]), &[0, 0, 1, 2]);
    stacked(&stacks(0), &[0, 0, 1, 2]);
    stacked(&stacks(2), &[2, 2, 3, 4]);
    stacked(&stacks(4), &[4, 4, 4, 4]);
    stacked(&stacks(100), &[4, 4, 4, 4]);
}

/// 2% for each second in combat, up to 8%
#[test]
fn the_exception_of_riftmaker_holds_its_seconds_in_combat() {
    for (seconds, expected) in [(0, 1.0), (1, 1.02), (3, 1.06), (4, 1.08), (60, 1.08)] {
        let exceptions = [ValueException::pack_item_id(ItemId::Riftmaker, seconds)];
        let output = calculator(game(MELEE, &exceptions, &[]));

        for r in [0, 1] {
            close(increase(&output.damages, r), [expected; 3], "seconds");
        }
    }

    // Owning it is not enough
    let mut input = game(MELEE, &[], &[]);
    input.active_player.data.items = &[ItemId::Riftmaker];
    close(increase(&calculator(input).damages, 0), [1.0; 3], "owned");
}

/// Confirmed in game: with no stacks, the first attack that applies on-hit effects twice
/// is the seventh, then every third. Each stack at the start brings the first one closer
#[test]
fn guinsoos_rageblade_needs_stacks_to_repeat_onhit_effects() {
    use math::calculator::calculator_with_combo;

    const COMBO: [ComboStep; 16] = [ComboStep::Attack; 16];

    let evaluate = |stacks| {
        let exceptions = [ValueException::pack_item_id(
            ItemId::GuinsoosRageblade,
            stacks,
        )];
        let enemies = [InputMinData {
            stats: Some(EnemyStats {
                armor: 0.0,
                magic_resist: 0.0,
                current_health: 1e6,
                max_health: 1e6,
            }),
            champion_id: ChampionId::Garen,
            ..Default::default()
        }];
        let input = InputGame {
            active_player: InputActivePlayer {
                data: InputMinData {
                    champion_id: ChampionId::Ashe,
                    items: &[ItemId::GuinsoosRageblade],
                    item_exceptions: &exceptions,
                    ..Default::default()
                },
                ..Default::default()
            },
            enemy_players: &enemies,
            ..Default::default()
        };
        let out = calculator_with_combo(input, &COMBO).unwrap();
        let steps = out.damages.combo(0).unwrap().steps.to_vec();
        let doubled = (1..=COMBO.len())
            .filter(|n| steps[n - 1] > steps[0] + 10)
            .collect::<Vec<_>>();

        (doubled, out.current_player.current_stats.attack_speed)
    };

    let (doubled, attack_speed) = evaluate(0);
    let ratio = ChampionId::Ashe
        .stats_on(GameMap::SummonersRift)
        .attack_speed_ratio;

    assert_eq!(doubled, [7, 10, 13, 16]);

    for (stacks, doubled) in [
        (1, &[6, 9, 12, 15][..]),
        (3, &[4, 7, 10, 13, 16][..]),
        (4, &[3, 6, 9, 12, 15][..]),
        (9, &[3, 6, 9, 12, 15][..]),
    ] {
        let (repeats, faster) = evaluate(stacks);

        assert_eq!(repeats, doubled, "{stacks} stacks");
        // 8% attack speed for each, up to 4
        let bonus = 0.08 * stacks.min(4) as f32 * ratio;
        assert!((faster - attack_speed - bonus).abs() < 1e-3);
    }

    assert!(ItemId::exceptions(true).contains_const(ItemId::GuinsoosRageblade as _));
}
