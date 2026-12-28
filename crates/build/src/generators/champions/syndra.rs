use super::*;

impl Generator for Syndra {
    fn generate(&mut self) -> MayFail {
        let [splinters, amplifier] = self.description(Key::P, "Innate")?.capture(regex!(
            r"At (\d+) Splinters of Wrath, .*? increasing her ability power by ([\d.]+)%"
        ))?;

        let [execute_splinters, execute] = self
            .description(Key::R, "Transcendent Bonus")?
            .capture(regex!(
                r"Collecting (\d+) Splinters of Wrath .*? below ([\d.]+)% of their maximum health"
            ))?;

        self.constant("TRANSCENDENCE_STACKS", splinters)?
            .constant("R_EXECUTE_STACKS", execute_splinters)?
            .constant("R_EXECUTE_MAX_HEALTH_RATIO", execute / 100.0)?
            .constant("TRANSCENDENCE_AP_AMPLIFIER", amplifier / 100.0)?
            .take("Magic Damage", Q(Void))?
            .take("Bonus True Damage", W(Void))?
            .take("Magic Damage", W(Min))?
            .take("Total Mixed Damage", W(Max))?;

        // The total holds both parts: each takes its own resistance
        let magic = self.damage(W(Min))?;
        let bonus = self.damage(W(Void))?;

        self.set(W(Max), f![magic * MagicMultiplier + bonus * TrueMultiplier])
            .damage_type(W(Max), Mixed)
            .take("Magic Damage", E(Void))?
            .take("Magic Damage per Sphere", R(Void))?
            .take("Maximum Magic Damage", R(Max))?
            .take("Minimum Magic Damage", R(Min))?
            .combos([
                &[
                    Ability(Q(Void)),
                    Ability(E(Void)),
                    Ability(W(Void)),
                    Ability(W(Void)),
                    Ability(R(Void)),
                ],
                &[
                    Ability(Q(Void)),
                    Ability(W(Void)),
                    Ability(W(Void)),
                    Ability(E(Void)),
                    Ability(R(Void)),
                ],
                &[Ability(Q(Void)), Ability(R(Void)), Ability(E(Void))],
                &[
                    Ability(Q(Void)),
                    Attack,
                    Ability(W(Void)),
                    Ability(W(Void)),
                    Ability(E(Void)),
                    Attack,
                    Ability(R(Void)),
                    Attack,
                    Attack,
                    Ability(Q(Void)),
                ],
                &[
                    Ability(Q(Void)),
                    Ability(W(Void)),
                    Ability(W(Void)),
                    Ability(E(Void)),
                ],
                &[
                    Ability(Q(Void)),
                    Ability(E(Void)),
                    Ability(W(Void)),
                    Ability(W(Void)),
                    Attack,
                ],
                &[
                    Ability(Q(Void)),
                    Attack,
                    Ability(W(Void)),
                    Attack,
                    Ability(W(Void)),
                    Ability(E(Void)),
                    Attack,
                    Attack,
                    Attack,
                    Ability(Q(Void)),
                ],
            ])?
            .end()
    }
}
