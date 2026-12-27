use super::*;

impl Generator for Taric {
    fn generate(&mut self) -> MayFail {
        let attacks = self.empowered_attacks(Key::P, "Innate")?;

        self.take_nth("Innate", 0, P(Void))?
            .take("Magic Damage", E(Void))?
            .trigger(P(Void), Trigger::NextAttacks(attacks))
            .combos([
                &[
                    Ability(E(Void)),
                    Ability(P(Void)),
                    Attack,
                    Attack,
                    Ability(P(Void)),
                    Attack,
                    Attack,
                ],
                &[
                    Ability(E(Void)),
                    Ability(P(Void)),
                    Attack,
                    Attack,
                    Ability(P(Void)),
                    Attack,
                    Attack,
                    Ability(P(Void)),
                    Attack,
                    Attack,
                ],
            ])?
            .end()
    }
}
