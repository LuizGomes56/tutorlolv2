use super::*;

impl Generator for Viego {
    fn generate(&mut self) -> MayFail {
        // Q passive's on-hit damage never goes below its minimum, critical strikes
        // included, which deal its critical damage, 170%
        let q_minimum = self.value("Minimum Bonus Damage", Key::Q)?;
        let q_crit_damage = self.value_nth("Passive", 0, Key::Q)?;
        // Q active's increase by critical strike chance
        let q_critical = self.value("Active", Key::Q)?;
        // The second strike of an attack against a target his abilities marked
        let [strike_ad, strike_ap] = self.description(Key::Q, "Passive")?.capture(regex!(
            r"strike a second time, dealing (\d+)% AD \(\+ (\d+)% AP\)"
        ))?;

        // R's damage to every target hit, and its increase by critical strike chance
        let r_area = self.value_nth("Active", 0, Key::R)?;
        let r_critical = self.value_nth("Active", 1, Key::R)?;

        self.take("Bonus Physical Damage", Q(Min))?
            .edit(Q(Min), |q| q.max(q_minimum.clone()))
            .trigger(Q(Min), Trigger::EveryHit)
            .take("Critical Bonus Physical Damage", Q(Max))?
            .edit(Q(Max), |q| q.max(f![q_minimum * q_crit_damage / 100]))
            .trigger(Q(Max), Trigger::EveryCrit)
            .take("Physical Damage", Q(_1))?
            .edit(Q(_1), |q| f![q * (1 + q_critical)])
            .derive(Q(_2), Q(_1), |_| {
                f![strike_ad / 100 * AttackDamage + strike_ap / 100 * AbilityPower]
            })?
            .comment(Q(_2), "Second Strike")
            .take("Magic Damage", W(Void))?
            // The most wounded champion struck: the area damage plus its share of
            // their missing health, applying on-hit effects
            .take("Physical Damage", R(Max))?
            .edit(R(Max), |r| f![r_area * (1 + r_critical) + r])
            .role(R(Max), AttackRole::AppliesOnhit)
            // Every other target hit
            .derive(R(Min), R(Max), |_| f![r_area * (1 + r_critical)])?
            .role(R(Min), AttackRole::Standalone)
            .limit(Q(Min), Limit::damage(CapPart::Damage))?
            .limit(Q(Max), Limit::damage(CapPart::Damage))?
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
