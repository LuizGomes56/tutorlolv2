use super::*;

impl Generator for Zaahen {
    fn generate(&mut self) -> MayFail {
        let q_monsters = self.ratio_against(Key::Q, "monsters")?;
        let e_monsters = self.bonus_against(Key::E, "monsters")?;

        // Each strike applies on-hit effects, see `ChampionId::onhits`
        let [strikes] = self
            .description(Key::Q, "Active")?
            .capture(regex!(r"strikes the target (\w+)\."))?;

        self.constant("Q_STRIKES", strikes)?
            .take("Physical Damage per Hit", Q(Void))?
            .take("Bonus Physical Damage", Q(Min))?
            .take("Total Physical Damage", Q(Max))?
            // The strikes replace the empowered attack, and the recast empowers it
            .role(Q(Void), AttackRole::IsAttack)
            .role(Q(Max), AttackRole::IsAttack)
            .role(Q(Min), AttackRole::EmpowersAttack)
            .take("Subsequent Physical Damage", W(Void))?
            .take("Initial Physical Damage", W(Min))?
            .take("Total Physical Damage", W(Max))?
            .take("Bonus Magic Damage", E(Void))?
            .take("Physical Damage", E(Min))?
            .take("Increased Physical Damage", E(Max))?
            .take("Physical Damage", R(Void))?
            .damage_type(E(Void), Magic)
            .damage_type(E(Min), Physical)
            .damage_type(E(Max), Physical)
            .limit(E(Void), Limit::damage(CapPart::Bonus))?
            .edit(Q(Void), |q| f![q * q_monsters])
            .edit(Q(Min), |q| f![q * q_monsters])
            .edit(Q(Max), |q| f![q * q_monsters])
            .edit(E(Min), |e| f![e + e_monsters])
            .edit(E(Max), |e| f![e + e_monsters])
            .end()
    }
}
