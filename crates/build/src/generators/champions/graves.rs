use super::*;

impl Generator for Graves {
    fn generate(&mut self) -> MayFail {
        // How many pellets of an attack hit depends on the distance to the target
        self.take_nth("Innate - 12-Gauge", 0, P(Min))?
            .take_nth("Innate - 12-Gauge", 2, P(Max))?
            .damage_type(P(Min), Physical)
            .damage_type(P(Max), Physical)
            .role(P(Min), AttackRole::IsAttack)
            .role(P(Max), AttackRole::IsAttack)
            .comment(P(Min), "Basic attack that hits with one pellet")
            .comment(P(Max), "Basic attack that hits with every pellet")
            .take_nth("Physical Damage", 1, Q(Min))?
            .take("Total Physical Damage", Q(Max))?
            .take("Magic Damage", W(Void))?
            .take("Physical Damage", R(Void))?
            .take("Reduced Damage", R(_1))?
            .combos([
                &[
                    Ability(W(Void)),
                    Attack,
                    Ability(Q(Max)),
                    Attack,
                    Ability(R(Void)),
                    Attack,
                ],
                &[
                    Ability(W(Void)),
                    Ability(Q(Max)),
                    Ability(R(Void)),
                    Attack,
                    Attack,
                    Attack,
                ],
                &[Ability(Q(Max)), Attack, Ability(R(Void))],
                &[Ability(W(Void)), Ability(Q(Max)), Ability(R(Void))],
                &[
                    Ability(W(Void)),
                    Attack,
                    Ability(Q(Max)),
                    Attack,
                    Ability(R(Void)),
                ],
                &[
                    Ability(W(Void)),
                    Ability(Q(Max)),
                    Attack,
                    Attack,
                    Ability(R(Void)),
                    Attack,
                ],
                &[Ability(W(Void)), Attack, Ability(Q(Max)), Attack, Attack],
                &[Attack, Attack, Ability(Q(Max)), Attack],
                &[Ability(W(Void)), Attack, Attack, Ability(Q(Max)), Attack],
            ])?
            .end()
    }
}
