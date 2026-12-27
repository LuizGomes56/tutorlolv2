use super::*;

impl Generator for Ornn {
    fn generate(&mut self) -> MayFail {
        // "a minimum damage threshold, which is also the damage dealt to minion"
        let tick_minimum = self.value("Minimum/Minion Damage Per Tick", Key::W)?;
        let total_minimum = self.value("Total Minimum/Minion Damage", Key::W)?;
        let at_least = |minimum: &Formula, w: Formula| {
            minimum.clone().against(Minions, w.max(minimum.clone()))
        };

        // Master Craftsman bonus to his bonus armor, magic resist and health
        let [base, per_upgrade, max] = self
            .description(Key::P, "Innate - Master Craftsman")?
            .capture(
                regex!(r"by (\d+)% from all sources, further increased by (\d+)% each time .*total increase of (\d+)%"),
            )?;

        self.constant("MASTER_CRAFTSMAN_BASE_BONUS", base / 100.0)?
            .constant("MASTER_CRAFTSMAN_UPGRADE_BONUS", per_upgrade / 100.0)?
            .constant("MASTER_CRAFTSMAN_MAX_BONUS", max / 100.0)?
            .take_nth("Innate - Temper", 0, P(Void))?
            .take("Physical Damage", Q(Void))?
            .take("Magic Damage Per Tick", W(Min))?
            .take("Total Magic Damage", W(Max))?
            .take("Physical Damage", E(Void))?
            .take("Magic Damage", R(Min))?
            .take("Total Magic Damage", R(Max))?
            .limit(P(Void), Limit::damage(CapPart::HealthRatio))?
            .edit(W(Min), |w| at_least(&tick_minimum, w))
            .edit(W(Max), |w| at_least(&total_minimum, w))
            .limit(W(Min), Limit::damage(CapPart::PerTick))?
            .limit(W(Max), Limit::damage(CapPart::Damage))?
            .combos([
                &[
                    Ability(Q(Void)),
                    Ability(R(Min)),
                    Ability(W(Max)),
                    Attack,
                    Ability(R(Min)),
                    Attack,
                    Ability(E(Void)),
                ],
                &[Ability(R(Min)), Ability(E(Void)), Ability(R(Min)), Attack],
                &[
                    Ability(R(Min)),
                    Ability(Q(Void)),
                    Ability(R(Min)),
                    Attack,
                    Ability(W(Max)),
                    Attack,
                    Ability(E(Void)),
                    Attack,
                ],
                &[Attack, Ability(Q(Void)), Attack, Ability(E(Void)), Attack],
                &[Attack, Ability(W(Max)), Attack],
                &[
                    Ability(Q(Void)),
                    Ability(W(Max)),
                    Attack,
                    Ability(E(Void)),
                    Attack,
                ],
                &[
                    Ability(Q(Void)),
                    Ability(E(Void)),
                    Attack,
                    Ability(W(Max)),
                    Attack,
                ],
                &[Ability(Q(Void)), Ability(W(Max)), Attack],
            ])?
            .end()
    }
}
