use super::*;

impl Generator for Rell {
    fn generate(&mut self) -> MayFail {
        let magic_resist = self.value_nth("Innate", 1, Key::P)?;

        // The sum of a share of each resistance
        self.take_nth("Innate", 0, P(Void))?
            .edit(P(Void), |p| f![p + magic_resist])
            .trigger(P(Void), Trigger::EveryHit)
            .comment(P(Void), "Bonus magic damage on-hit")
            .take("Magic Damage", Q(Void))?
            .take("Magic Damage", W(Void))?
            .take("Bonus Magic Damage", W(_1))?
            .take("Bonus Magic Damage", E(Void))?
            .take("Magic Damage Per Tick", R(Min))?
            .take("Total Magic Damage", R(Max))?
            .limit(E(Void), Limit::damage(CapPart::Bonus))?
            .role(W(_1), AttackRole::EmpowersAttack)
            .role(E(Void), AttackRole::EmpowersAttack)
            .end()
    }
}
