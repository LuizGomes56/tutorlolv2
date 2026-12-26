use strum::IntoEnumIterator;
use types::{
    AdaptiveType, Ctx, CtxAttacker, CtxFlags, CtxTarget, CtxVar, GameMap, MapMode, ResistValue,
    TargetGroup, TargetKind,
};

#[test]
fn ctx_fits_in_two_cache_lines() {
    assert_eq!(size_of::<Ctx>(), 128);
    // Output tables store these parts instead of a context per row
    assert_eq!(size_of::<CtxAttacker>(), 96);
    assert_eq!(size_of::<CtxTarget>(), 24);
}

#[test]
fn flags_select_the_protections_and_the_adaptive_multiplier() {
    let ctx = Ctx {
        armor_penetration_percent: types::Percent::new(150.0),
        enemy_armor: 100.0,
        enemy_magic_resist: 50.0,
        flags: CtxFlags::target(true, false, true, TargetKind::Champion)
            .union(CtxFlags::attacker(AdaptiveType::Magic, false)),
        ..Default::default()
    };

    assert_eq!(ctx.steelcaps_effect(), Ctx::STEEL_CAPS_PROTECTION);
    assert_eq!(ctx.randuin_effect(), 1.0);
    assert_eq!(ctx.rocksolid_effect(), Ctx::ROCKSOLID_PROTECTION);
    // Percent penetration is clamped to 100, so all the armor is ignored
    assert_eq!(ctx.physical_resist(), 1.0);
    assert_eq!(ctx.magic_resist(), 100.0 / 150.0);
    assert_eq!(ctx.adaptive_damage(), ctx.magic_multiplier());
    assert_eq!(ctx.life_steal(), 0.0);
}

#[test]
fn penetration_stops_at_zero_resist() {
    // 30 flat penetration against 10 armor leaves 0 armor, never a bonus
    for target_kind in [TargetKind::Champion, TargetKind::Monster] {
        let resist = Ctx {
            armor_penetration_flat: 30.0,
            enemy_armor: 10.0,
            flags: CtxFlags::target(false, false, false, target_kind),
            ..Default::default()
        }
        .physical_resist();

        assert_eq!(resist, 1.0);
    }
}

#[test]
fn negative_resists_only_count_for_minions_and_monsters() {
    // A super minion's -30 magic resist amplifies the damage, penetration aside
    let resist = |target_kind| {
        Ctx {
            magic_penetration_flat: 18.0,
            enemy_magic_resist: -30.0,
            flags: CtxFlags::target(false, false, false, target_kind),
            ..Default::default()
        }
        .magic_resist()
    };

    assert_eq!(resist(TargetKind::Champion), 1.0);

    for target_kind in [
        TargetKind::Minion,
        TargetKind::Monster,
        TargetKind::EpicMonster,
    ] {
        assert_eq!(resist(target_kind), 2.0 - 100.0 / 130.0);
    }
}

#[test]
fn negative_resist_multiplier_is_continuous_at_zero() {
    assert_eq!(ResistValue::modifier_of(0.0), 1.0);
    assert_eq!(ResistValue::modifier_of(-0.0), 1.0);
    assert!(ResistValue::modifier_of(-1000.0) < 2.0);
    assert_eq!(ResistValue::new(0.0, 100.0, 0.0, true).modifier, 1.0);
}

#[test]
fn attacker_and_target_parts_rebuild_the_context() {
    let ctx = Ctx {
        ability_power: 100.0,
        attack_damage: 200.0,
        base_ad: 60.0,
        current_health: 900.0,
        max_health: 1200.0,
        armor_penetration_flat: 18.0,
        level: 11.0,
        stacks: 3.0,
        enemy_armor: 80.0,
        enemy_magic_resist: 40.0,
        enemy_current_health: 700.0,
        enemy_max_health: 2000.0,
        ability_levels: types::AbilityLevels {
            q: 5,
            w: 1,
            e: 3,
            r: 2,
        },
        flags: CtxFlags::target(true, true, false, TargetKind::EpicMonster)
            .union(CtxFlags::attacker(AdaptiveType::Magic, false)),
        ..Default::default()
    };
    let rebuilt = Ctx::new(&ctx.attacker(), &ctx.target());

    // Without a row's own multipliers, the resists alone
    assert_eq!(rebuilt.physical_multiplier(), ctx.physical_resist());
    assert_eq!(rebuilt.magic_multiplier(), ctx.magic_resist());

    let rebuilt = rebuilt.with_multipliers(ctx.multipliers);

    assert_eq!(rebuilt, ctx);
    for var in CtxVar::iter() {
        assert_eq!(
            rebuilt.get(var).to_bits(),
            ctx.get(var).to_bits(),
            "{var:?}"
        );
    }
    // Each part only keeps its own flags
    assert_eq!(
        ctx.attacker().flags,
        CtxFlags::attacker(AdaptiveType::Magic, false)
    );
    assert_eq!(
        ctx.target().flags,
        CtxFlags::target(true, true, false, TargetKind::EpicMonster)
    );
}

#[test]
fn the_map_comes_with_the_attacker() {
    let attacker = CtxAttacker {
        map: GameMap::AramMayhem.mode(),
        ..Default::default()
    };
    let ctx = Ctx::new(&attacker, &CtxTarget::default());

    assert_eq!(ctx.map, MapMode::Aram);
    assert_eq!(ctx.attacker().map, MapMode::Aram);
    assert_eq!(GameMap::SummonersRift.mode(), MapMode::Default);
    assert_eq!(GameMap::Unknown.mode(), MapMode::Default);
}

#[test]
fn a_zeroed_context_has_no_map_changes() {
    // Output tables start zeroed, and their rows must read as the default context
    let zeroed = unsafe { core::mem::zeroed::<Ctx>() };

    assert_eq!(zeroed.map, MapMode::Default);
    // Multipliers are written with every row, see `DamageMultipliers`
    assert_eq!(zeroed.with_multipliers(Default::default()), Ctx::default());
}

#[test]
fn flags_keep_the_kind_of_target_beside_the_others() {
    for target_kind in TargetKind::iter() {
        for owned in [false, true] {
            let flags = CtxFlags::target(owned, owned, owned, target_kind);

            assert_eq!(flags.target_kind(), target_kind);
            assert_eq!(flags.contains(CtxFlags::STEELCAPS), owned);
            assert_eq!(flags.contains(CtxFlags::ROCKSOLID), owned);
            assert_eq!(flags.intersection(CtxFlags::TARGET), flags);
            assert_eq!(flags.intersection(CtxFlags::ATTACKER), CtxFlags::default());
        }
    }
}

#[test]
fn caps_only_limit_their_targets() {
    let caps = |target_kind| {
        let ctx = Ctx {
            flags: CtxFlags::target(false, false, false, target_kind),
            ..Default::default()
        };

        [ctx.non_champion_cap(100.0), ctx.monster_cap(20.0)]
    };

    assert_eq!(caps(TargetKind::Champion), [f32::INFINITY; 2]);
    assert_eq!(caps(TargetKind::Minion), [100.0, f32::INFINITY]);
    assert_eq!(caps(TargetKind::Monster), [100.0, 20.0]);
    assert_eq!(caps(TargetKind::EpicMonster), [100.0, 20.0]);
}

#[test]
fn target_groups_are_named_after_the_methods_of_the_context() {
    for targets in TargetGroup::iter() {
        assert_eq!(TargetGroup::from_cap(targets.cap_method()), Some(targets));
        assert_eq!(
            TargetGroup::from_against(targets.against_method()),
            Some(targets)
        );
    }

    assert_eq!(TargetGroup::from_cap("level"), None);
    assert_eq!(TargetGroup::from_against("monster_cap"), None);
}

#[test]
fn values_against_a_group_replace_the_other_one() {
    let values = |target_kind| {
        let ctx = Ctx {
            flags: CtxFlags::target(false, false, false, target_kind),
            ..Default::default()
        };

        [
            ctx.against_non_champions(1.0, 0.0),
            ctx.against_minions(1.0, 0.0),
            ctx.against_monsters(1.0, 0.0),
            ctx.against_non_epic_monsters(1.0, 0.0),
            ctx.against_epic_monsters(1.0, 0.0),
            ctx.against_minions_and_non_epics(1.0, 0.0),
        ]
    };

    assert_eq!(values(TargetKind::Champion), [0.0; 6]);
    assert_eq!(values(TargetKind::Minion), [1.0, 1.0, 0.0, 0.0, 0.0, 1.0]);
    assert_eq!(values(TargetKind::Monster), [1.0, 0.0, 1.0, 1.0, 0.0, 1.0]);
    assert_eq!(
        values(TargetKind::EpicMonster),
        [1.0, 0.0, 1.0, 0.0, 1.0, 0.0]
    );
}
