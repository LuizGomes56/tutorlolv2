use super::*;

impl Generator for Locke {
    fn generate(&mut self) -> MayFail {
        // Increased by a percent that grows with the target's missing health
        let increase = self.value_nth("Innate", 1, Key::P)?;

        self.take_nth("Innate", 0, P(Void))?
            .edit(P(Void), |p| f![p * (1 + increase / 100)])
            .trigger(P(Void), Trigger::EveryHit)
            .comment(P(Void), "Silver Stake on-hit damage")
            .take("Magic Damage per Nail", Q(Min))?
            .take("Maximum Total Magic Damage", Q(Max))?
            .take("Dash Magic Damage", E(Min))?
            .take("Total Magic Damage", E(Max))?
            .take("Blink Magic Damage", E(_1))?
            .take("Magic Damage", R(Void))?
            .damage_type(R(Void), Magic)
            .role(E(Min), AttackRole::EmpowersAttack)
            .end()
    }
}
