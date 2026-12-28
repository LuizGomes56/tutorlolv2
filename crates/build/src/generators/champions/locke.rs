use super::*;

impl Generator for Locke {
    fn generate(&mut self) -> MayFail {
        // Increased by a percent that grows with the target's missing health
        let increase = self.value_nth("Innate", 1, Key::P)?;

        // (values by rank + share per Sealed Champion * Stacks) * EnemyMaxHealth
        let threshold = self.value("Execute Threshold", Key::R)?;
        let (execute, per_stack) = (|| {
            let Formula::Product(parts) = &threshold else {
                return None;
            };

            let [Formula::Sum(terms), Formula::Var(EnemyMaxHealth)] = parts.as_slice() else {
                return None;
            };

            let [by_rank, Formula::Product(stacks)] = terms.as_slice() else {
                return None;
            };

            let [Formula::Const(per_stack), Formula::Var(Stacks)] = stacks.as_slice() else {
                return None;
            };

            by_rank.default_values().map(|values| (values, *per_stack))
        })()
        .ok_or_else(|| format!("[Locke] R: unknown execute threshold {threshold:?}"))?;

        self.constant("R_EXECUTE_MAX_HEALTH_RATIO", execute)?
            .constant("R_EXECUTE_MAX_HEALTH_RATIO_PER_STACK", per_stack)?
            .take_nth("Innate", 0, P(Void))?
            .edit(P(Void), |p| f![p * (1 + increase / 100)])
            .trigger(P(Void), Trigger::EveryHit)
            .comment(P(Void), "Silver Stake on-hit damage")
            .take("Magic Damage per Nail", Q(Min))?
            .take("Maximum Total Magic Damage", Q(Max))?
            // Soul Nails, consumed by the next attack by the stacks it holds
            .take("One Stack Bonus Damage", Q(_1))?
            .take("Two Stacks Bonus Damage", Q(_2))?
            .take("Three Stacks Bonus Damage", Q(_3))?
            .damage_type(Q(_1), Magic)
            .damage_type(Q(_2), Magic)
            .damage_type(Q(_3), Magic)
            .role(Q(_1), AttackRole::EmpowersAttack)
            .role(Q(_2), AttackRole::EmpowersAttack)
            .role(Q(_3), AttackRole::EmpowersAttack)
            .take("Dash Magic Damage", E(Min))?
            .take("Total Magic Damage", E(Max))?
            .take("Blink Magic Damage", E(_1))?
            .take("Magic Damage", R(Void))?
            .damage_type(R(Void), Magic)
            .role(E(Min), AttackRole::EmpowersAttack)
            .end()
    }
}
