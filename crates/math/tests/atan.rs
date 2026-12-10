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
