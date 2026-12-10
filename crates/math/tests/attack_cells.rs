//! Cells of `Attacks` that can't happen with the critical strike chance are
//! hidden in the frontends

use math::model::AttackCells;

#[test]
fn no_critical_strike_without_crit_chance() {
    let cells = AttackCells::new(0.0);

    assert!(cells.basic_attack);
    assert!(!cells.critical_strike);
}

#[test]
fn no_basic_attack_with_certain_crit() {
    for crit_chance in [AttackCells::CERTAIN_CRIT_CHANCE, 100.0] {
        let cells = AttackCells::new(crit_chance);

        assert!(!cells.basic_attack);
        assert!(cells.critical_strike);
    }
}

#[test]
fn both_attacks_in_between_and_onhit_always() {
    let cells = AttackCells::new(25.0);

    assert_eq!(cells, AttackCells::ALL);
    assert!((0..3).all(|i| cells.shows(i)));
    assert!(AttackCells::new(0.0).shows(2) && AttackCells::new(100.0).shows(2));
}
