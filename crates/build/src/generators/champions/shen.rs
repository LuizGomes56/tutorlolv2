use super::*;

impl Generator for Shen {
    fn generate(&mut self) -> MayFail {
        let [increase] = self
            .description(Key::Q, "Active")?
            .capture(regex!(r"against monsters deal (\d+)% bonus damage"))?;
        let monsters = f![1 + increase / 100].against(Monsters, Formula::Const(1.0));
        let changed = |q| f![q * monsters];

        let q_attacks = self.empowered_attacks(Key::Q, "Active")?;

        self.take("Bonus Magic Damage", Q(Min))?
            .trigger(Q(Min), Trigger::NextAttacks(q_attacks))
            .take("Increased Bonus Damage", Q(_1Min))?
            .take("Total Magic Damage", Q(Max))?
            .take("Total Increased Damage", Q(_1Max))?
            .take("Physical Damage", E(Void))?
            .edit(Q(Min), changed)
            .edit(Q(_1Min), changed)
            .edit(Q(Max), changed)
            .edit(Q(_1Max), changed)
            // The cap is of each attack
            .limit(Q(Min), Limit::damage(CapPart::Damage))?
            .limit(Q(_1Min), Limit::damage(CapPart::Damage))?
            .limit(Q(Max), Limit::damage(CapPart::Damage).times(f64::from(q_attacks)))?
            .limit(Q(_1Max), Limit::damage(CapPart::Damage).times(f64::from(q_attacks)))?
            .combos([
                &[Ability(E(Void)), Ability(Q(Min)), Attack, Attack, Attack],
                &[
                    Ability(Q(Min)),
                    Ability(E(Void)),
                    Attack,
                    Attack,
                    Attack,
                    Ability(Q(Min)),
                    Attack,
                    Attack,
                    Attack,
                ],
                &[Ability(Q(Min)), Attack, Attack, Attack],
                &[Ability(Q(Min)), Attack, Ability(E(Void))],
                &[Ability(Q(Min)), Attack],
            ])?
            .end()
    }
}
