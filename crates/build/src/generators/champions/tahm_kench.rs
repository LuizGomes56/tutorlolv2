use super::*;

impl Generator for TahmKench {
    fn generate(&mut self) -> MayFail {
        self.take_nth("Innate", 0, P(Void))?
            .edit(P(Void), Formula::stop_at_last_level)
            .trigger(P(Void), Trigger::EveryHit)
            .take("Magic Damage", Q(Min))?
            .edit(Q(Min), Formula::stop_at_last_level)
            // The model already includes An Acquired Taste in Q.
            .derive(Q(Max), Q(Min), |q| q)?
            .take("Magic Damage", W(Void))?
            .take("Magic Damage", R(Void))?
            .comment(Q(Max), "Damage Including Passive")
            .combos([
                &[Ability(R(Void)), Ability(W(Void))],
                &[
                    Ability(W(Void)),
                    Ability(R(Void)),
                    Attack,
                    Attack,
                    Attack,
                    Ability(Q(Max)),
                ],
                &[
                    Attack,
                    Attack,
                    Attack,
                    Ability(Q(Max)),
                    Ability(W(Void)),
                    Attack,
                ],
                &[
                    Ability(Q(Min)),
                    Ability(W(Void)),
                    Attack,
                    Attack,
                    Attack,
                    Ability(R(Void)),
                    Attack,
                    Attack,
                    Attack,
                    Ability(Q(Min)),
                ],
                &[
                    Ability(W(Void)),
                    Attack,
                    Attack,
                    Attack,
                    Ability(Q(Max)),
                    Attack,
                ],
                &[Attack, Attack, Attack, Ability(Q(Max)), Attack],
            ])?
            .end()
    }
}
