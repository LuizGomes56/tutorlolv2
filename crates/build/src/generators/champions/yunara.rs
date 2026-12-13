use super::*;

impl Generator for Yunara {
    fn generate(&mut self) -> MayFail {
        // The spread attacks apply on-hit effects at a reduced effectiveness, see
        // `ChampionId::onhits`
        let [spread_onhit] = self
            .description(Key::Q, "Active")?
            .capture(regex!(r"reduced to (\d+)% effectiveness"))?;

        self.constant("Q_SPREAD_ONHIT_EFFECTIVENESS", spread_onhit / 100.0)?
            .take("Passive Bonus Magic Damage", Q(Void))?
            .trigger(Q(Void), Trigger::EveryHit)
            // The active's on-hit damage, on top of the passive's
            .take("Active Bonus Magic Damage", Q(_1))?
            .trigger(Q(_1), Trigger::WhileActive)
            // A spread attack, to each enemy near the target
            .take_nth("Active", 0, Q(_2))?
            .damage_type(Q(_2), Physical)
            .role(Q(_2), AttackRole::AppliesOnhit)
            .comment(Q(_2), "Spread attack to each enemy near the target")
            .take("Initial Magic Damage", W(Void))?
            .take("Linger Magic Damage per Tick", W(_1))?
            .take("Total Expanded Damage", W(_2))?
            .take(
                "[[File: Yunara Arc of Ruin.png|20px|border|link=]] Arc of Ruin Base Damage",
                R(Void),
            )?
            .damage_type(Q(Void), Magic)
            .damage_type(R(Void), Magic)
            .combos([
                &[
                    Ability(W(Void)),
                    Attack,
                    Ability(R(Void)),
                    Attack,
                    Attack,
                    Attack,
                    Attack,
                    Ability(W(Void)),
                ],
                &[
                    Ability(W(Void)),
                    Attack,
                    Ability(R(Void)),
                    Attack,
                    Attack,
                    Attack,
                    Ability(W(Void)),
                ],
                &[
                    Attack,
                    Attack,
                    Attack,
                    Attack,
                    Ability(W(Void)),
                    Attack,
                    Attack,
                ],
                &[
                    Ability(W(Void)),
                    Attack,
                    Attack,
                    Attack,
                    Attack,
                    Attack,
                    Attack,
                    Attack,
                ],
            ])?
            .end()
    }
}
