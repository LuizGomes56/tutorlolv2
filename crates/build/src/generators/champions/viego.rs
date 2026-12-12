use super::*;

impl Generator for Viego {
    fn generate(&mut self) -> MayFail {
        // Q passive's on-hit damage never goes below its minimum
        let q_minimum = self.value("Minimum Bonus Damage", Key::Q)?;
        // Q active's increase by critical strike chance
        let q_critical = self.value("Active", Key::Q)?;
        // R's damage to every target hit, and its increase by critical strike chance
        let r_area = self.value_nth("Active", 0, Key::R)?;
        let r_critical = self.value_nth("Active", 1, Key::R)?;

        self.take("Bonus Physical Damage", Q(Void))?
            .edit(Q(Void), |q| q.max(q_minimum.clone()))
            .trigger(Q(Void), Trigger::EveryHit)
            .take("Physical Damage", Q(_1))?
            .edit(Q(_1), |q| f![q * (1 + q_critical)])
            .take("Magic Damage", W(Void))?
            // The most wounded champion struck: the area damage plus its share of
            // their missing health, applying on-hit effects
            .take("Physical Damage", R(Max))?
            .edit(R(Max), |r| f![r_area * (1 + r_critical) + r])
            .role(R(Max), AttackRole::AppliesOnhit)
            // Every other target hit
            .derive(R(Min), R(Max), |_| f![r_area * (1 + r_critical)])?
            .role(R(Min), AttackRole::Standalone)
            .combos([
                &[
                    Ability(W(Void)),
                    Attack,
                    Ability(Q(_1)),
                    Ability(R(Max)),
                    Attack,
                ],
                &[Ability(W(Void)), Attack, Ability(Q(_1)), Attack],
                &[Ability(Q(_1)), Attack, Ability(W(Void)), Attack],
                &[Ability(W(Void)), Attack, Ability(Q(_1))],
                &[
                    Ability(Q(_1)),
                    Attack,
                    Ability(W(Void)),
                    Attack,
                    Ability(R(Max)),
                    Attack,
                ],
                &[Ability(W(Void)), Ability(Q(_1))],
            ])?
            .end()
    }
}
