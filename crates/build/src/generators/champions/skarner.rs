use super::*;

impl Generator for Skarner {
    fn generate(&mut self) -> MayFail {
        let slam = self.value("Active", Key::Q)?;

        self.take_nth("Innate", 0, P(Void))?
            .take("Bonus Physical Damage per Hit", Q(Min))?
            .map_change(Q(Min), "''Shattered Earth'' base damage")?
            .take("Total Bonus Physical Damage", Q(Max))?
            .take("Physical Damage", Q(Void))?
            .map_change(Q(Void), "''Upheaval'' base damage")?
            .map_change(Q(Void), "Final attack / Upheaval target health ratio")?
            // The slam adds a share of the target's health to the last empowered attack
            .take("Bonus Physical Damage per Hit", Q(_1))?
            .map_change(Q(_1), "''Shattered Earth'' base damage")?
            .edit(Q(_1), |q| f![q + slam])
            .map_change(Q(_1), "Final attack / Upheaval target health ratio")?
            .limit(Q(_1), Limit::health(CapPart::HealthRatio))?
            .comment(Q(_1), "Bonus damage of the final empowered attack")
            .take("Magic Damage", W(Void))?
            .take("Physical Damage", E(Void))?
            .take("Magic Damage", R(Void))?
            .damage_type(W(Void), Magic);

        // The empowered attacks
        let [attacks] = self
            .description_in(Key::Q, "Shattered Earth", "Active")?
            .capture(regex!(r"empowering up to (\w+) of his next basic attacks"))?;

        let (mode, per_hit) = self.map_value(Key::Q, "''Shattered Earth'' base damage")?;

        self.map_base(Q(Max), mode, per_hit.times(attacks))?
            .limit(P(Void), Limit::damage(CapPart::Damage))?
            .limit(Q(Void), Limit::health(CapPart::HealthRatio))?
            // Listed for each attack, as Upheaval ends them early
            .role(Q(Min), AttackRole::EmpowersAttack)
            .role(Q(_1), AttackRole::EmpowersAttack)
            .combos([
                &[Ability(R(Void)), Ability(W(Void))],
                &[Ability(E(Void)), Ability(R(Void))],
                &[
                    Ability(E(Void)),
                    Ability(Q(Min)),
                    Attack,
                    Ability(Q(Void)),
                    Attack,
                    Ability(R(Void)),
                    Ability(W(Void)),
                    Attack,
                    Attack,
                ],
                &[
                    Ability(Q(Void)),
                    Ability(E(Void)),
                    Attack,
                    Ability(W(Void)),
                    Attack,
                    Attack,
                ],
                &[
                    Ability(Q(Min)),
                    Attack,
                    Ability(W(Void)),
                    Ability(Q(Min)),
                    Attack,
                    Ability(Q(_1)),
                    Attack,
                ],
            ])?
            .end()
    }
}
