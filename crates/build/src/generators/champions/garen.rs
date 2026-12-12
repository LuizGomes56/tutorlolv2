use super::*;

impl Generator for Garen {
    fn generate(&mut self) -> MayFail {
        // Spins without bonus attack speed
        let [spins] = self
            .description(Key::E, "Active")?
            .capture(regex!(r"spins his sword around himself (\d+) \("))?;

        // A critical spin with Infinity Edge, whose critical damage raises the
        // spin's critical bonus by a constant ratio. Read through
        // `InfinityEdge`, 1 when it is owned, see `Ctx::infinity_edge`
        let ie_crit = self.value("Infinity Edge Damage Per Spin", Key::E)?;
        let nearest_ie_crit = self.value("Increased Infinity Edge Damage Per Spin", Key::E)?;

        self.take("Bonus Physical Damage", Q(Void))?
            .role(Q(Void), AttackRole::EmpowersAttack)
            .take("Physical Damage Per Spin", E(Min))?
            .take("Critical Strike Damage Per Spin", E(_1))?
            .edit(E(_1), |crit| {
                f![(crit) + ((ie_crit) - (crit)) * InfinityEdge]
            })
            // Against the nearest enemy hit
            .take("Increased Damage Per Spin", E(_2))?
            .take("Increased Critical Strike Damage Per Spin", E(_3))?
            .edit(E(_3), |crit| {
                f![(crit) + ((nearest_ie_crit) - (crit)) * InfinityEdge]
            })
            .damage_type(E(_2), Physical)
            .damage_type(E(_3), Physical)
            .derive(E(Max), E(Min), |e| f![spins * (e)])?
            .comment(E(Max), &format!("Total damage of {spins} spins"))
            .take("True Damage", R(Void))?
            .combos([
                &[
                    Ability(Q(Void)),
                    Ability(E(Max)),
                    Attack,
                    Ability(E(Max)),
                    Attack,
                    Ability(R(Void)),
                ],
                &[Ability(Q(Void)), Ability(E(Max)), Attack, Ability(R(Void))],
                &[Attack, Ability(Q(Void)), Ability(E(Max)), Attack],
                &[Ability(E(Max)), Attack, Ability(Q(Void)), Ability(R(Void))],
                &[Attack, Ability(Q(Void)), Attack],
            ])?
            .end()
    }
}
