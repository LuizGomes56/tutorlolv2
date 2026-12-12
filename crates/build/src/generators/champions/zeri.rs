use super::*;

impl Generator for Zeri {
    fn generate(&mut self) -> MayFail {
        self.take_nth("Innate", 0, P(Min))?
            .take_nth("Innate", 2, P(Max))?
            .damage_type(P(Max), Magic)
            .take("Total Critical Strike Damage", Q(_1))?
            .role(Q(_1), AttackRole::IsAttack)
            .take("Physical Damage per Hit", Q(Min))?
            .role(Q(Min), AttackRole::IsAttack)
            .take("Total Physical Damage", Q(Max))?
            .role(Q(Max), AttackRole::IsAttack)
            .take("Physical Damage", W(Void))?
            .take("Critical Strike Damage", W(_1))?
            .take("Infinity Edge Damage", W(_2))?
            .take("Total Infinity Edge Damage", Q(_2))?
            .role(Q(_2), AttackRole::IsAttack)
            .take("Burst Fire Bonus Magic Damage", E(Void))?
            .take("Magic Damage", R(Void))?
            .damage_type(R(Void), Magic)
            .comment(P(Min), "Uncharged basic attack")
            .comment(P(Max), "Fully charged basic attack")
            .combos([
                &[
                    Ability(E(Void)),
                    Ability(W(Void)),
                    Ability(R(Void)),
                    Ability(Q(Max)),
                    Ability(Q(Max)),
                    Ability(Q(Max)),
                    Attack,
                ],
                &[
                    Ability(W(Void)),
                    Ability(E(Void)),
                    Ability(R(Void)),
                    Ability(Q(Max)),
                    Attack,
                    Ability(Q(Max)),
                    Ability(Q(Max)),
                    Ability(Q(Max)),
                    Attack,
                ],
                &[
                    Ability(R(Void)),
                    Ability(Q(Max)),
                    Attack,
                    Ability(E(Void)),
                    Attack,
                    Ability(Q(Max)),
                    Ability(Q(Max)),
                    Ability(Q(Max)),
                    Attack,
                    Ability(W(Void)),
                ],
                &[
                    Ability(Q(Max)),
                    Ability(E(Void)),
                    Ability(R(Void)),
                    Ability(Q(Max)),
                    Ability(Q(Max)),
                    Ability(Q(Max)),
                    Attack,
                    Ability(Q(Max)),
                ],
                &[
                    Ability(Q(Max)),
                    Attack,
                    Ability(E(Void)),
                    Ability(Q(Max)),
                    Attack,
                ],
                &[
                    Ability(E(Void)),
                    Ability(W(Void)),
                    Ability(Q(Max)),
                    Ability(Q(Max)),
                    Ability(Q(Max)),
                    Attack,
                ],
                &[
                    Ability(Q(Max)),
                    Attack,
                    Ability(W(Void)),
                    Attack,
                    Ability(Q(Max)),
                    Attack,
                ],
                &[
                    Ability(Q(Max)),
                    Attack,
                    Ability(E(Void)),
                    Ability(W(Void)),
                    Ability(Q(Max)),
                    Attack,
                    Ability(Q(Max)),
                ],
            ])?
            .end()
    }
}
