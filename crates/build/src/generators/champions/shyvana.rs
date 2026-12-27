use super::*;

impl Generator for Shyvana {
    fn generate(&mut self) -> MayFail {
        let monsters = self.bonus_against(Key::Q, "monsters")?;

        self.take("Area Physical Damage", Q(Void))?
            .take("True Damage", Q(_1))?
            // On-hit damage of basic attacks
            .take("Passive", Q(_2))?
            .damage_type(Q(_2), Magic)
            .limit(Q(_2), Limit::damage(CapPart::Damage).minimum())?
            .limit(Q(_2), Limit::damage(CapPart::Damage))?
            .trigger(Q(_2), Trigger::EveryHit)
            .comment(Q(_2), "Bonus magic damage on-hit")
            .take("Magic Damage", W(Void))?
            .take("Magic Damage", E(Void))?
            .take("Subsequent Explosion Damage", E(Min))?
            .take("Increased/Explosion Magic Damage", E(Max))?
            .take_nth("Dragon Form Bonus", 3, E(_1))?
            .comment(E(_1), "Scorched field, total damage")
            .take("Magic Damage", R(Void))?
            .damage_type(Q(Void), Physical)
            .damage_type(Q(_1), True)
            .edit(Q(Void), |q| f![q + monsters])
            .combos([
                &[
                    Ability(R(Void)),
                    Ability(E(Void)),
                    Ability(Q(Void)),
                    Ability(E(Void)),
                    Attack,
                ],
                &[
                    Ability(W(Void)),
                    Ability(E(Void)),
                    Ability(Q(Void)),
                    Ability(E(Void)),
                    Attack,
                ],
                &[
                    Ability(W(Void)),
                    Attack,
                    Ability(E(Void)),
                    Ability(Q(Void)),
                    Ability(E(Void)),
                    Attack,
                    Attack,
                ],
                &[
                    Ability(E(Void)),
                    Ability(W(Void)),
                    Attack,
                    Ability(Q(Void)),
                    Attack,
                ],
                &[
                    Ability(W(Void)),
                    Ability(R(Void)),
                    Ability(E(Void)),
                    Ability(Q(Void)),
                    Ability(E(Void)),
                    Attack,
                ],
                &[
                    Ability(R(Void)),
                    Ability(E(Void)),
                    Ability(W(Void)),
                    Attack,
                    Ability(Q(Void)),
                    Attack,
                ],
            ])?
            .end()
    }
}
