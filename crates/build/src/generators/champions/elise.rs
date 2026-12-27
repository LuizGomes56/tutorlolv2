use super::*;

impl Generator for Elise {
    fn generate(&mut self) -> MayFail {
        // Its damage grows with the rank of R
        self.take_nth("Innate - Spider Form", 0, P(Void))?
            .damage_type(P(Void), Magic)
            .comment(P(Void), "Bonus magic damage on-hit in Spider Form")
            .take_in("Venomous Bite", "Magic Damage", Q(_1))?
            .take_in("Neurotoxin", "Magic Damage", Q(_2))?
            .take("Magic Damage", W(Void))?
            .insert_pet(R(Void), "Spiderling")?
            .role(Q(_1), AttackRole::AppliesOnhit)
            // Its label caps the whole damage, but its text the part of the target's health.
            // The base damage alone goes above the cap
            .limit(Q(_1), Limit::health(CapPart::Damage))?
            .limit(Q(_2), Limit::health(CapPart::Damage))?
            // In Spider Form
            .trigger(P(Void), Trigger::WhileActive)
            .combos([
                &[
                    Ability(W(Void)),
                    Ability(P(Void)),
                    Ability(R(Void)),
                    Attack,
                    Ability(Q(_1)),
                    Ability(P(Void)),
                    Ability(Q(_2)),
                    Attack,
                ],
                &[
                    Ability(W(Void)),
                    Ability(P(Void)),
                    Ability(R(Void)),
                    Attack,
                    Ability(Q(_1)),
                    Attack,
                ],
                &[
                    Attack,
                    Ability(W(Void)),
                    Ability(Q(_2)),
                    Ability(P(Void)),
                    Ability(R(Void)),
                    Ability(Q(_1)),
                    Attack,
                    Attack,
                ],
                &[
                    Ability(W(Void)),
                    Ability(Q(_2)),
                    Ability(P(Void)),
                    Ability(R(Void)),
                    Ability(Q(_1)),
                    Attack,
                    Attack,
                ],
                &[
                    Attack,
                    Ability(Q(_2)),
                    Ability(W(Void)),
                    Attack,
                    Ability(P(Void)),
                    Ability(R(Void)),
                    Ability(Q(_1)),
                    Attack,
                ],
                &[
                    Ability(W(Void)),
                    Ability(Q(_2)),
                    Attack,
                    Ability(P(Void)),
                    Ability(R(Void)),
                    Ability(Q(_1)),
                    Attack,
                    Attack,
                ],
                &[Ability(P(Void)), Ability(R(Void)), Ability(Q(_1)), Attack],
            ])?
            .end()
    }
}
