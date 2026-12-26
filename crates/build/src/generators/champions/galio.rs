use super::*;

impl Generator for Galio {
    fn generate(&mut self) -> MayFail {
        let non_champions = self.ratio_against(Key::E, "non-champions")?;

        self.take_nth("Innate", 0, P(Void))?
            .comment(P(Void), "Colossal Smash empowered basic attack")
            .take("Magic Damage", Q(Void))?
            .take("Minimum Magic Damage", W(Min))?
            .take("Maximum Magic Damage", W(Max))?
            .take("Magic Damage", E(Void))?
            .take("Magic Damage", R(Void))?
            .edit(E(Void), |e| f![e * non_champions])
            .combos([
                &[
                    Attack,
                    Ability(E(Void)),
                    Ability(Q(Void)),
                    Attack,
                    Ability(W(Max)),
                    Attack,
                    Attack,
                ],
                &[Ability(W(Max)), Ability(E(Void)), Ability(Q(Void)), Attack],
                &[
                    Ability(W(Max)),
                    Ability(Q(Void)),
                    Attack,
                    Ability(E(Void)),
                    Attack,
                ],
                &[
                    Ability(Q(Void)),
                    Attack,
                    Ability(E(Void)),
                    Ability(W(Max)),
                    Attack,
                ],
                &[Ability(E(Void)), Ability(W(Max)), Ability(Q(Void)), Attack],
                &[Ability(Q(Void)), Attack],
                &[
                    Ability(E(Void)),
                    Ability(Q(Void)),
                    Attack,
                    Ability(W(Max)),
                    Attack,
                ],
                &[Ability(E(Void)), Ability(Q(Void)), Ability(W(Max)), Attack],
                &[
                    Ability(R(Void)),
                    Ability(W(Max)),
                    Ability(Q(Void)),
                    Ability(E(Void)),
                    Attack,
                ],
            ])?
            .end()
    }
}
