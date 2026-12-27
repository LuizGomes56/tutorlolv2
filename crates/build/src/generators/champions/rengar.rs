use super::*;

impl Generator for Rengar {
    fn generate(&mut self) -> MayFail {
        let monsters = self
            .value("Active", Key::W)?
            .against(Monsters, Formula::Const(0.0));

        self.take("Additional Physical Damage", Q(Void))?
            .map_change(Q(Void), "Base damage")?
            .map_change(Q(Void), "AD ratio")?
            .map_change(Q(Void), "Unempowered AD ratio")?
            .take("Magic Damage", W(Void))?
            .map_change(W(Void), "Base damage")?
            .map_change(W(Void), "AP ratio")?
            .take("Physical Damage", E(Void))?
            .take_nth("Ferocity Bonus", 0, Q(_1))?
            .map_change(Q(_1), "Empowered AD ratio")?
            .take("Ferocity Bonus", W(_1))?
            .map_change(W(_1), "Empowered AP ratio")?
            .take("Ferocity Bonus", E(_1))?
            .comment(Q(_1), "Bonus Physical Damage with 4 Ferocity")
            .comment(W(_1), "Magic Damage with 4 Ferocity")
            .comment(E(_1), "Physical Damage with 4 Ferocity")
            .take("Active", R(Void))?
            .damage_type(R(Void), Physical)
            .role(R(Void), AttackRole::EmpowersAttack)
            .comment(R(Void), "Additional damage of the leap")
            .edit(W(_1), |w| f![w + monsters])
            .map_change(E(Void), "Bonus AD ratio")?
            .edit(W(Void), |w| f![w + monsters])
            .role(Q(Void), AttackRole::EmpowersAttack)
            .role(Q(_1), AttackRole::EmpowersAttack)
            .combos([
                &[
                    Ability(R(Void)),
                    Ability(Q(Void)),
                    Attack,
                    Ability(E(Void)),
                    Ability(W(Void)),
                    Ability(Q(_1)),
                    Attack,
                    Attack,
                    Attack,
                ],
                &[
                    Ability(R(Void)),
                    Attack,
                    Ability(E(Void)),
                    Ability(W(Void)),
                    Ability(Q(Void)),
                    Attack,
                    Ability(E(_1)),
                    Attack,
                ],
                &[
                    Attack,
                    Attack,
                    Ability(E(Void)),
                    Ability(W(Void)),
                    Ability(Q(Void)),
                    Attack,
                    Ability(E(Void)),
                ],
                &[
                    Ability(E(Void)),
                    Ability(W(Void)),
                    Ability(R(Void)),
                    Ability(Q(Void)),
                    Attack,
                    Ability(E(Void)),
                    Attack,
                    Ability(Q(_1)),
                ],
                &[
                    Attack,
                    Ability(E(Void)),
                    Ability(W(Void)),
                    Ability(E(Void)),
                    Ability(Q(Void)),
                    Attack,
                ],
                &[
                    Attack,
                    Ability(E(Void)),
                    Ability(W(Void)),
                    Ability(Q(Void)),
                    Attack,
                    Ability(Q(_1)),
                    Attack,
                ],
                &[
                    Attack,
                    Ability(E(Void)),
                    Ability(W(Void)),
                    Ability(Q(Void)),
                    Attack,
                    Attack,
                    Ability(Q(Void)),
                    Attack,
                ],
                &[
                    Ability(E(Void)),
                    Attack,
                    Ability(W(Void)),
                    Ability(W(_1)),
                    Ability(Q(Void)),
                    Attack,
                ],
            ])?
            .end()
    }
}
