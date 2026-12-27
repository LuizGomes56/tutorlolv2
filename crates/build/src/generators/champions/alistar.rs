use super::*;

impl Generator for Alistar {
    fn generate(&mut self) -> MayFail {
        self.take("Magic Damage", Q(Void))?
            .take("Magic Damage", W(Void))?
            .take("Magic Damage Per Tick", E(Min))?
            .take("Total Magic Damage", E(Max))?
            // At 5 stacks of Trample, only against champions
            .take("Active", E(_1))?
            .damage_type(E(_1), Magic)
            .edit(E(_1), |e| Formula::Const(0.0).against(NonChampions, e))
            .comment(E(_1), "Bonus damage of the attack at 5 stacks of Trample")
            .role(E(_1), AttackRole::EmpowersAttack)
            .combos([
                &[
                    Ability(W(Void)),
                    Ability(Q(Void)),
                    Ability(E(Max)),
                    Attack,
                    Ability(E(_1)),
                    Attack,
                ],
                &[Ability(W(Void)), Ability(Q(Void))],
                &[Ability(Q(Void)), Ability(W(Void))],
                &[
                    Ability(Q(Void)),
                    Ability(E(Max)),
                    Attack,
                    Ability(W(Void)),
                    Ability(E(_1)),
                    Attack,
                ],
                &[Ability(W(Void)), Attack, Ability(Q(Void)), Attack],
            ])?
            .end()
    }
}
