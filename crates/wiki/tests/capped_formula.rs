//! [`Formula::Capped`] limits a damage against some targets only
use types::{
    CapTargets::{Monsters, NonChampions},
    CtxVar::{EnemyMaxHealth, Level},
    MapMode, TargetKind,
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
        // The factor would multiply the cap too, or the cap would take the constant
        Formula::Product(vec![
            Formula::Const(8.0),
            Formula::Const(20.0) + health(0.01),
        ]),
        Formula::Raw("ctx.enemy_max_health".into()),
    ] {
        assert_eq!(
            formula.clone().capped_health(Monsters, cap()),
            None,
            "{formula}"
        );
    }
}
