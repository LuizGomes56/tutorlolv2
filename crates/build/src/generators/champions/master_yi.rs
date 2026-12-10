use super::*;

impl Generator for MasterYi {
    fn generate(&mut self) -> MayFail {
        self.take("Innate", P(Void))?
            .damage_type(P(Void), Physical)
            .comment(P(Void), "Second strike")
            .trigger(P(Void), Trigger::NthOnhit(4))
            .take("Primary Physical Damage", Q(Min))?
            .take("Maximum Single-Target Damage", Q(Max))?
            .take("Reduced Damage per hit", Q(_1))?
            .take("Bonus True Damage", E(Void))?
            .trigger(E(Void), Trigger::WhileActive)
            .combos([
                &[
                    Ability(E(Void)),
                    Ability(Q(Max)),
                    Attack,
                    Attack,
                    Attack,
                    Ability(E(Void)),
                    Attack,
                    Attack,
                ],
                &[
                    Attack,
                    Ability(E(Void)),
                    Attack,
                    Attack,
                    Ability(Q(Max)),
                    Ability(E(Void)),
                    Attack,
                    Attack,
                ],
                &[
                    Ability(E(Void)),
                    Attack,
                    Attack,
                    Attack,
                    Ability(E(Void)),
                    Attack,
                    Ability(Q(Max)),
                    Attack,
                ],
                &[
                    Ability(E(Void)),
                    Attack,
                    Attack,
                    Attack,
                    Ability(Q(Max)),
                    Ability(E(Void)),
                    Attack,
                ],
            ])?
            .end()
    }
}
