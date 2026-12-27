use super::*;

impl Generator for Rumble {
    fn generate(&mut self) -> MayFail {
        let minions = self.ratio_against(Key::Q, "minions")?;
        let reduced = |q| f![q * minions];

        self.take_nth("Overheated", 1, P(Void))?
            .comment(P(Void), "Overheated bonus magic damage on-hit")
            .take("Minimum Magic Damage", Q(Min))?
            .take("Maximum Magic Damage", Q(Max))?
            .take("Minimum Enhanced Damage", Q(_1Min))?
            .take("Maximum Enhanced Damage", Q(_1Max))?
            .take("Magic Damage", E(Min))?
            .take("Total Magic Damage", E(Max))?
            .take("Enhanced Damage", E(_1Min))?
            .take("Total Enhanced Damage", E(_1Max))?
            .take("Magic Damage per Second", R(Min))?
            .take("Maximum Magic Damage", R(Max))?
            // While overheated
            .trigger(P(Void), Trigger::WhileActive)
            .limit(P(Void), Limit::health(CapPart::HealthRatio))?
            // The cap is of the total of a cast
            .limit(Q(Min), Limit::health(CapPart::HealthRatio))?
            .limit(Q(Max), Limit::health(CapPart::HealthRatio))?
            .limit(Q(_1Min), Limit::health(CapPart::HealthRatio))?
            .limit(Q(_1Max), Limit::health(CapPart::HealthRatio))?
            .edit(Q(Min), reduced)
            .edit(Q(Max), reduced)
            .edit(Q(_1Min), reduced)
            .edit(Q(_1Max), reduced)
            .combos([
                &[
                    Ability(R(Max)),
                    Ability(E(Min)),
                    Ability(Q(Max)),
                    Attack,
                    Ability(E(Min)),
                    Attack,
                ],
                &[
                    Ability(R(Max)),
                    Ability(Q(Max)),
                    Attack,
                    Ability(E(Min)),
                    Attack,
                    Ability(E(Min)),
                    Attack,
                ],
                &[Ability(E(Max)), Ability(Q(Max)), Attack, Attack, Attack],
                &[
                    Ability(Q(Max)),
                    Ability(R(Max)),
                    Attack,
                    Ability(E(Min)),
                    Attack,
                    Ability(E(Min)),
                    Attack,
                ],
                &[
                    Ability(E(Min)),
                    Ability(Q(Max)),
                    Attack,
                    Ability(E(Min)),
                    Attack,
                ],
                &[
                    Ability(Q(Max)),
                    Attack,
                    Ability(E(Min)),
                    Attack,
                    Ability(E(Min)),
                    Attack,
                ],
            ])?
            .end()
    }
}
