use super::*;

impl Generator for RekSai {
    fn generate(&mut self) -> MayFail {
        let [attacks] = self
            .description_in(Key::Q, "Queen's Wrath", "Active")?
            .capture(regex!(r"for up to (\d+) total empowered attacks"))?;

        self.take("Magic Damage", Q(_1))?
            .take("Bonus Physical Damage", Q(Min))?
            .take("Total Bonus Physical Damage", Q(Max))?
            .take("Magic Damage", W(Void))?
            .map_change(W(Void), "{{ai|Unburrow|Rek'Sai}} base damage")?
            .map_change(W(Void), "{{ai|Unburrow|Rek'Sai}} AP ratio")?
            .take("Physical Damage", E(Void))?
            .take("True Damage", E(_1))?
            .take("Physical Damage", R(Void))?
            .comment(Q(_1), "Prey Seeker while burrowed")
            .damage_type(E(_1), True)
            .trigger(Q(Min), Trigger::NextAttacks(attacks as u8))
            .combos([
                &[
                    Ability(E(Void)),
                    Ability(W(Void)),
                    Attack,
                    Ability(Q(Min)),
                    Attack,
                    Ability(E(Void)),
                    Attack,
                ],
                &[
                    Ability(Q(_1)),
                    Ability(E(Void)),
                    Ability(W(Void)),
                    Attack,
                    Ability(Q(Min)),
                    Attack,
                    Ability(E(Void)),
                    Attack,
                ],
                &[
                    Ability(Q(_1)),
                    Ability(R(Void)),
                    Attack,
                    Ability(Q(Min)),
                    Attack,
                    Ability(E(Void)),
                    Attack,
                ],
                &[
                    Ability(E(Void)),
                    Ability(Q(_1)),
                    Ability(W(Void)),
                    Attack,
                    Ability(Q(Min)),
                    Attack,
                    Attack,
                    Ability(E(Void)),
                    Attack,
                    Ability(R(Void)),
                ],
                &[Attack, Ability(Q(Min)), Attack, Attack, Ability(E(Void))],
                &[
                    Ability(Q(_1)),
                    Ability(W(Void)),
                    Attack,
                    Ability(Q(Min)),
                    Attack,
                    Attack,
                    Ability(E(Void)),
                    Ability(R(Void)),
                ],
                &[
                    Ability(Q(_1)),
                    Ability(W(Void)),
                    Attack,
                    Ability(Q(Min)),
                    Attack,
                    Attack,
                    Ability(E(Void)),
                    Attack,
                ],
            ])?
            .end()
    }
}
