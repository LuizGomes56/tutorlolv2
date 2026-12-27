use super::*;

impl Generator for Kalista {
    fn generate(&mut self) -> MayFail {
        let epics = self.ratio_against(Key::E, "epic monsters")?;

        self.take("Physical Damage", Q(Void))?
            .take("Bonus Magic Damage", W(Void))?
            .take("Bonus Damage per Additional Stack", E(_1))?
            .take("Physical Damage", E(Void))?;

        let e1 = self.damage(E(_1))?;

        // Each additional spear deals the bonus of E(_1)
        self.edit(E(Void), |e| f![(e) + ((e1) * Stacks)])
            .limit(W(Void), Limit::damage(CapPart::Damage))?
            .edit(E(Void), |e| f![e * epics])
            .edit(E(_1), |e| f![e * epics])
            .combos([
                &[
                    Attack,
                    Attack,
                    Attack,
                    Attack,
                    Ability(Q(Void)),
                    Ability(E(Void)),
                ],
                &[Attack, Ability(Q(Void)), Ability(E(Void))],
                &[Ability(Q(Void)), Attack, Ability(E(Void))],
                &[Attack, Ability(Q(Void)), Attack, Ability(E(Void))],
            ])?
            .end()
    }
}
