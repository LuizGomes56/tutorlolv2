use super::*;

impl Generator for XinZhao {
    fn generate(&mut self) -> MayFail {
        // A percentage by level, up to level 16
        let minions = self
            .value_nth("Active", 1, Key::W)?
            .stop_at_last_level()
            .times(0.01)
            .against(Minions, Formula::Const(1.0));

        let reduced = |w| f![w * minions];
        let q_attacks = self.empowered_attacks(Key::Q, "Active")?;

        self.take_nth("Innate", 0, P(Void))?
            .comment(P(Void), "Determination third stack bonus damage")
            .trigger(P(Void), Trigger::NthHit(3))
            .take("Bonus Physical Damage", Q(Min))?
            .trigger(Q(Min), Trigger::NextAttacks(q_attacks))
            .take("Total Bonus Physical Damage", Q(Max))?
            .take("Slash Total Physical Damage", W(Min))?
            .take("Total Physical Damage", W(Max))?
            .take("Thrust Physical Damage", W(_1))?
            .take("Magic Damage", E(Void))?
            .take("Physical Damage", R(Void))?
            .limit(R(Void), Limit::damage(CapPart::Damage))?
            .edit(W(Min), reduced)
            .edit(W(Max), reduced)
            .edit(W(_1), reduced)
            .combos([
                &[
                    Ability(R(Void)),
                    Ability(E(Void)),
                    Ability(Q(Min)),
                    Attack,
                    Attack,
                    Attack,
                    Ability(W(Max)),
                    Attack,
                ],
                &[Ability(E(Void)), Attack, Ability(R(Void)), Attack],
                &[
                    Ability(E(Void)),
                    Attack,
                    Ability(Q(Min)),
                    Attack,
                    Attack,
                    Attack,
                    Ability(W(Max)),
                    Attack,
                    Ability(R(Void)),
                    Attack,
                ],
                &[
                    Attack,
                    Ability(Q(Min)),
                    Attack,
                    Attack,
                    Attack,
                    Ability(E(Void)),
                    Attack,
                    Ability(W(Max)),
                    Attack,
                ],
                &[
                    Ability(E(Void)),
                    Attack,
                    Ability(W(Max)),
                    Attack,
                    Ability(Q(Min)),
                    Attack,
                    Attack,
                    Attack,
                ],
                &[
                    Ability(E(Void)),
                    Ability(Q(Min)),
                    Attack,
                    Attack,
                    Attack,
                    Ability(W(Max)),
                    Attack,
                ],
            ])?
            .end()
    }
}
