use super::*;

impl Generator for JarvanIV {
    fn generate(&mut self) -> MayFail {
        // Against every target, unlike its cap
        let [minimum] = self
            .description(Key::P, "Innate")?
            .capture(regex!(r"minimum threshold of (\d+)"))?;

        self.take("Innate", P(Void))?
            .take("Physical Damage", Q(Void))?
            .take("Magic Damage", E(Void))?
            .take("Physical Damage", R(Void))?
            .edit(P(Void), |p| p.max(Formula::Const(minimum)))
            .limit(P(Void), Limit::damage(CapPart::HealthRatio))?
            // Once every few seconds against the same target
            .trigger(P(Void), Trigger::FirstHit)
            .combos([
                &[Ability(E(Void)), Ability(Q(Void))],
                &[Ability(Q(Void)), Ability(E(Void)), Ability(R(Void)), Attack],
                &[Ability(R(Void)), Ability(E(Void)), Ability(Q(Void))],
                &[Ability(E(Void)), Ability(Q(Void)), Ability(R(Void))],
                &[
                    Ability(R(Void)),
                    Attack,
                    Ability(E(Void)),
                    Ability(Q(Void)),
                    Attack,
                    Attack,
                ],
                &[Ability(E(Void)), Ability(Q(Void)), Ability(R(Void)), Attack],
                &[Ability(E(Void)), Ability(Q(Void)), Attack, Attack],
                &[
                    Ability(E(Void)),
                    Ability(Q(Void)),
                    Attack,
                    Ability(R(Void)),
                    Attack,
                ],
            ])?
            .end()
    }
}
