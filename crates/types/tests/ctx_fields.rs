//! [`CtxFields`] builds a [`Ctx`] from plain values, and its serde form needs only
//! the fields a formula reads

use types::{AdaptiveType, Ctx, CtxFields, CtxFlags, TargetKind};

#[test]
fn default_is_level_one_with_base_crit_damage() {
    let ctx = Ctx::DEFAULT;

    assert_eq!(ctx, CtxFields::DEFAULT.build());
    assert_eq!(CtxFields::default(), CtxFields::DEFAULT);
    // Rows of a table start zeroed, and read as `Ctx::default()`
    assert_eq!(Ctx::default().level, 0.0);
    assert_eq!(ctx.level, 1.0);
    assert_eq!(ctx.crit_damage(), 175.0);
    assert_eq!(ctx.ability_power, 0.0);
    assert_eq!(ctx.multipliers.physical, 1.0);
    assert_eq!(ctx.multipliers.magic, 1.0);
}

#[test]
fn build_packs_fields_and_derives_multipliers() {
    let ctx = CtxFields {
        q_level: 3,
        r_level: 2,
        crit_chance: 25.0,
        enemy_armor: 100.0,
        adaptive_type: AdaptiveType::Magic,
        infinity_edge: true,
        steelcaps: true,
        target_kind: TargetKind::Minion,
        ..CtxFields::DEFAULT
    }
    .build();

    assert_eq!(ctx.q_level(), 3.0);
    assert_eq!(ctx.r_level(), 2.0);
    assert_eq!(ctx.crit_chance(), 25.0);
    assert!((ctx.multipliers.physical - 0.5).abs() < 1e-6);
    assert_eq!(ctx.multipliers.magic, 1.0);
    assert!(ctx.flags.contains(CtxFlags::MAGIC_ADAPTIVE));
    assert!(ctx.flags.contains(CtxFlags::INFINITY_EDGE));
    assert!(ctx.flags.contains(CtxFlags::STEELCAPS));
    assert!(!ctx.flags.contains(CtxFlags::RANDUIN));
    assert_eq!(ctx.flags.target_kind(), TargetKind::Minion);
    assert_eq!(Ctx::DEFAULT.flags.target_kind(), TargetKind::Champion);
}

#[test]
fn missing_serde_fields_take_their_defaults() {
    let fields: CtxFields =
        serde_json::from_str(r#"{ "ability_power": 300, "q_level": 5 }"#).unwrap();

    assert_eq!(
        fields,
        CtxFields {
            ability_power: 300.0,
            q_level: 5,
            ..CtxFields::DEFAULT
        }
    );
}

#[test]
fn every_variable_maps_to_fields_that_exist() {
    use strum::VariantArray;
    use types::CtxVar;

    let json = serde_json::to_value(CtxFields::DEFAULT).unwrap();
    let keys = json.as_object().unwrap();
    // Their defaults are a valid context, so a formula reading them needs nothing
    let none = [
        CtxVar::AdaptiveDamage,
        CtxVar::PhysicalMultiplier,
        CtxVar::MagicMultiplier,
        CtxVar::TrueMultiplier,
        CtxVar::SteelcapsEffect,
        CtxVar::RanduinEffect,
        CtxVar::RocksolidEffect,
        CtxVar::InfinityEdge,
        CtxVar::LifeSteal,
        CtxVar::Unknown,
    ];

    for var in CtxVar::VARIANTS {
        let fields = var.fields();

        assert_eq!(fields.is_empty(), none.contains(var), "{var:?}");
        for field in fields {
            assert!(
                keys.contains_key(*field),
                "{var:?} maps to {field}, not a field"
            );
        }
    }

    assert_eq!(CtxVar::AbilityPower.fields(), ["ability_power"]);
    assert_eq!(CtxVar::CritChance.fields(), ["crit_chance"]);
    assert_eq!(CtxVar::BonusAd.fields(), ["attack_damage", "base_ad"]);
}
