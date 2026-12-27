use super::*;

impl Generator for Jayce {
    fn generate(&mut self) -> MayFail {
        let monsters = self.bonus_against(Key::Q, "monsters")?;

        self.take_in("To the Skies!", "Physical Damage", Q(_1))?
            .take_in("Shock Blast", "Physical Damage", Q(Min))?
            .take("Increased Damage", Q(Max))?
            .take("Magic Damage Per Tick", W(Min))?
            .take("Physical Damage", W(_1Min))?
            .take("Total Magic Damage", W(Max))?
            .take("Total Physical Damage", W(_1Max))?
            .take("Magic Damage", E(Void))?
            // Of the `Active` values of R: the resistances Mercury Cannon reduces, then
            // those Mercury Hammer grants and its empowered attack
            .take_nth("Active", 2, R(Void))?
            .damage_type(R(Void), Magic)
            .role(R(Void), AttackRole::EmpowersAttack)
            .comment(R(Void), "First basic attack as Mercury Hammer")
            .comment(Q(Min), "Shock Blast")
            .comment(Q(Max), "Shock Blast through Acceleration Gate")
            .comment(Q(_1), "To the Skies!")
            .damage_type(Q(Min), Physical)
            .damage_type(Q(Max), Physical)
            .damage_type(Q(_1), Physical)
            .damage_type(W(_1Min), Physical)
            .damage_type(W(_1Max), Physical)
            .limit(E(Void), Limit::damage(CapPart::Damage))?
            .edit(Q(_1), |q| f![q + monsters])
            .edit(Q(Min), |q| f![q + monsters])
            .edit(Q(Max), |q| f![q + monsters])
            .role(W(_1Min), AttackRole::IsAttack)
            .combos([
                &[
                    Ability(W(_1Min)),
                    Ability(W(_1Min)),
                    Ability(W(_1Min)),
                    Ability(R(Void)),
                    Attack,
                    Ability(E(Void)),
                    Attack,
                ],
                &[Ability(Q(Max)), Attack, Ability(E(Void))],
                &[
                    Ability(Q(Max)),
                    Attack,
                    Ability(W(_1Min)),
                    Ability(W(_1Min)),
                    Ability(W(_1Min)),
                    Ability(Q(_1)),
                    Ability(W(Max)),
                    Ability(R(Void)),
                    Attack,
                    Ability(E(Void)),
                ],
                &[
                    Ability(Q(Max)),
                    Ability(Q(_1)),
                    Ability(R(Void)),
                    Attack,
                    Ability(E(Void)),
                ],
                &[
                    Attack,
                    Ability(Q(Min)),
                    Ability(Q(_1)),
                    Ability(R(Void)),
                    Attack,
                    Ability(E(Void)),
                ],
            ])?
            .end()
    }
}
