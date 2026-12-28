#![cfg(feature = "engine")]

use core::num::NonZeroU8;
use math::{AttackType, ChampionId, GameMap, L_MSTR, Monster, calculator::EnemyMap, model::*};
use strum::EnumCount;
use strum::VariantArray;

#[test]
fn calculator_batch_matches_legacy_enemy_and_monster_rows() {
    let level = NonZeroU8::new(18).unwrap();
    let enemy_players = [InputMinData {
        stats: Some(EnemyStats {
            armor: 125.0,
            magic_resist: 85.0,
            max_health: 2500.0,
            current_health: 1200.0,
        }),
        items: &[],
        item_exceptions: &[],
        stacks: 0,
        level,
        champion_id: ChampionId::Ornn,
        is_mega_gnar: false,
    }];

    for index in 0..ChampionId::COUNT {
        let champion_id = ChampionId::from_repr(index as _).unwrap();
        let champion = champion_id.data();
        let base_stats = champion_id.base_stats(level, false);
        let self_state = SelfState {
            bonus_attack_speed_ratio: types::AttackSpeedRatio::new(0.0),
            level,
            stacks: 150.0,
            bonus_move_speed: 0.0,
            ability_levels: AbilityLevels {
                q: 5,
                w: 5,
                e: 5,
                r: 3,
            },
            current_stats: PlayerStats {
                max_health: 3000.0,
                current_health: 1700.0,
                max_mana: 1500.0,
                attack_damage: 200.0,
                ability_power: 180.0,
                ..PlayerStats::default()
            },
            base_stats,
            adaptive_type: champion.adaptive_type,
            infinity_edge: false,
        };
        let eval_data = DamageEvalData {
            abilities: StaticDamageKind {
                metadata: champion.metadata,
                closures: champion.closures,
            },
            items: DamageKind::items(&math::bitset::BitSet::EMPTY, AttackType::Melee),
            runes: DamageKind::runes(&math::bitset::BitSet::EMPTY, AttackType::Melee),
            rune_stacks: RuneStacks::NONE,
            dragons: Dragons::default(),
            buffs: Box::default(),
            basic_attack: champion.basic_attack,
        };
        let modifiers = Modifiers::default();
        // Flat penetration exercises the monsters' negative-resistance path.
        let shred = ResistShred {
            armor_penetration_flat: 100.0,
            magic_penetration_flat: 100.0,
            ..ResistShred::default()
        };
        let layout = DamageLayout::new(&eval_data, false);
        let mut legacy = DamageTable::zeroed(layout, enemy_players.len() + L_MSTR, 1);
        let mut batched = legacy.clone();
        // The enemies' rows come first, and a table is filled in order
        let legacy_enemies = legacy.calculator_enemies(
            &enemy_players,
            &self_state,
            &eval_data,
            modifiers,
            shred,
            2,
            EnemyMap::default(),
        );
        let batch_enemies = batched.calculator_enemies_with(
            &enemy_players,
            &self_state,
            &eval_data,
            modifiers,
            shred,
            2,
            EnemyMap::default(),
            |damages, r, ctx, data, _, modifiers| {
                damages.fill_batch(r, ctx, data, modifiers, champion.ability_batch);
            },
        );
        let monster_level = 10;
        for (i, &monster) in Monster::VARIANTS.iter().enumerate() {
            let full_state = EnemyState {
                base_stats: monster.stats(monster_level),
                target_kind: monster.kind(),
                ..Default::default()
            }
            .full_state(shred);
            legacy.fill(
                enemy_players.len() + i,
                self_state.ctx(&full_state, GameMap::default()),
                &eval_data,
                modifiers.against(&full_state, self_state.adaptive_type),
            );
        }
        batched.fill_monster_damages(
            enemy_players.len(),
            &self_state,
            &eval_data,
            shred,
            modifiers,
            champion.ability_batch,
            GameMap::default(),
            monster_level,
        );
        assert_eq!(legacy_enemies, batch_enemies, "{champion_id:?}");
        assert_eq!(legacy, batched, "{champion_id:?}");
    }
}
