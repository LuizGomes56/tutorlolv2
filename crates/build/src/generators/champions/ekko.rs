use super::*;

impl Generator for Ekko {
    fn generate(&mut self) -> MayFail {
        let monsters = self.ratio_against(Key::P, "monsters")?;

        let [threshold] = self
            .description(Key::W, "Passive")?
            .capture(regex!(r"against enemies below (\d+)% of their maximum health"))?;

        self.take("Innate - Resonance", P(Void))?
            .map_change(P(Void), "Base damage")?
            .take("Initial Magic Damage", Q(_1))?
            .map_change(Q(_1), "Initial base damage")?
            .take("Total Magic Damage", Q(Void))?
            .take("Return Magic Damage", Q(_2))?
            .map_change(Q(_2), "Secondary base damage")?;

        let initial = self.damage(Q(_1))?;
        let secondary = self.damage(Q(_2))?;

        self.set(Q(Void), f![initial + secondary])
            .take("Bonus Magic Damage", E(Void))?
            .take("Magic Damage", R(Void))?
            .edit(P(Void), |p| f![p * monsters])
            // Basic attacks against low targets
            .take("Passive", W(Void))?
            .map_change(W(Void), "Base damage")?
            .limit(W(Void), Limit::damage(CapPart::Damage).minimum())?
            .limit(W(Void), Limit::damage(CapPart::Damage))?
            .edit(W(Void), |w| w.below_health(threshold))
            .trigger(W(Void), Trigger::EveryHit)
            .comment(
                W(Void),
                &format!("Basic attacks against targets under {threshold}% health"),
            )
            .combos([
                &[
                    Ability(E(Void)),
                    Ability(Q(Void)),
                    Ability(R(Void)),
                    Ability(E(Void)),
                    Attack,
                    Attack,
                ],
                &[
                    Ability(E(Void)),
                    Ability(E(Void)),
                    Attack,
                    Ability(Q(Void)),
                    Attack,
                    Attack,
                ],
                &[
                    Ability(R(Void)),
                    Ability(E(Void)),
                    Ability(E(Void)),
                    Attack,
                    Ability(Q(Void)),
                    Attack,
                ],
                &[
                    Attack,
                    Ability(Q(Void)),
                    Ability(E(Void)),
                    Ability(E(Void)),
                    Attack,
                ],
                &[
                    Ability(E(Void)),
                    Ability(Q(Void)),
                    Ability(R(Void)),
                    Ability(E(Void)),
                    Attack,
                    Attack,
                    Attack,
                ],
                &[
                    Ability(E(Void)),
                    Ability(Q(Void)),
                    Ability(E(Void)),
                    Attack,
                    Attack,
                ],
                &[
                    Ability(Q(Void)),
                    Ability(E(Void)),
                    Ability(R(Void)),
                    Ability(E(Void)),
                    Attack,
                ],
                &[
                    Ability(E(Void)),
                    Ability(E(Void)),
                    Attack,
                    Ability(Q(Void)),
                    Attack,
                    Attack,
                    Attack,
                    Attack,
                ],
                &[
                    Ability(Q(Void)),
                    Ability(E(Void)),
                    Ability(E(Void)),
                    Attack,
                    Attack,
                ],
                &[
                    Ability(E(Void)),
                    Ability(Q(Void)),
                    Ability(E(Void)),
                    Attack,
                    Attack,
                    Attack,
                ],
                &[
                    Ability(E(Void)),
                    Ability(E(Void)),
                    Attack,
                    Ability(Q(Void)),
                    Attack,
                ],
                &[
                    Ability(Q(Void)),
                    Attack,
                    Ability(E(Void)),
                    Ability(E(Void)),
                    Attack,
                    Attack,
                    Attack,
                    Attack,
                ],
                &[Ability(Q(Void)), Ability(E(Void)), Ability(E(Void)), Attack],
            ])?
            .end()
    }
}
