use super::*;

impl Generator for Seraphine {
    fn generate(&mut self) -> MayFail {
        // Only the others take the increase by their missing health
        let q_minions = self.value("Magic Damage", Key::Q)?;
        let e_minions = self.ratio_against(Key::E, "minions")?;

        self.take("Innate - Harmony", P(Void))?
            .take("Magic Damage", Q(Min))?
            .take("Maximum Enhanced Damage", Q(Max))?
            .take("Magic Damage", E(Void))?
            .take("Magic Damage", R(Void))?
            .edit(Q(Max), |q| q_minions.clone().against(Minions, q))
            .edit(E(Void), |e| f![e * e_minions])
            .combos([
                &[Ability(R(Void)), Ability(E(Void)), Ability(Q(Max))],
                &[
                    Ability(R(Void)),
                    Ability(E(Void)),
                    Ability(Q(Max)),
                    Ability(P(Void)),
                    Ability(P(Void)),
                    Ability(P(Void)),
                    Attack,
                ],
                &[
                    Ability(E(Void)),
                    Ability(R(Void)),
                    Ability(Q(Max)),
                    Ability(P(Void)),
                    Ability(P(Void)),
                    Ability(P(Void)),
                    Attack,
                ],
                &[
                    Ability(E(Void)),
                    Ability(Q(Max)),
                    Ability(P(Void)),
                    Ability(P(Void)),
                    Attack,
                ],
                &[
                    Ability(Q(Min)),
                    Ability(E(Void)),
                    Ability(P(Void)),
                    Ability(P(Void)),
                    Attack,
                    Attack,
                    Attack,
                    Attack,
                    Ability(Q(Min)),
                    Ability(P(Void)),
                    Attack,
                ],
            ])?
            .end()
    }
}
