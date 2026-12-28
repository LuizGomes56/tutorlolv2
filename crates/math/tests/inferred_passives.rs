//! Stats that passives give, inferred when the calculator receives none, and the stacks
//! estimated for the enemies of a live game. Values are written by hand, from the wiki

#![cfg(feature = "engine")]

use core::num::NonZeroU8;
use math::{
    ChampionId, ItemId, RuneId, calculator::calculator, model::*, realtime::realtime, riot::*,
};
use strum::VariantArray;
use types::{AbilityLevels, GameMap, StatName};

const MAX_LEVEL: NonZeroU8 = NonZeroU8::new(18).unwrap();

#[track_caller]
fn close(actual: f32, expected: f32) {
    assert!((actual - expected).abs() < 0.02, "{actual} != {expected}");
}

fn game(champion_id: ChampionId, items: &'static [ItemId], stacks: u32) -> InputGame<'static> {
    InputGame {
        active_player: InputActivePlayer {
            abilities: AbilityLevels {
                q: 5,
                w: 5,
                e: 5,
                r: 3,
            },
            data: InputMinData {
                champion_id,
                level: MAX_LEVEL,
                items,
                stacks,
                ..Default::default()
            },
            ..Default::default()
        },
        ..Default::default()
    }
}

fn stats(game: InputGame<'_>) -> PlayerStats {
    calculator(game).current_player.current_stats
}

fn infer(champion_id: ChampionId, items: &'static [ItemId], stacks: u32) -> PlayerStats {
    stats(game(champion_id, items, stacks))
}

fn stat(item: ItemId, name: StatName) -> f32 {
    item.stats()
        .iter()
        .find(|(stat, _)| *stat == name)
        .map(|&(_, value)| value as f32)
        .unwrap()
}

/// An ability power and an armor for each soul
#[test]
fn thresh_gains_stats_from_souls() {
    let none = infer(ChampionId::Thresh, &[], 0);
    let souls = infer(ChampionId::Thresh, &[], 80);

    close(souls.ability_power - none.ability_power, 80.0);
    close(souls.armor - none.armor, 80.0);
}

/// 0.75 attack damage for each stack, and 10% critical strike chance for every 20
#[test]
fn senna_gains_stats_from_mist() {
    let none = infer(ChampionId::Senna, &[], 0);

    for (mist, attack_damage, crit_chance) in [(19, 14.25, 0.0), (45, 33.75, 20.0)] {
        let stats = infer(ChampionId::Senna, &[], mist);

        close(stats.attack_damage - none.attack_damage, attack_damage);
        close(stats.crit_chance, crit_chance);
    }

    close(infer(ChampionId::Senna, &[], 400).crit_chance, 100.0);
}

/// 15% at 120 splinters, added to the 30% of Rabadon's Deathcap
#[test]
fn syndra_amplifies_ability_power_at_maximum_splinters() {
    use ItemId::{NeedlesslyLargeRod as Rod, RabadonsDeathcap as Rabadon};

    let rod = stat(Rod, StatName::AbilityPower);
    let both = rod + stat(Rabadon, StatName::AbilityPower);
    let power = |items, splinters| infer(ChampionId::Syndra, items, splinters).ability_power;

    close(power(&[Rod], 119), rod);
    close(power(&[Rod], 120), rod * 1.15);
    close(power(&[Rod, Rabadon], 119), both * 1.3);
    close(power(&[Rod, Rabadon], 120), both * 1.45);
}

/// The items after Rabadon's Deathcap in the build are amplified too
#[test]
fn amplified_ability_power_does_not_depend_on_the_order_of_items() {
    use ItemId::{RabadonsDeathcap as Rabadon, SeraphsEmbrace as Seraph};

    let first = infer(ChampionId::Syndra, &[Rabadon, Seraph], 0);
    let last = infer(ChampionId::Syndra, &[Seraph, Rabadon], 0);

    close(first.ability_power, last.ability_power);
}

/// 4 to 44% of his attack damage by level, 0.35% more for each 1% critical strike
/// chance and 0.3% for each 1% bonus attack speed, added to the bonus of Fire dragons
#[test]
fn jhin_gains_attack_damage_from_other_stats() {
    use ItemId::{CloakOfAgility as Cloak, Dagger};

    let ratio = |items, level, ally_fire_dragons| {
        let level = NonZeroU8::new(level).unwrap();
        let mut input = game(ChampionId::Jhin, items, 0);
        input.active_player.data.level = level;
        input.dragons.ally_fire_dragons = ally_fire_dragons;

        stats(input).attack_damage / ChampionId::Jhin.base_stats(level, false).attack_damage
    };
    let crit = 0.0035 * stat(Cloak, StatName::CritChance);
    let speed = 0.003 * stat(Dagger, StatName::AttackSpeed);
    let fire = formulas::fire_dragon_mult(2) - 1.0;

    close(ratio(&[], 1, 0), 1.04);
    close(ratio(&[], 9, 0), 1.12);
    close(ratio(&[], 11, 0), 1.16);
    close(ratio(&[], 18, 0), 1.44);
    close(ratio(&[], 18, 2), 1.44 + fire);
    close(ratio(&[Cloak, Dagger], 18, 0), 1.44 + crit + speed);
}

/// An attack damage for every 14 bonus health, which he doesn't gain
#[test]
fn pyke_turns_bonus_health_into_attack_damage() {
    let belt = stat(ItemId::GiantsBelt, StatName::Health);
    let base = ChampionId::Pyke.base_stats(MAX_LEVEL, false);
    let stats = infer(ChampionId::Pyke, &[ItemId::GiantsBelt], 0);

    close(stats.max_health, base.max_health);
    close(stats.current_health, base.max_health);
    close(stats.attack_damage, base.attack_damage + belt / 14.0);
}

/// 3.333% of his bonus health as ability power and 160% of his ability power as
/// health, neither of which counts for the other
#[test]
fn vladimir_shares_health_and_ability_power() {
    use ItemId::{GiantsBelt as Belt, NeedlesslyLargeRod as Rod, RabadonsDeathcap as Rabadon};

    let base = ChampionId::Vladimir.base_stats(MAX_LEVEL, false).max_health;
    let belt = stat(Belt, StatName::Health);
    let rod = stat(Rod, StatName::AbilityPower);
    let from_belt = 0.03333 * belt;

    let stats = infer(ChampionId::Vladimir, &[Belt, Rod], 0);

    close(stats.ability_power, rod + from_belt);
    close(stats.max_health, base + belt + 1.6 * rod);
    close(stats.current_health, stats.max_health);

    // Rabadon's Deathcap raises the ability power from health, and that part gives health
    let both = rod + stat(Rabadon, StatName::AbilityPower);
    let stats = infer(ChampionId::Vladimir, &[Belt, Rod, Rabadon], 0);

    close(stats.ability_power, (both + from_belt) * 1.3);
    close(
        stats.max_health,
        base + belt + 1.6 * (both * 1.3 + from_belt * 0.3),
    );
}

/// Riftmaker counts the health that his ability power gives, which gives ability power
/// again, and Fire dragons raise both
#[test]
fn vladimir_repeats_the_ability_power_of_riftmaker() {
    let base = ChampionId::Vladimir.base_stats(MAX_LEVEL, false).max_health;
    let health = stat(ItemId::Riftmaker, StatName::Health);
    let power = stat(ItemId::Riftmaker, StatName::AbilityPower);
    let mut input = game(ChampionId::Vladimir, &[ItemId::Riftmaker], 0);
    input.dragons.ally_fire_dragons = 2;

    let fire = formulas::fire_dragon_mult(2);
    let stats = stats(input);
    let bonus_health = stats.max_health - base;
    let pact = 0.03333 * health;

    close(
        stats.ability_power,
        (power + pact + 0.02 * bonus_health) * fire,
    );
    close(bonus_health, health + 1.6 * (stats.ability_power - pact));
}

/// Seraph's Embrace counts the mana that his ability power gives, too
#[test]
fn ryze_repeats_the_ability_power_of_mana() {
    let base = ChampionId::Ryze.base_stats(MAX_LEVEL, false).max_mana;
    let mana = base + stat(ItemId::SeraphsEmbrace, StatName::Mana);
    let power = stat(ItemId::SeraphsEmbrace, StatName::AbilityPower);
    let stats = infer(ChampionId::Ryze, &[ItemId::SeraphsEmbrace], 0);

    close(stats.max_mana, mana * (1.0 + 0.001 * stats.ability_power));
    close(stats.ability_power, power + 0.02 * (stats.max_mana - base));
    close(stats.current_mana, stats.max_mana);
}

/// 10% of his maximum mana for each 100 ability power
#[test]
fn ryze_gains_mana_from_ability_power() {
    let base = ChampionId::Ryze.base_stats(MAX_LEVEL, false).max_mana;
    let rod = stat(ItemId::NeedlesslyLargeRod, StatName::AbilityPower);
    let stats = infer(ChampionId::Ryze, &[ItemId::NeedlesslyLargeRod], 0);

    close(stats.max_mana, base * (1.0 + 0.1 * rod / 100.0));
    close(stats.current_mana, stats.max_mana);
}

/// Up to 80 attack damage by missing health, at 90% of it, and half a percent of
/// critical strike chance for each Fury
#[test]
fn tryndamere_gains_stats_from_missing_health_and_fury() {
    let base = ChampionId::Tryndamere.base_stats(MAX_LEVEL, false);
    let bonus = |health: f32, q| {
        let mut input = game(ChampionId::Tryndamere, &[], 0);
        input.active_player.abilities.q = q;
        input.active_player.current_health = health * base.max_health;
        stats(input).attack_damage - base.attack_damage
    };

    close(bonus(1.0, 5), 0.0);
    close(bonus(0.55, 5), 40.0);
    close(bonus(0.1, 5), 80.0);
    close(bonus(0.01, 5), 80.0);
    close(bonus(0.1, 1), 20.0);
    close(bonus(0.1, 0), 0.0);

    for (fury, crit_chance) in [(0, 0.0), (50, 25.0), (100, 50.0), (300, 50.0)] {
        close(
            infer(ChampionId::Tryndamere, &[], fury).crit_chance,
            crit_chance,
        );
    }
}

/// 8 adaptive force with 5 kinds of stats from items, and 20 with 10
#[test]
fn jack_of_all_trades_counts_the_stats_of_items() {
    let force = |items| {
        let power = |runes| {
            let mut input = game(ChampionId::Lux, items, 0);
            input.active_player.runes = runes;
            stats(input).ability_power
        };

        power(&[RuneId::JackOfAllTrades]) - power(&[])
    };

    const FOUR: &[ItemId] = &[
        ItemId::AmplifyingTome,
        ItemId::RubyCrystal,
        ItemId::SapphireCrystal,
        ItemId::ClothArmor,
    ];
    const FIVE: &[ItemId] = &[
        ItemId::AmplifyingTome,
        ItemId::RubyCrystal,
        ItemId::SapphireCrystal,
        ItemId::ClothArmor,
        ItemId::NullMagicMantle,
    ];
    const TEN: &[ItemId] = &[
        ItemId::AmplifyingTome,
        ItemId::RubyCrystal,
        ItemId::SapphireCrystal,
        ItemId::ClothArmor,
        ItemId::NullMagicMantle,
        ItemId::Dagger,
        ItemId::CloakOfAgility,
        ItemId::Boots,
        ItemId::GlowingMote,
        ItemId::RejuvenationBead,
    ];

    for items in [FOUR, FIVE, TEN] {
        assert!(items.iter().all(|item| item.stats().len() == 1));
    }

    close(force(&[]), 0.0);
    close(force(FOUR), 0.0);
    // A second item with the same stat doesn't count
    close(
        force(&[
            ItemId::AmplifyingTome,
            ItemId::AmplifyingTome,
            ItemId::RubyCrystal,
            ItemId::SapphireCrystal,
            ItemId::ClothArmor,
        ]),
        0.0,
    );
    close(force(FIVE), 8.0);
    close(force(TEN), 20.0);
}

/// Supplied stats already include every passive
#[test]
fn supplied_stats_are_unchanged() {
    for champion_id in [
        ChampionId::Thresh,
        ChampionId::Senna,
        ChampionId::Syndra,
        ChampionId::Jhin,
        ChampionId::Pyke,
        ChampionId::Vladimir,
        ChampionId::Ryze,
        ChampionId::Tryndamere,
    ] {
        let supplied = PlayerStats {
            attack_damage: 100.0,
            ability_power: 100.0,
            max_health: 5000.0,
            current_health: 1000.0,
            max_mana: 1000.0,
            ..PlayerStats::default()
        };
        let mut input = game(champion_id, &[ItemId::GiantsBelt], 200);
        input.active_player.data.stats = Some(supplied);

        assert_eq!(stats(input), supplied, "{champion_id:?}");
    }
}

/// Current stats of an enemy that the calculator infers
fn enemy(champion_id: ChampionId, items: &[ItemId], stacks: u32) -> EnemyStats {
    let enemies = [InputMinData {
        champion_id,
        level: MAX_LEVEL,
        items,
        stacks,
        ..Default::default()
    }];
    let mut input: InputGame<'_> = game(ChampionId::Garen, &[], 0);
    input.enemy_players = &enemies;

    calculator(input).enemies[0].current_stats
}

#[test]
fn passives_of_enemies_count_too() {
    use ItemId::{GiantsBelt as Belt, NeedlesslyLargeRod as Rod, RabadonsDeathcap as Rabadon};

    let thresh = |souls| enemy(ChampionId::Thresh, &[], souls).armor;
    close(thresh(80) - thresh(0), 80.0);

    let base = ChampionId::Pyke.base_stats(MAX_LEVEL, false).max_health;
    close(enemy(ChampionId::Pyke, &[Belt], 0).max_health, base);

    let base = ChampionId::Vladimir.base_stats(MAX_LEVEL, false).max_health;
    let rod = stat(Rod, StatName::AbilityPower);
    let both = rod + stat(Rabadon, StatName::AbilityPower);
    let vladimir = |items: &[ItemId]| enemy(ChampionId::Vladimir, items, 0).max_health - base;

    close(vladimir(&[Rod]), 1.6 * rod);
    close(vladimir(&[Rabadon, Rod]), 1.6 * 1.3 * both);
}

/// The scoreboard of a live game says how many units Sion and Swain killed, at least.
/// The stacks of the others come from the time, as the player's
#[test]
fn stacks_of_live_enemies_are_estimated() {
    let health = |champion: &'static str, scores: Option<RiotScoreboard>, game_time| {
        let player = |name, id, team| RiotAllPlayers::new(name, id, team, MAX_LEVEL);
        let mut enemy = player(champion, "enemy", "CHAOS");
        enemy.scores = scores.unwrap_or_default();

        let input = RiotRealtime::new(
            RiotActivePlayer::new(
                "self",
                MAX_LEVEL,
                RiotAbilities::default(),
                RiotChampionStats::default(),
            ),
            Box::new([player("Garen", "self", "ORDER"), enemy]),
            RiotRealtimeGameData::new(game_time, 11),
        );

        realtime(&input).unwrap().enemies[0].current_stats
    };
    let scores = Some(RiotScoreboard::new(4, 9, 6, 200));
    let gained = |champion, scores| {
        health(champion, scores, 1800.0).max_health - health(champion, None, 0.0).max_health
    };

    // 4 health for each minion and 15 for each kill or assist
    close(gained("Sion", scores), 4.0 * 200.0 + 15.0 * 10.0);
    // 15 health for each fragment
    close(gained("Swain", scores), 15.0 * 10.0);
    // 12 stacks at 30 minutes, of 160 health
    close(gained("Chogath", scores), 12.0 * 160.0);
    close(gained("Garen", scores), 0.0);

    let armor = |game_time| health("Thresh", scores, game_time).armor;
    close(armor(1800.0) - armor(0.0), 150.0);
}

/// Mode-specific stats are read on their own map
#[test]
fn enemy_vladimir_reads_the_stats_of_the_map() {
    let on = |game_map| {
        let enemies = [InputMinData {
            champion_id: ChampionId::Vladimir,
            level: MAX_LEVEL,
            items: &[ItemId::NeedlesslyLargeRod],
            ..Default::default()
        }];
        let mut input: InputGame<'_> = game(ChampionId::Garen, &[], 0);
        input.enemy_players = &enemies;
        input.game_map = game_map;

        let with = calculator(input).enemies[0].current_stats.max_health;
        let mut bare = enemies;
        bare[0].items = &[];
        input.enemy_players = &bare;
        with - calculator(input).enemies[0].current_stats.max_health
    };
    let power = |game_map| {
        ItemId::NeedlesslyLargeRod
            .stats_on(game_map)
            .iter()
            .find(|(name, _)| *name == StatName::AbilityPower)
            .map_or(0.0, |&(_, value)| value as f32)
    };

    for game_map in [GameMap::SummonersRift, GameMap::Aram, GameMap::Arena] {
        close(on(game_map), 1.6 * power(game_map));
    }
}

/// Life steal, omnivamp, and heal and shield power add up from the items
#[test]
fn healing_stats_come_from_items() {
    let total = |name| {
        let mut total = 0.0;
        for &item in ItemId::VARIANTS {
            total += item
                .stats()
                .iter()
                .filter(|(stat, _)| *stat == name)
                .map(|&(_, value)| value as f32)
                .sum::<f32>();
        }
        total
    };
    let stats = infer(ChampionId::Garen, ItemId::VARIANTS, 0);

    for (actual, name) in [
        (stats.life_steal, StatName::LifeSteal),
        (stats.omnivamp, StatName::Omnivamp),
        (stats.heal_shield_power, StatName::HealAndShieldPower),
    ] {
        assert!(actual > 0.0);
        close(actual, total(name));
    }

    // A simulated purchase adds them too
    let item = ItemId::Bloodthirster;
    let bought =
        PlayerStats::default().with_item_stats(item, Dragons::default(), GameMap::SummonersRift);

    close(bought.life_steal, stat(item, StatName::LifeSteal));
}
