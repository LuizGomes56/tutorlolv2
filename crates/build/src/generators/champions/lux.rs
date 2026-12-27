use super::*;

impl Generator for Lux {
    fn generate(&mut self) -> MayFail {
        self.take("Innate", P(Void))?
            .take("Magic Damage", Q(Void))?
            .take("Magic Damage", E(Void))?
            .take("Magic Damage", R(Void))?
            .combos([
                &[
                    Ability(Q(Void)),
                    Ability(E(Void)),
                    Ability(P(Void)),
                    Ability(R(Void)),
                    Ability(P(Void)),
                    Attack,
                ],
                &[
                    Ability(Q(Void)),
                    Ability(P(Void)),
                    Attack,
                    Ability(E(Void)),
                    Ability(P(Void)),
                    Ability(R(Void)),
                    Ability(P(Void)),
                    Attack,
                    Attack,
                ],
                &[
                    Ability(Q(Void)),
                    Ability(E(Void)),
                    Ability(P(Void)),
                    Ability(R(Void)),
                ],
                &[
                    Ability(Q(Void)),
                    Ability(P(Void)),
                    Attack,
                    Attack,
                    Ability(E(Void)),
                ],
                &[Attack, Ability(E(Void))],
                &[
                    Attack,
                    Ability(E(Void)),
                    Ability(Q(Void)),
                    Ability(P(Void)),
                    Attack,
                ],
            ])?
            .end()
    }
}
