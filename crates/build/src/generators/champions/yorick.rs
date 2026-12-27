use super::*;

impl Generator for Yorick {
    fn generate(&mut self) -> MayFail {
        let minimum = self
            .value("Minimum Minion Damage", Key::E)?
            .against(Minions, Formula::Const(0.0));

        self.take("Bonus Physical Damage", Q(Void))?
            .role(Q(Void), AttackRole::EmpowersAttack)
            .take("Magic Damage", E(Void))?
            .insert_pet(P(Void), "Mist Walker")?
            .insert_pet(R(Void), "Maiden of the Mist")?
            .limit(E(Void), Limit::damage(CapPart::Damage))?
            .edit(E(Void), |e| e.max(minimum.clone()))
            .combos([
                &[Attack, Ability(E(Void)), Attack, Ability(Q(Void))],
                &[Ability(E(Void)), Attack, Ability(Q(Void)), Attack],
                &[Attack, Ability(Q(Void)), Ability(E(Void))],
            ])?
            .end()
    }
}
