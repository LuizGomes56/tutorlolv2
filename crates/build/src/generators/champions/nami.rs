use super::*;

impl Generator for Nami {
    fn generate(&mut self) -> MayFail {
        let hits = self.empowered_attacks(Key::E, "Active")?;

        self.take("Magic Damage", Q(Void))?
            .take("Minimum Damage", W(Min))?
            .take("Magic Damage", W(Max))?
            .take("Bonus Magic Damage Per Hit", E(Min))?
            .take("Total Bonus Magic Damage", E(Max))?
            .take("Magic Damage", R(Void))?
            .trigger(E(Min), Trigger::NextAttacks(hits))
            .combos([
                &[
                    Ability(W(Max)),
                    Ability(E(Min)),
                    Attack,
                    Ability(Q(Void)),
                    Attack,
                    Ability(R(Void)),
                    Attack,
                ],
                &[
                    Ability(Q(Void)),
                    Ability(W(Max)),
                    Ability(E(Min)),
                    Attack,
                    Ability(R(Void)),
                    Attack,
                ],
                &[
                    Ability(R(Void)),
                    Ability(Q(Void)),
                    Attack,
                    Ability(E(Min)),
                    Ability(W(Max)),
                    Attack,
                ],
                &[
                    Ability(Q(Void)),
                    Ability(R(Void)),
                    Ability(E(Min)),
                    Attack,
                    Ability(W(Max)),
                    Attack,
                ],
                &[Ability(Q(Void)), Ability(W(Max)), Ability(E(Min)), Attack],
                &[Ability(E(Min)), Ability(W(Max)), Attack],
                &[
                    Ability(E(Min)),
                    Attack,
                    Ability(Q(Void)),
                    Ability(W(Max)),
                    Attack,
                    Attack,
                ],
            ])?
            .end()
    }
}
