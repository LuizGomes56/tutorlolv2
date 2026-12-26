use super::*;

impl Generator for Quinn {
    fn generate(&mut self) -> MayFail {
        let p_monsters = self.bonus_against(Key::P, "monsters")?;
        let q_monsters = self.ratio_against(Key::Q, "monsters")?;

        self.take("Innate", P(Void))?
            .take("Physical Damage", Q(Void))?
            .take("Physical damage", E(Void))?
            .take("Physical Damage", R(Void))?
            .edit(P(Void), |p| f![p + p_monsters])
            .edit(Q(Void), |q| f![q * q_monsters])
            .combos([
                &[
                    Ability(R(Void)),
                    Attack,
                    Ability(Q(Void)),
                    Attack,
                    Ability(E(Void)),
                    Attack,
                    Attack,
                    Attack,
                ],
                &[
                    Ability(E(Void)),
                    Attack,
                    Attack,
                    Ability(Q(Void)),
                    Attack,
                    Attack,
                    Attack,
                ],
                &[Ability(E(Void)), Attack, Ability(Q(Void))],
                &[
                    Ability(R(Void)),
                    Attack,
                    Ability(E(Void)),
                    Attack,
                    Ability(Q(Void)),
                    Attack,
                    Attack,
                    Attack,
                ],
                &[
                    Ability(R(Void)),
                    Ability(E(Void)),
                    Attack,
                    Ability(Q(Void)),
                    Attack,
                    Attack,
                    Attack,
                ],
                &[
                    Ability(E(Void)),
                    Attack,
                    Ability(Q(Void)),
                    Attack,
                    Attack,
                    Attack,
                ],
                &[
                    Ability(Q(Void)),
                    Attack,
                    Ability(E(Void)),
                    Attack,
                    Attack,
                    Attack,
                ],
            ])?
            .end()
    }
}
