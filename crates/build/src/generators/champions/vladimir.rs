use super::*;

impl Generator for Vladimir {
    fn generate(&mut self) -> MayFail {
        let [bonus_health, ability_power] = self.description(Key::P, "Innate")?.capture(regex!(
            r"\(([\d.]+)% bonus health\) as ability power and \(([\d.]+)% AP\) as bonus health"
        ))?;

        self.constant("CRIMSON_PACT_BONUS_HEALTH_RATIO", bonus_health / 100.0)?
            .constant("CRIMSON_PACT_AP_RATIO", ability_power / 100.0)?
            .take("Magic Damage", Q(Min))?
            .take("Increased Damage", Q(Max))?
            .take("Magic Damage Per Tick", W(Min))?
            .take("Total Magic Damage", W(Max))?
            .take("Minimum Magic Damage", E(Min))?
            .take("Maximum Magic Damage", E(Max))?
            .take("Magic damage", R(Void))?
            .combos([
                &[
                    Ability(E(Max)),
                    Ability(R(Void)),
                    Attack,
                    Ability(Q(Max)),
                    Ability(W(Max)),
                ],
                &[
                    Ability(Q(Max)),
                    Ability(R(Void)),
                    Ability(E(Max)),
                    Ability(W(Max)),
                ],
                &[Ability(E(Max)), Ability(W(Max)), Ability(Q(Max))],
                &[Ability(E(Max)), Ability(Q(Max)), Ability(W(Max))],
                &[Ability(E(Max)), Ability(Q(Max))],
                &[
                    Ability(E(Max)),
                    Ability(R(Void)),
                    Ability(Q(Max)),
                    Attack,
                    Ability(W(Max)),
                ],
            ])?
            .end()
    }
}
