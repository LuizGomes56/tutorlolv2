//! Items whose damage the wiki caps against monsters apply the cap inside their
//! formula, before the resistances, on the rows of the monsters it names

#![cfg(feature = "engine")]

use core::num::NonZeroU8;
use math::{ChampionId, GameMap, ItemId, L_MSTR, Monster, calculator::calculator, model::*};
use strum::VariantArray;
use types::DamageType;

/// Monsters of the rows that count as minions: the lane units
const MINIONS: [Monster; 5] = [
    Monster::CasterMinion,
    Monster::MeleeMinion,
    Monster::SiegeMinion,
    Monster::SuperMinion,
    Monster::RiftHeraldMercenary,
];

/// A melee champion with `items` against a level 18 Garen with a lot of health
fn output(items: &'static [ItemId], game_map: GameMap) -> OutputGame {
    calculator(InputGame {
        active_player: InputActivePlayer {
            data: InputMinData {
                champion_id: ChampionId::Darius,
                items,
                level: NonZeroU8::new(18).unwrap(),
                ..Default::default()
            },
            ..Default::default()
        },
        enemy_players: &[InputMinData {
            champion_id: ChampionId::Garen,
            level: NonZeroU8::new(18).unwrap(),
            items: &[ItemId::WarmogsArmor, ItemId::Heartsteel],
            stats: None,
            item_exceptions: &[],
            stacks: 0,
            is_mega_gnar: false,
        }],
        combo: &[ComboStep::Attack; 2],
        game_map,
        monsters: true,
        ..Default::default()
    })
}

/// Asserts the minimum and maximum damages of `item_id` on every row, where
/// `expected` gives them before the resistances
fn assert_damages(
    item_id: ItemId,
    damage_type: DamageType,
    game_map: GameMap,
    expected: impl Fn(&math::Ctx, Option<Monster>) -> [f32; 2],
) {
    let output = output(Box::leak(Box::new([item_id])), game_map);

    for r in 0..=L_MSTR {
        // The enemy's row comes first
        let monster = r.checked_sub(1).map(|m| Monster::VARIANTS[m]);
        let ctx = output.damages.ctx(r);
        let modifier = output.damages.modifiers(r).damages.modifier(damage_type);
        let damages = output.damages.row(r).items;

        for (damage, expected) in damages.iter().zip(expected(&ctx, monster)) {
            assert!(
                (*damage as f32 - expected * modifier).abs() <= 1.0,
                "{item_id:?} against {monster:?}: {damage}, expected {expected} * {modifier}"
            );
        }
    }
}

fn is_minion(monster: Option<Monster>) -> bool {
    monster.is_some_and(|monster| MINIONS.contains(&monster))
}

/// `cap` on the rows it limits, and no limit on the others
fn cap(applies: bool, cap: f32) -> f32 {
    match applies {
        true => cap,
        false => f32::INFINITY,
    }
}

#[test]
fn blade_of_the_ruined_king_deals_at_most_100_to_minions_and_monsters() {
    for (game_map, ratio) in [
        (GameMap::SummonersRift, 0.09),
        // The mode changes the ratio and keeps the cap
        (GameMap::Aram, 0.12),
    ] {
        assert_damages(
            ItemId::BladeOfTheRuinedKing,
            DamageType::Physical,
            game_map,
            |ctx, monster| {
                let damage = ratio * ctx.enemy_current_health;
                [damage.min(cap(monster.is_some(), 100.0)), 0.0]
            },
        );
    }
}

#[test]
fn liandrys_torment_is_capped_per_tick_and_in_total_against_monsters_only() {
    assert_damages(
        ItemId::LiandrysTorment,
        DamageType::Magic,
        GameMap::SummonersRift,
        |ctx, monster| {
            let monster = monster.is_some() && !is_minion(monster);

            [
                (0.01 * ctx.enemy_max_health).min(cap(monster, 20.0)),
                (0.06 * ctx.enemy_max_health).min(cap(monster, 120.0)),
            ]
        },
    );
}

#[test]
fn zaz_zaks_realmspike_deals_at_most_300_to_monsters() {
    assert_damages(
        ItemId::ZazZaksRealmspike,
        DamageType::Magic,
        GameMap::SummonersRift,
        |ctx, monster| {
            let monster = monster.is_some() && !is_minion(monster);
            let damage = 10.0 + 0.15 * ctx.ability_power + 0.03 * ctx.enemy_max_health;

            [damage.min(cap(monster, 300.0)), 0.0]
        },
    );
}

#[test]
fn combos_apply_the_caps_of_the_items_they_trigger() {
    let output = output(&[ItemId::BladeOfTheRuinedKing], GameMap::SummonersRift);
    let baron = Monster::BaronNashor;
    let modifier = output
        .damages
        .modifiers(1 + baron as usize)
        .damages
        .modifier(DamageType::Physical);
    let attack = output.monster_view(baron).unwrap().attacks().basic_attack;
    let steps = output.monster_combo(baron).unwrap().row.steps;

    // Baron's 9% is above 1000 damage on both attacks
    for step in steps {
        let expected = attack as f32 + 100.0 * modifier;
        assert!(
            (*step as f32 - expected).abs() <= 2.0,
            "{step} != {expected}"
        );
    }
}
