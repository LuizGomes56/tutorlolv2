use super::*;

impl Generator for Irelia {
    fn generate(&mut self) -> MayFail {
        let minions = self
            .value("Active", Key::Q)?
            .against(Minions, Formula::Const(0.0));

        self.take_nth("Ionian Fervor", 2, P(Void))?
            .comment(P(Void), "Bonus magic damage on-hit at maximum stacks")
            .trigger(P(Void), Trigger::EveryHit)
            .map_change(P(Void), "On-hit base damage")?
            .take("Physical Damage", Q(Void))?
            .take("Maximum Physical Damage", W(Max))?
            .take("Minimum Physical Damage", W(Min))?
            .take("Magic Damage", E(Void))?
            .take("Magic Damage", R(Void))?
            .map_change(R(Void), "AP ratio")?
            .edit(Q(Void), |q| f![q + minions])
            .combos([
                &[
                    Ability(E(Void)),
                    Ability(R(Void)),
                    Ability(Q(Void)),
                    Ability(E(Void)),
                    Attack,
                    Ability(Q(Void)),
                    Attack,
                    Ability(Q(Void)),
                    Ability(W(Max)),
                ],
                &[
                    Ability(R(Void)),
                    Ability(Q(Void)),
                    Attack,
                    Ability(E(Void)),
                    Ability(E(Void)),
                    Attack,
                    Ability(Q(Void)),
                    Attack,
                    Ability(Q(Void)),
                ],
                &[
                    Ability(R(Void)),
                    Ability(Q(Void)),
                    Attack,
                    Ability(E(Void)),
                    Ability(E(Void)),
                    Attack,
                    Ability(Q(Void)),
                    Attack,
                    Ability(Q(Void)),
                    Attack,
                ],
                &[
                    Ability(E(Void)),
                    Ability(R(Void)),
                    Ability(Q(Void)),
                    Attack,
                    Ability(E(Void)),
                    Ability(Q(Void)),
                    Ability(Q(Void)),
                    Attack,
                ],
                &[
                    Ability(E(Void)),
                    Ability(E(Void)),
                    Ability(Q(Void)),
                    Attack,
                    Ability(R(Void)),
                    Attack,
                    Ability(Q(Void)),
                    Attack,
                    Ability(Q(Void)),
                    Attack,
                ],
                &[
                    Ability(E(Void)),
                    Ability(E(Void)),
                    Ability(Q(Void)),
                    Attack,
                    Ability(Q(Void)),
                    Attack,
                ],
            ])?
            .end()
    }
}
