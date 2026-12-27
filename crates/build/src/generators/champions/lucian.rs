use super::*;

impl Generator for Lucian {
    fn generate(&mut self) -> MayFail {
        let p_minions = self.value_nth("Innate", 1, Key::P)?;
        let r_minions = self.value("Minion Damage Per Shot", Key::R)?;
        let shots = self.value("Active", Key::R)?;

        self.take_nth("Innate", 0, P(Void))?
            .take("Innate - Vigilance", P(_1))?
            .damage_type(P(_1), Magic)
            .take("Physical Damage", Q(Void))?
            .take("Magic Damage", W(Void))?
            .take("Physical Damage Per Shot", R(Min))?
            .edit(R(Min), |r| r_minions.clone().against(Minions, r))
            .derive(R(Max), R(Min), |dmg| dmg * shots)?
            .comment(R(Max), "Maximum Damage")
            .edit(P(Void), |p| p_minions.clone().against(Minions, p))
            // A second shot, after the attack
            .role(P(Void), AttackRole::AppliesOnhit)
            .combos([
                &[
                    Ability(W(Void)),
                    Attack,
                    Ability(P(Void)),
                    Attack,
                    Ability(P(Void)),
                    Attack,
                    Ability(P(Void)),
                    Ability(Q(Void)),
                    Attack,
                    Ability(P(Void)),
                    Attack,
                    Ability(P(Void)),
                ],
                &[
                    Ability(W(Void)),
                    Attack,
                    Ability(P(Void)),
                    Attack,
                    Ability(P(Void)),
                    Ability(Q(Void)),
                    Attack,
                    Ability(P(Void)),
                    Attack,
                    Ability(P(Void)),
                    Attack,
                    Ability(P(Void)),
                ],
                &[
                    Ability(W(Void)),
                    Attack,
                    Ability(P(Void)),
                    Attack,
                    Ability(P(Void)),
                    Ability(Q(Void)),
                    Attack,
                    Ability(P(Void)),
                ],
                &[
                    Ability(W(Void)),
                    Ability(R(Max)),
                    Attack,
                    Ability(P(Void)),
                    Ability(Q(Void)),
                    Attack,
                    Ability(P(Void)),
                ],
                &[
                    Attack,
                    Ability(P(Void)),
                    Ability(W(Void)),
                    Ability(Q(Void)),
                    Attack,
                    Ability(P(Void)),
                    Ability(R(Max)),
                    Attack,
                    Ability(P(Void)),
                ],
                &[
                    Ability(Q(Void)),
                    Attack,
                    Ability(P(Void)),
                    Attack,
                    Ability(P(Void)),
                    Ability(W(Void)),
                    Attack,
                    Ability(P(Void)),
                ],
                &[
                    Attack,
                    Ability(P(Void)),
                    Ability(Q(Void)),
                    Attack,
                    Ability(P(Void)),
                    Ability(W(Void)),
                    Attack,
                    Ability(P(Void)),
                ],
                &[
                    Ability(Q(Void)),
                    Attack,
                    Ability(P(Void)),
                    Attack,
                    Ability(P(Void)),
                ],
            ])?
            .end()
    }
}
