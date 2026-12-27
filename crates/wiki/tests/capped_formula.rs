//! [`Formula::Capped`] limits a damage against some targets only, and
//! [`Formula::Against`] gives them another value
use types::{
    CtxVar::{EnemyMaxHealth, EnemyMissingHealthFlat, Level},
    MapMode,
    TargetGroup::{Monsters, NonChampions},
    TargetKind,
};
use wiki::wikitext::{Formula, Sample};

/// `ratio` of the enemy's maximum health
fn health(ratio: f64) -> Formula {
    Formula::Var(EnemyMaxHealth).scale(ratio)
}

#[test]
fn the_cap_is_evaluated_against_its_targets_only() {
    let monsters = health(0.01).capped(Monsters, Formula::Const(20.0));
    let non_champions = health(0.01).capped(NonChampions, Formula::Const(20.0));
    let sample = |health| Sample::new([(EnemyMaxHealth, health)]);
    let eval = |formula: &Formula, kind| formula.eval(&sample(5000.0).against(kind)).unwrap();

    assert_eq!(eval(&monsters, TargetKind::Champion), 50.0);
    assert_eq!(eval(&monsters, TargetKind::Minion), 50.0);
    assert_eq!(eval(&monsters, TargetKind::Monster), 20.0);
    assert_eq!(eval(&monsters, TargetKind::EpicMonster), 20.0);
    assert_eq!(eval(&non_champions, TargetKind::Champion), 50.0);
    assert_eq!(eval(&non_champions, TargetKind::Minion), 20.0);

    // Under the cap, the damage is its own
    let low = sample(1000.0).against(TargetKind::Monster);
    assert_eq!(monsters.eval(&low), Some(10.0));
}

#[test]
fn the_cap_is_written_as_a_method_of_the_context() {
    let capped = health(0.01).capped(Monsters, Formula::Var(Level).scale(5.0));
    let text = "(0.01 * ctx.enemy_max_health).min(ctx.monster_cap(5.0 * ctx.level))";

    assert_eq!(capped.to_string(), text);
    assert_eq!(capped.rust(), text);
    // As one operand of a sum
    assert_eq!(
        (Formula::Const(10.0) + capped).to_string(),
        format!("10.0 + ({text})")
    );
}

#[test]
fn modes_and_variables_reach_both_sides_of_the_cap() {
    let capped = health(0.01).with_map(MapMode::Aram, health(0.02)).capped(
        Monsters,
        Formula::Var(Level).with_map(MapMode::Arena, Formula::Const(7.0)),
    );

    assert_eq!(
        capped.modes().into_iter().collect::<Vec<_>>(),
        [MapMode::Aram, MapMode::Arena]
    );
    assert_eq!(
        capped.on(MapMode::Aram),
        health(0.02).capped(Monsters, Formula::Var(Level))
    );
    assert_eq!(
        capped
            .on(MapMode::Default)
            .replace_var(Level, &Formula::Const(3.0)),
        health(0.01).capped(Monsters, Formula::Const(3.0))
    );
    assert!(!capped.is_zero());
    assert!(health(0.0).capped(Monsters, Formula::Const(3.0)).is_zero());
}

#[test]
fn only_the_term_of_the_targets_health_is_capped() {
    let cap = || Formula::Const(300.0);
    let capped = |ratio| health(ratio).capped(Monsters, cap());
    let rest = || Formula::Const(20.0) + Formula::Var(Level).scale(0.7);

    // On any side of the other terms, and on each mode that changes the damage
    assert_eq!(
        (rest() + health(0.07)).capped_health(Monsters, cap()),
        Some(rest() + capped(0.07))
    );
    assert_eq!(
        health(0.07).capped_health(Monsters, cap()),
        Some(capped(0.07))
    );
    assert_eq!(
        (rest() + health(0.07))
            .with_map(MapMode::Arena, rest() + health(0.09))
            .capped_health(Monsters, cap()),
        Some((rest() + capped(0.07)).with_map(MapMode::Arena, rest() + capped(0.09)))
    );
}

#[test]
fn a_damage_without_one_clear_term_of_health_has_none_to_cap() {
    let cap = || Formula::Const(300.0);

    for formula in [
        // No health
        Formula::Var(Level),
        // Two terms
        health(0.05) + health(0.02),
        Formula::Raw("ctx.enemy_max_health".into()),
    ] {
        assert_eq!(
            formula.clone().capped_health(Monsters, cap()),
            None,
            "{formula}"
        );
    }
}

#[test]
fn a_factor_multiplies_the_damage_before_its_term_of_health_is_capped() {
    let cap = || Formula::Const(300.0);
    let ratio = || Formula::Const(1.5).against(Monsters, Formula::Const(1.0));
    let capped = ((Formula::Const(20.0) + Formula::Var(Level) + health(0.1)) * ratio())
        .capped_health(Monsters, cap())
        .unwrap();
    let eval = |health, kind| {
        let sample = Sample::new([(EnemyMaxHealth, health), (Level, 10.0)]);
        capped.eval(&sample.against(kind)).unwrap()
    };

    assert_eq!(eval(1000.0, TargetKind::Champion), 130.0);
    assert_eq!(eval(1000.0, TargetKind::Monster), 195.0);
    // 45 of the rest, and the cap
    assert_eq!(eval(9000.0, TargetKind::Monster), 345.0);
    assert_eq!(eval(9000.0, TargetKind::Minion), 930.0);
}

#[test]
fn a_value_against_some_targets_replaces_the_other_one() {
    let value = Formula::Var(Level).against(NonChampions, health(0.1));
    let sample = Sample::new([(EnemyMaxHealth, 500.0), (Level, 3.0)]);
    let text = "ctx.against_non_champions(ctx.level, 0.1 * ctx.enemy_max_health)";

    assert_eq!(value.to_string(), text);
    assert_eq!(value.rust(), text);
    assert_eq!(value.eval(&sample), Some(50.0));
    assert_eq!(
        value.eval(&sample.clone().against(TargetKind::Minion)),
        Some(3.0)
    );

    // Modes and variables reach both sides
    let modes = Formula::Const(1.0)
        .with_map(MapMode::Aram, Formula::Const(2.0))
        .against(
            Monsters,
            Formula::Var(Level).with_map(MapMode::Arena, Formula::Const(3.0)),
        );

    assert_eq!(
        modes.modes().into_iter().collect::<Vec<_>>(),
        [MapMode::Aram, MapMode::Arena]
    );
    assert_eq!(
        modes
            .on(MapMode::Aram)
            .replace_var(Level, &Formula::Const(7.0)),
        Formula::Const(2.0).against(Monsters, Formula::Const(7.0))
    );

    // Only zero when both are, as a damage that champions don't take
    assert!(
        !Formula::Const(9.0)
            .against(Monsters, Formula::Const(0.0))
            .is_zero()
    );
    assert!(
        Formula::Const(0.0)
            .against(Monsters, Formula::Const(0.0))
            .is_zero()
    );
}

#[test]
fn a_term_of_health_takes_a_minimum_and_a_cap_in_any_order() {
    let damage = || Formula::Const(20.0) + health(0.1);
    let least =
        |health: Formula| health.max(Formula::Const(25.0).against(Monsters, Formula::Const(0.0)));
    let cap = || Formula::Const(300.0);

    for limited in [
        damage()
            .edit_health(&least)
            .unwrap()
            .capped_health(Monsters, cap()),
        damage()
            .capped_health(Monsters, cap())
            .unwrap()
            .edit_health(&least),
    ] {
        let limited = limited.unwrap();

        for (health, kind, expected) in [
            (100.0, TargetKind::Champion, 30.0),
            (100.0, TargetKind::Monster, 45.0),
            (1000.0, TargetKind::Monster, 120.0),
            (5000.0, TargetKind::Monster, 320.0),
            (5000.0, TargetKind::Champion, 520.0),
        ] {
            let sample = Sample::new([(EnemyMaxHealth, health)]).against(kind);
            assert_eq!(limited.eval(&sample), Some(expected), "{limited}");
        }
    }

    // A cap of the whole damage isn't a term of health
    assert!(
        damage()
            .capped(Monsters, cap())
            .edit_health(&least)
            .is_none()
    );
}

#[test]
fn a_damage_against_low_targets_is_zero_over_their_threshold() {
    let damage = Formula::Const(40.0).below_health(30.0);
    let eval = |missing| {
        let sample = Sample::new([(EnemyMaxHealth, 1000.0), (EnemyMissingHealthFlat, missing)]);
        damage.eval(&sample)
    };

    assert_eq!(eval(0.0), Some(0.0));
    assert_eq!(eval(690.0), Some(0.0));
    assert_eq!(eval(710.0), Some(40.0));
    assert_eq!(eval(1000.0), Some(40.0));
}
