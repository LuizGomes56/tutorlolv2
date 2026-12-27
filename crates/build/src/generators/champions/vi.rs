use super::*;

impl Generator for Vi {
    fn generate(&mut self) -> MayFail {
        self.take("Minimum Physical Damage", Q(Min))?
            .take("Maximum Physical Damage", Q(Max))?
            .take("Bonus Physical Damage", W(Void))?
            .trigger(W(Void), Trigger::NthHit(3))
            .take("Physical Damage", E(Void))?
            .role(E(Void), AttackRole::IsAttack)
            .take("Physical Damage", R(Void))?
            .damage_type(Q(Min), Physical)
            .damage_type(Q(Max), Physical)
            .damage_type(E(Void), Physical)
            .limit(W(Void), Limit::damage(CapPart::Bonus))?
            .combos([
                &[
                    Ability(Q(Max)),
                    Attack,
                    Ability(E(Void)),
                    Attack,
                    Ability(R(Void)),
                    Attack,
                    Ability(E(Void)),
                    Attack,
                ],
                &[
                    Ability(Q(Max)),
                    Attack,
                    Ability(E(Void)),
                    Attack,
                    Ability(E(Void)),
                    Attack,
                    Ability(R(Void)),
                ],
                &[Ability(Q(Max)), Ability(R(Void))],
                &[
                    Ability(R(Void)),
                    Attack,
                    Ability(E(Void)),
                    Attack,
                    Ability(Q(Max)),
                    Attack,
                    Ability(E(Void)),
                    Attack,
                ],
                &[
                    Attack,
                    Ability(E(Void)),
                    Attack,
                    Ability(R(Void)),
                    Attack,
                    Ability(E(Void)),
                    Ability(Q(Max)),
                    Attack,
                    Attack,
                ],
                &[
                    Attack,
                    Ability(E(Void)),
                    Attack,
                    Ability(Q(Max)),
                    Attack,
                    Ability(E(Void)),
                    Attack,
                ],
                &[Ability(Q(Max)), Attack, Ability(E(Void)), Attack, Attack],
            ])?
            .end()
    }
}
