use super::*;

impl Generator for Hecarim {
    fn generate(&mut self) -> MayFail {
        let minions = self.ratio_against(Key::Q, "minions")?;

        let increase = self.value("Active", Key::Q)?;

        self.take("Physical Damage", Q(Void))?
            .edit(Q(Void), |q| f![q * (1 + Stacks * increase)])
            .take("Magic Damage Per Tick", W(Min))?
            .take("Total Magic Damage", W(Max))?
            .take("Maximum Physical Damage", E(Max))?
            .take("Minimum Physical Damage", E(Min))?
            .take("Magic damage", R(Void))?
            .edit(Q(Void), |q| f![q * minions])
            .role(E(Min), AttackRole::EmpowersAttack)
            .role(E(Max), AttackRole::EmpowersAttack)
            .combos([
                &[
                    Ability(W(Max)),
                    Ability(R(Void)),
                    Ability(Q(Void)),
                    Ability(E(Min)),
                    Attack,
                ],
                &[
                    Ability(W(Max)),
                    Attack,
                    Ability(R(Void)),
                    Ability(Q(Void)),
                    Ability(E(Max)),
                    Attack,
                ],
                &[
                    Ability(W(Max)),
                    Ability(E(Min)),
                    Attack,
                    Ability(R(Void)),
                    Ability(Q(Void)),
                    Attack,
                ],
                &[
                    Ability(R(Void)),
                    Ability(W(Max)),
                    Ability(E(Min)),
                    Attack,
                    Ability(Q(Void)),
                    Attack,
                ],
                &[
                    Ability(W(Max)),
                    Ability(E(Min)),
                    Attack,
                    Ability(Q(Void)),
                    Attack,
                    Ability(R(Void)),
                    Attack,
                ],
                &[Ability(W(Max)), Ability(Q(Void)), Ability(E(Min)), Attack],
                &[
                    Ability(W(Max)),
                    Ability(E(Min)),
                    Attack,
                    Ability(Q(Void)),
                    Attack,
                ],
            ])?
            .end()
    }
}
