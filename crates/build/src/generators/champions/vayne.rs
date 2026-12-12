use super::*;

impl Generator for Vayne {
    fn generate(&mut self) -> MayFail {
        // W's damage never goes below its minimum
        let w_minimum = self.value("Minimum Bonus Damage", Key::W)?;

        self.take("Bonus Physical Damage", Q(Void))?
            .role(Q(Void), AttackRole::EmpowersAttack)
            .take("Bonus True Damage", W(Void))?
            .edit(W(Void), |w| w.max(w_minimum.clone()))
            .trigger(W(Void), Trigger::NthHit(3))
            .take("Bonus Physical Damage", E(Void))?
            .take("Physical Damage", E(Min))?
            .take("Total Physical Damage", E(Max))?
            .combos([
                &[
                    Ability(E(Void)),
                    Attack,
                    Ability(Q(Void)),
                    Ability(E(Void)),
                    Attack,
                    Attack,
                ],
                &[
                    Ability(Q(Void)),
                    Ability(E(Void)),
                    Attack,
                    Ability(E(Void)),
                    Attack,
                    Attack,
                    Ability(Q(Void)),
                    Ability(E(Void)),
                    Attack,
                ],
                &[
                    Attack,
                    Ability(Q(Void)),
                    Ability(E(Void)),
                    Attack,
                    Ability(E(Void)),
                ],
                &[
                    Attack,
                    Ability(E(Void)),
                    Ability(Q(Void)),
                    Ability(E(Void)),
                    Attack,
                ],
                &[Attack, Ability(Q(Void)), Ability(E(Void)), Attack, Attack],
            ])?
            .end()
    }
}
