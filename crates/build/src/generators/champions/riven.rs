use super::*;

impl Generator for Riven {
    fn generate(&mut self) -> MayFail {
        let monsters = self.bonus_against(Key::P, "monsters")?;

        // The first cast of R, before Wind Slash
        let blade = self.value_nth("Active", 0, Key::R)?;

        self.attack_damage_buff(R(Void), blade)
            .take_nth("Innate", 0, P(Void))?
            .edit(P(Void), |p| f![p + monsters])
            .take("Physical Damage", Q(Min))?
            .take("Total Physical Damage", Q(Max))?
            .take("Physical Damage", W(Void))?
            .take("Maximum Physical Damage", R(Max))?
            .take("Minimum Physical Damage", R(Min))?
            .damage_type(P(Void), Physical)
            .damage_type(Q(Min), Physical)
            .damage_type(Q(Max), Physical)
            .damage_type(W(Void), Physical)
            .damage_type(R(Min), Physical)
            .damage_type(R(Max), Physical)
            .role(P(Void), AttackRole::EmpowersAttack)
            .combos([
                &[
                    Ability(P(Void)),
                    Attack,
                    Ability(W(Void)),
                    Ability(Q(Min)),
                    Ability(P(Void)),
                    Attack,
                    Ability(Q(Min)),
                    Ability(P(Void)),
                    Attack,
                    Ability(Q(Min)),
                    Ability(P(Void)),
                    Attack,
                ],
                &[
                    Ability(R(Void)),
                    Ability(P(Void)),
                    Attack,
                    Ability(W(Void)),
                    Ability(Q(Min)),
                    Ability(P(Void)),
                    Attack,
                    Ability(R(Min)),
                    Ability(Q(Min)),
                ],
                &[
                    Ability(Q(Min)),
                    Ability(Q(Min)),
                    Ability(R(Void)),
                    Ability(Q(Min)),
                    Ability(P(Void)),
                    Attack,
                    Ability(R(Min)),
                    Ability(W(Void)),
                ],
                &[
                    Attack,
                    Ability(Q(Min)),
                    Ability(P(Void)),
                    Attack,
                    Ability(Q(Min)),
                    Ability(P(Void)),
                    Attack,
                    Ability(Q(Min)),
                    Ability(P(Void)),
                    Attack,
                    Ability(W(Void)),
                ],
                &[
                    Attack,
                    Ability(Q(Min)),
                    Ability(P(Void)),
                    Attack,
                    Ability(Q(Min)),
                    Ability(P(Void)),
                    Attack,
                    Ability(Q(Min)),
                    Ability(P(Void)),
                    Attack,
                ],
                &[Ability(W(Void)), Ability(Q(Max))],
                &[Ability(R(Void)), Ability(R(Max)), Ability(Q(Max))],
                &[Ability(R(Void)), Ability(R(Max)), Ability(W(Void))],
            ])?
            .end()
    }
}
