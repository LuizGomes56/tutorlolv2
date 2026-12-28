use super::*;

impl Generator for Sion {
    fn generate(&mut self) -> MayFail {
        let minions = self.ratio_against(Key::Q, "minions")?;
        let monsters = self.ratio_against(Key::Q, "monsters")?;

        let [health, large_health] = self.description(Key::W, "Passive")?.capture(regex!(
            r"gains (\d+) bonus health .*? increased to (\d+) for large enemies"
        ))?;

        self.constant("SOUL_FURNACE_HEALTH_PER_KILL", health)?
            .constant("SOUL_FURNACE_HEALTH_PER_LARGE_KILL", large_health)?
            .take_nth("Innate", 3, P(Void))?
            .damage_type(P(Void), Physical)
            .take("Minimum Physical Damage", Q(Min))?
            .take("Maximum Physical Damage", Q(Max))?
            .take("Magic Damage", W(Void))?
            .take("Magic Damage", E(Void))?
            .take("Minimum Physical Damage", R(Min))?
            .take("Maximum Physical Damage", R(Max))?
            .comment(P(Void), "Glory in Death bonus damage on-hit")
            // After his death
            .trigger(P(Void), Trigger::WhileActive)
            .limit(P(Void), Limit::damage(CapPart::HealthRatio))?
            .limit(W(Void), Limit::damage(CapPart::Damage))?
            .edit(Q(Min), |q| f![q * minions * monsters])
            .edit(Q(Max), |q| f![q * minions * monsters])
            .combos([
                &[
                    Ability(R(Max)),
                    Ability(W(Void)),
                    Ability(E(Void)),
                    Ability(Q(Max)),
                    Ability(W(Void)),
                    Attack,
                    Attack,
                ],
                &[
                    Ability(W(Void)),
                    Ability(E(Void)),
                    Ability(Q(Max)),
                    Attack,
                    Ability(W(Void)),
                ],
                &[
                    Ability(W(Void)),
                    Ability(Q(Max)),
                    Ability(E(Void)),
                    Ability(W(Void)),
                    Attack,
                    Ability(R(Max)),
                    Attack,
                ],
                &[
                    Ability(E(Void)),
                    Ability(R(Max)),
                    Ability(W(Void)),
                    Ability(Q(Max)),
                    Ability(W(Void)),
                    Attack,
                    Attack,
                ],
                &[
                    Ability(E(Void)),
                    Ability(Q(Max)),
                    Ability(W(Void)),
                    Attack,
                    Attack,
                    Ability(W(Void)),
                ],
                &[
                    Ability(E(Void)),
                    Ability(Q(Max)),
                    Ability(W(Void)),
                    Ability(R(Max)),
                    Attack,
                    Attack,
                    Ability(W(Void)),
                ],
            ])?
            .end()
    }
}
