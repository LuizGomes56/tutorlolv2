use math::helpers::atan;

#[test]
fn atan_matches_std_closely() {
    for i in -2000..=2000 {
        let x = i as f32 / 50.0;
        assert!((atan(x) - x.atan()).abs() < 2e-5, "atan({x})");
    }
}

#[test]
fn nasus_starts_without_stacks_and_grows() {
    use math::ChampionId;

    let early = ChampionId::Nasus.avg_stacks(70.0);
    let mid = ChampionId::Nasus.avg_stacks(20.0 * 60.0);
    let late = ChampionId::Nasus.avg_stacks(40.0 * 60.0);

    assert!((0.0..5.0).contains(&early), "{early}");
    assert!(early < mid && mid < late, "{early} {mid} {late}");
}

#[test]
fn round_matches_the_game() {
    use math::helpers::round;

    // Neeko at level 2 shows 50 attack damage, from about 49.6
    assert_eq!(round(49.6), 50);
    assert_eq!(round(49.4), 49);
    assert_eq!(round(2.5), 3);
    assert_eq!(round(-2.5), -3);
    assert_eq!(round(-0.4), 0);
    // A `+ 0.5` implementation would round this up
    assert_eq!(round(0.499_999_97), 0);
    assert_eq!(round(f32::MAX), i32::MAX);
    assert_eq!(round(f32::NAN), 0);

    // Agrees with `std` everywhere it fits
    for i in -100_000..100_000 {
        let x = i as f32 / 64.0 + 0.003;
        assert_eq!(round(x), x.round() as i32, "{x}");
    }
}
