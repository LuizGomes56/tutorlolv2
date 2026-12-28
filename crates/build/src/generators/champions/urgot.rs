use super::*;

impl Generator for Urgot {
    fn generate(&mut self) -> MayFail {
        let [execute] = self
            .description(Key::R, "Active")?
            .capture(regex!(r"below ([\d.]+)% of their maximum health"))?;

        self.constant("R_EXECUTE_MAX_HEALTH_RATIO", execute / 100.0)?
            .take_nth("Innate", 0, P(Void))?
            .damage_type(P(Void), Physical)
            .take("Physical Damage", Q(Void))?
            .take("Modified Physical Damage", W(Void))?
            .map_change(W(Void), "Base damage")?
            .take("Physical Damage", E(Void))?
            .take("Physical Damage", R(Void))?
            .damage_type(R(Void), Physical)
            .comment(P(Void), "Echoing Flames shotgun blast")
            .limit(P(Void), Limit::damage(CapPart::HealthRatio))?
            .limit(W(Void), Limit::damage(CapPart::Damage).minimum())?
            // The shotgun of the leg that faces the target
            .trigger(P(Void), Trigger::FirstHit)
            .combos([
                &[
                    Ability(E(Void)),
                    Ability(Q(Void)),
                    Ability(R(Void)),
                    Attack,
                    Ability(W(Void)),
                ],
                &[Ability(E(Void)), Ability(R(Void)), Attack, Ability(W(Void))],
                &[
                    Ability(E(Void)),
                    Ability(Q(Void)),
                    Ability(W(Void)),
                    Ability(R(Void)),
                ],
            ])?
            .end()
    }
}
