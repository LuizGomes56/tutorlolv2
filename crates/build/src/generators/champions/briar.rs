use super::*;

impl Generator for Briar {
    fn generate(&mut self) -> MayFail {
        let non_champions = self.ratio_against(Key::W, "minions and monsters")?;

        self.take_nth("Innate", 1, P(Void))?
            .comment(P(Void), "Crimson Curse bleed")
            .take("Physical Damage", Q(Void))?
            .take("Bonus Physical Damage", W(Void))?
            .comment(W(Void), "Snack Attack")
            .take("Physical Damage", W(_1))?
            .comment(W(_1), "Blood Frenzy attack")
            .take("Minimum Magic Damage", E(Min))?
            .take("Maximum Magic Damage", E(Max))?
            .take("Bonus Magic Damage", E(_1))?
            .take("Total Magic Damage", E(_2))?
            .take("Magic Damage", R(Void))?
            .role(Q(Void), AttackRole::AppliesOnhit)
            .edit(W(Void), |w| f![w * non_champions])
            .limit(W(Void), Limit::health(CapPart::HealthRatio))?
            .combos([
                &[
                    Ability(R(Void)),
                    Ability(Q(Void)),
                    Ability(W(Void)),
                    Ability(W(Void)),
                    Ability(E(Max)),
                ],
                &[Ability(W(Void)), Ability(Q(Void)), Ability(E(Max))],
                &[
                    Ability(W(Void)),
                    Ability(Q(Void)),
                    Ability(W(Void)),
                    Ability(E(Max)),
                    Ability(R(Void)),
                ],
                &[
                    Ability(Q(Void)),
                    Ability(W(Void)),
                    Ability(W(Void)),
                    Ability(E(Max)),
                    Attack,
                    Attack,
                ],
                &[
                    Ability(R(Void)),
                    Ability(W(Void)),
                    Ability(Q(Void)),
                    Ability(W(Void)),
                    Ability(E(Max)),
                ],
                &[
                    Ability(W(Void)),
                    Ability(W(Void)),
                    Ability(Q(Void)),
                    Ability(E(Max)),
                ],
                &[
                    Ability(Q(Void)),
                    Ability(E(Max)),
                    Ability(W(Void)),
                    Ability(W(Void)),
                ],
                &[
                    Ability(E(Max)),
                    Ability(Q(Void)),
                    Attack,
                    Ability(W(Void)),
                    Ability(W(Void)),
                    Attack,
                ],
            ])?
            .end()
    }
}
