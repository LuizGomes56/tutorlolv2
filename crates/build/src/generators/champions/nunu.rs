use super::*;

impl Generator for Nunu {
    fn generate(&mut self) -> MayFail {
        let non_champions = self.value("Non-Champion True Damage", Key::Q)?;

        self.take("Call of the Freljord", P(Void))?
            .damage_type(P(Void), Physical)
            .comment(P(Void), "Basic attacks to each secondary target")
            .take("Champion Magic Damage", Q(Void))?
            .take("Minimum Magic Damage", W(Min))?
            .take("Maximum Magic Damage", W(Max))?
            .take("Magic Damage", E(_1))?
            .take("Total Magic Damage", E(_2))?
            .take("Magic Damage Per Hit", E(Min))?
            .take("Maximum Total Magic Damage", E(Max))?
            .take("Maximum Magic Damage", R(Void))?
            .damage_type(Q(Void), Magic)
            // True damage to the others, so without the magic resistance that applies to Q
            .edit(Q(Void), |q| {
                f![non_champions * TrueMultiplier / MagicMultiplier].against(NonChampions, q)
            })
            .combos([
                &[
                    Ability(W(Min)),
                    Ability(W(Min)),
                    Ability(E(Max)),
                    Attack,
                    Ability(E(Max)),
                    Ability(Q(Void)),
                    Ability(E(Max)),
                    Attack,
                    Attack,
                ],
                &[
                    Ability(E(Max)),
                    Attack,
                    Ability(Q(Void)),
                    Ability(E(Max)),
                    Attack,
                    Ability(W(Max)),
                    Ability(E(Max)),
                    Attack,
                    Ability(R(Void)),
                ],
                &[Ability(E(Max)), Ability(R(Void)), Ability(Q(Void)), Attack],
                &[
                    Ability(E(Max)),
                    Attack,
                    Ability(Q(Void)),
                    Ability(E(Max)),
                    Attack,
                    Ability(W(Max)),
                    Ability(R(Void)),
                ],
                &[
                    Ability(W(Max)),
                    Ability(E(Max)),
                    Ability(Q(Void)),
                    Ability(E(Max)),
                    Attack,
                    Ability(E(Max)),
                    Attack,
                    Ability(R(Void)),
                ],
                &[
                    Ability(E(Max)),
                    Ability(E(Max)),
                    Attack,
                    Ability(Q(Void)),
                    Attack,
                    Ability(E(Max)),
                    Attack,
                    Ability(W(Max)),
                    Attack,
                ],
            ])?
            .end()
    }
}
