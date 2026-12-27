use super::*;

impl Generator for Kennen {
    fn generate(&mut self) -> MayFail {
        let non_champions = self.ratio_against(Key::E, "non-champions")?;

        self.take("Magic Damage", Q(Void))?
            .take("Magic Damage", W(Void))?
            .take("Bonus Magic Damage", W(_1))?
            .take("Magic Damage", E(Void))?
            .take("Magic Damage Per Bolt", R(Min))?
            .take("Total Single-Target Damage", R(Max))?
            .trigger(W(_1), Trigger::NthAttack(5))
            .edit(E(Void), |e| f![e * non_champions])
            .combos([
                &[
                    Ability(E(Void)),
                    Ability(R(Max)),
                    Ability(W(Void)),
                    Ability(Q(Void)),
                    Ability(E(Void)),
                    Attack,
                ],
                &[
                    Ability(E(Void)),
                    Ability(W(Void)),
                    Ability(E(Void)),
                    Attack,
                    Ability(Q(Void)),
                    Attack,
                    Ability(R(Max)),
                    Attack,
                    Attack,
                ],
                &[
                    Ability(R(Max)),
                    Attack,
                    Ability(W(Void)),
                    Ability(Q(Void)),
                    Attack,
                    Ability(E(Void)),
                    Ability(E(Void)),
                    Attack,
                ],
                &[
                    Ability(E(Void)),
                    Ability(R(Max)),
                    Ability(W(Void)),
                    Ability(E(Void)),
                    Ability(Q(Void)),
                    Attack,
                ],
                &[
                    Ability(E(Void)),
                    Ability(E(Void)),
                    Attack,
                    Ability(W(Void)),
                    Ability(Q(Void)),
                    Attack,
                ],
                &[Ability(Q(Void)), Attack, Ability(W(Void))],
                &[Attack, Ability(Q(Void)), Attack, Ability(W(Void)), Attack],
                &[
                    Ability(E(Void)),
                    Ability(Q(Void)),
                    Ability(W(Void)),
                    Ability(E(Void)),
                    Attack,
                ],
            ])?
            .end()
    }
}
