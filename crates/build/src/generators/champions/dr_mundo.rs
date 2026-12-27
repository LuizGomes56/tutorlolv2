use super::*;

impl Generator for DrMundo {
    fn generate(&mut self) -> MayFail {
        let minimum = self.value("Minimum Damage", Key::Q)?;

        let minions = self.ratio_against(Key::E, "minions")?;
        let monsters = self.ratio_against(Key::E, "monsters")?;

        self.take("Minimum Damage", Q(Min))?
            .take("Magic Damage", Q(Max))?
            .take("Magic Damage per Tick", W(_1))?
            .take("Magic Damage", W(Min))?
            .take("Total Magic Damage", W(Max))?
            .take("Minimum Bonus Physical Damage", E(Min))?
            .take("Maximum Bonus Physical Damage", E(Max))?
            .damage_type(E(Min), Physical)
            .damage_type(E(Max), Physical)
            .edit(Q(Max), |q| q.max(minimum.clone()))
            .limit(Q(Max), Limit::damage(CapPart::Damage))?
            .edit(E(Min), |e| f![e * minions * monsters])
            .edit(E(Max), |e| f![e * minions * monsters])
            .role(E(Min), AttackRole::EmpowersAttack)
            .role(E(Max), AttackRole::EmpowersAttack)
            .end()
    }
}
