use super::*;

impl Generator for Sylas {
    fn generate(&mut self) -> MayFail {
        let q_minions = self.value("Minion Damage", Key::Q)?;
        let q_minions_total = self.value("Total Minion Damage", Key::Q)?;
        let monsters = self.ratio_against(Key::P, "monsters")?;

        self.take_nth("Unshackled", 1, P(Min))?
            .take_nth("Unshackled", 0, P(Max))?
            .take_nth("Magic Damage", 1, Q(Min))?
            .take("Total Magic Damage", Q(Max))?
            .take("Magic Damage", W(Void))?
            .take("Magic Damage", E(Void))?
            .comment(P(Min), "Secondary Target Damage")
            .comment(P(Max), "Primary Target Damage")
            .edit(P(Min), |p| f![p * monsters])
            .edit(P(Max), |p| f![p * monsters])
            .edit(Q(Min), |q| q_minions.clone().against(Minions, q))
            .edit(Q(Max), |q| q_minions_total.clone().against(Minions, q))
            .role(P(Max), AttackRole::IsAttack)
            .combos([
                &[
                    Ability(Q(Max)),
                    Ability(W(Void)),
                    Ability(P(Max)),
                    Ability(E(Void)),
                ],
                &[
                    Ability(E(Void)),
                    Ability(P(Max)),
                    Ability(Q(Max)),
                    Ability(P(Max)),
                    Ability(W(Void)),
                    Ability(P(Max)),
                    Ability(P(Max)),
                ],
                &[Ability(E(Void)), Ability(W(Void)), Ability(P(Max))],
                &[
                    Ability(W(Void)),
                    Ability(P(Max)),
                    Ability(E(Void)),
                    Ability(P(Max)),
                    Ability(Q(Max)),
                    Ability(P(Max)),
                    Ability(P(Max)),
                ],
                &[
                    Ability(Q(Max)),
                    Ability(P(Max)),
                    Ability(W(Void)),
                    Ability(P(Max)),
                    Ability(E(Void)),
                    Ability(P(Max)),
                    Ability(P(Max)),
                ],
                &[
                    Ability(Q(Max)),
                    Ability(E(Void)),
                    Ability(P(Max)),
                    Ability(W(Void)),
                    Ability(P(Max)),
                    Ability(P(Max)),
                    Ability(P(Max)),
                ],
                &[
                    Ability(P(Max)),
                    Ability(W(Void)),
                    Ability(P(Max)),
                    Ability(Q(Max)),
                    Ability(P(Max)),
                    Ability(E(Void)),
                    Ability(P(Max)),
                ],
            ])?
            .end()
    }
}
