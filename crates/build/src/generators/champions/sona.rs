use super::*;

impl Generator for Sona {
    fn generate(&mut self) -> MayFail {
        self.take_nth("Innate - Power Chord", 0, P(Void))?
            .take_nth("Innate - Power Chord", 1, P(_1))?
            .comment(P(_1), "Staccato: Power Chord after Hymn of Valor")
            .take("Bonus Magic Damage", Q(Void))?
            .take("Magic Damage", Q(_1))?
            .take("Magic Damage", R(Void))?
            .role(P(Void), AttackRole::EmpowersAttack)
            .role(P(_1), AttackRole::EmpowersAttack)
            .role(Q(Void), AttackRole::EmpowersAttack)
            .combos([
                &[
                    Ability(R(Void)),
                    Ability(Q(_1)),
                    Ability(Q(Void)),
                    Ability(P(_1)),
                    Attack,
                    Attack,
                    Attack,
                    Attack,
                ],
                &[
                    Ability(R(Void)),
                    Ability(Q(_1)),
                    Ability(Q(Void)),
                    Ability(P(_1)),
                    Attack,
                    Attack,
                ],
                &[
                    Attack,
                    Ability(Q(_1)),
                    Ability(Q(Void)),
                    Ability(P(_1)),
                    Attack,
                ],
                &[
                    Ability(R(Void)),
                    Ability(Q(_1)),
                    Ability(Q(Void)),
                    Ability(P(_1)),
                    Attack,
                ],
                &[Ability(Q(_1)), Ability(Q(Void)), Ability(P(_1)), Attack],
            ])?
            .end()
    }
}
