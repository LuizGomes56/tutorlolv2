use super::*;

impl Generator for Olaf {
    fn generate(&mut self) -> MayFail {
        let monsters = self
            .value("Monster Bonus Physical Damage", Key::Q)?
            .against(Monsters, Formula::Const(0.0));

        let ragnarok = self.value("Bonus Attack Damage", Key::R)?;

        self.attack_damage_buff(R(Void), ragnarok)
            .take("Physical Damage", Q(Void))?
            .take("True Damage", E(Void))?
            .edit(Q(Void), |q| f![q + monsters])
            .combos([
                &[
                    Ability(Q(Void)),
                    Ability(R(Void)),
                    Attack,
                    Ability(E(Void)),
                    Attack,
                    Ability(Q(Void)),
                    Attack,
                    Attack,
                ],
                &[
                    Ability(Q(Void)),
                    Ability(Q(Void)),
                    Attack,
                    Attack,
                    Ability(Q(Void)),
                    Attack,
                    Attack,
                    Ability(Q(Void)),
                    Ability(Q(Void)),
                ],
                &[
                    Ability(Q(Void)),
                    Ability(R(Void)),
                    Ability(E(Void)),
                    Attack,
                    Ability(Q(Void)),
                    Attack,
                ],
                &[
                    Ability(R(Void)),
                    Ability(Q(Void)),
                    Ability(E(Void)),
                    Attack,
                    Attack,
                    Ability(Q(Void)),
                    Attack,
                ],
                &[
                    Ability(Q(Void)),
                    Ability(E(Void)),
                    Attack,
                    Attack,
                    Ability(Q(Void)),
                    Attack,
                ],
                &[
                    Ability(E(Void)),
                    Attack,
                    Ability(Q(Void)),
                    Attack,
                    Attack,
                    Ability(Q(Void)),
                    Attack,
                ],
                &[
                    Ability(Q(Void)),
                    Ability(E(Void)),
                    Attack,
                    Ability(Q(Void)),
                    Attack,
                ],
            ])?
            .end()
    }
}
