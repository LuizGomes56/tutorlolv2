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
