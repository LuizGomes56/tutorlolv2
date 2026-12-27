use super::*;

impl Generator for Shaco {
    fn generate(&mut self) -> MayFail {
        let monsters = self
            .value("Bonus Monster Damage", Key::W)?
            .against(Monsters, Formula::Const(0.0));

        self.take("Innate", P(Void))?
            .take("Bonus Physical Damage", Q(Void))?
            .take("Magic Damage", W(Min))?
            .take("Increased Damage", W(Max))?
            .take("Magic Damage", E(Min))?
            .take("Increased Damage", E(Max))?
            .take_nth("Backstab Bonus", 0, E(_1Min))?
            .take_nth("Backstab Bonus", 1, E(_1Max))?
            .comment(E(_1Min), "Bonus damage from behind")
            .comment(E(_1Max), "Bonus damage from behind to low health targets")
            .take("Magic Damage", R(Void))?
            .take("Modified Magic Damage", R(Min))?
            .take("Increased Modified Damage", R(Max))?
            .damage_type(Q(Void), Physical)
            .edit(W(Min), |w| f![w + monsters])
            .edit(W(Max), |w| f![w + monsters])
            .role(P(Void), AttackRole::EmpowersAttack)
            .role(Q(Void), AttackRole::EmpowersAttack)
            .combos([
                &[
                    Ability(R(Void)),
                    Ability(R(Void)),
                    Ability(W(Max)),
                    Ability(Q(Void)),
                    Ability(P(Void)),
                    Attack,
                    Attack,
                    Attack,
                    Ability(E(Min)),
                ],
                &[
                    Ability(R(Void)),
                    Ability(R(Void)),
                    Ability(Q(Void)),
                    Ability(P(Void)),
                    Attack,
                    Attack,
                    Ability(W(Max)),
                    Attack,
                    Ability(E(Min)),
                    Attack,
                ],
                &[
                    Ability(R(Void)),
                    Ability(R(Void)),
                    Ability(R(Void)),
                    Ability(W(Max)),
                    Ability(Q(Void)),
                    Ability(P(Void)),
                    Attack,
                    Attack,
                    Attack,
                    Ability(E(Min)),
                ],
                &[
                    Ability(E(Min)),
                    Attack,
                    Attack,
                    Ability(R(Void)),
                    Ability(R(Void)),
                    Ability(W(Max)),
                    Ability(Q(Void)),
                    Ability(P(Void)),
                    Attack,
                    Attack,
                ],
                &[
                    Ability(Q(Void)),
                    Ability(P(Void)),
                    Attack,
                    Ability(R(Void)),
                    Attack,
                    Attack,
                    Ability(E(Min)),
                ],
                &[
                    Ability(W(Max)),
                    Ability(R(Void)),
                    Ability(Q(Void)),
                    Ability(P(Void)),
                    Attack,
                    Attack,
                    Attack,
                    Ability(E(Min)),
                ],
                &[
                    Ability(W(Max)),
                    Ability(Q(Void)),
                    Ability(P(Void)),
                    Attack,
                    Attack,
                    Attack,
                    Ability(E(Min)),
                ],
                &[Ability(E(Min)), Ability(Q(Void)), Ability(P(Void)), Attack],
            ])?
            .end()
    }
}
