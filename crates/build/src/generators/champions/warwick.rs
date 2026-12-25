use super::*;

impl Generator for Warwick {
    fn generate(&mut self) -> MayFail {
        self.take_nth("Innate", 0, P(Void))?
            .take("Magic Damage", Q(Void))?
            .take("Total Magic Damage", R(Void))?
            .role(Q(Void), AttackRole::AppliesOnhit)
            .trigger(P(Void), Trigger::EveryHit)
            .limit(Q(Void), Limit::damage(CapPart::Damage))?
            .combos([
                &[Ability(Q(Void)), Attack, Ability(R(Void))],
                &[
                    Attack,
                    Attack,
                    Attack,
                    Attack,
                    Ability(Q(Void)),
                    Attack,
                    Ability(R(Void)),
                ],
                &[Ability(R(Void)), Attack, Ability(Q(Void)), Attack],
                &[Attack, Ability(Q(Void)), Attack, Attack, Attack],
            ])?
            .end()
    }
}
