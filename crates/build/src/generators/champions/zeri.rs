use super::*;

impl Generator for Zeri {
    fn generate(&mut self) -> MayFail {
        let w_pulse = self.value("Physical Damage", Key::W)?;

        // Critical strikes with Infinity Edge, whose critical damage raises them by
        // a constant ratio. Read through `InfinityEdge`, 1 when it is owned, see
        // `Ctx::infinity_edge`
        let q_ie_crit = self.value("Total Infinity Edge Damage", Key::Q)?;
        let w_ie_crit = self.value("Infinity Edge Damage", Key::W)?;

        // Written "70 + (160-70)/17*(x-1) for 20 (+ 20% AP) health"
        let [min, max, ability_power] =
            self.description(Key::P, "Innate")?.capture(regex!(
                r"if they are below ([\d.]+) \+ \(([\d.]+)-[\d.]+\)/17\*\(x-1\) for \d+ \(\+ ([\d.]+)% AP\) health"
            ))?;

        self.constant("P_EXECUTE_MIN_HEALTH", min)?
            .constant("P_EXECUTE_MAX_HEALTH", max)?
            .constant("P_EXECUTE_AP_RATIO", ability_power / 100.0)?
            .take_nth("Innate", 0, P(Min))?
            .take_nth("Innate", 2, P(Max))?
            .damage_type(P(Max), Magic)
            .take("Total Critical Strike Damage", Q(_1))?
            .edit(Q(_1), |crit| {
                f![(crit) + ((q_ie_crit) - (crit)) * InfinityEdge]
            })
            .role(Q(_1), AttackRole::IsAttack)
            .take("Physical Damage per Hit", Q(Min))?
            .role(Q(Min), AttackRole::IsAttack)
            .take("Total Physical Damage", Q(Max))?
            .role(Q(Max), AttackRole::IsAttack)
            .take("Physical Damage", W(Void))?
            .take("Critical Strike Damage", W(_1))?
            // The label names no damage type
            .damage_type(W(_1), Physical)
            .edit(W(_1), |crit| {
                f![(crit) + ((w_ie_crit) - (crit)) * InfinityEdge]
            })
            .take("Burst Fire Bonus Magic Damage", E(Void))?
            .take("Magic Damage", R(Void))?
            .damage_type(R(Void), Magic)
            .take_nth("Overcharged", 1, R(_1))?
            .damage_type(R(_1), Physical)
            .comment(R(_1), "Overcharged: electricity to each secondary target")
            .comment(P(Min), "Uncharged basic attack")
            .comment(P(Max), "Fully charged basic attack")
            .limit(P(Max), Limit::health(CapPart::HealthRatio))?
            // The laser critically strikes champions and monsters only
            .edit(W(_1), |crit| w_pulse.clone().against(Minions, crit))
            .combos([
                &[
                    Ability(E(Void)),
                    Ability(W(Void)),
                    Ability(R(Void)),
                    Ability(Q(Max)),
                    Ability(Q(Max)),
                    Ability(Q(Max)),
                    Attack,
                ],
                &[
                    Ability(W(Void)),
                    Ability(E(Void)),
                    Ability(R(Void)),
                    Ability(Q(Max)),
                    Attack,
                    Ability(Q(Max)),
                    Ability(Q(Max)),
                    Ability(Q(Max)),
                    Attack,
                ],
                &[
                    Ability(R(Void)),
                    Ability(Q(Max)),
                    Attack,
                    Ability(E(Void)),
                    Attack,
                    Ability(Q(Max)),
                    Ability(Q(Max)),
                    Ability(Q(Max)),
                    Attack,
                    Ability(W(Void)),
                ],
                &[
                    Ability(Q(Max)),
                    Ability(E(Void)),
                    Ability(R(Void)),
                    Ability(Q(Max)),
                    Ability(Q(Max)),
                    Ability(Q(Max)),
                    Attack,
                    Ability(Q(Max)),
                ],
                &[
                    Ability(Q(Max)),
                    Attack,
                    Ability(E(Void)),
                    Ability(Q(Max)),
                    Attack,
                ],
                &[
                    Ability(E(Void)),
                    Ability(W(Void)),
                    Ability(Q(Max)),
                    Ability(Q(Max)),
                    Ability(Q(Max)),
                    Attack,
                ],
                &[
                    Ability(Q(Max)),
                    Attack,
                    Ability(W(Void)),
                    Attack,
                    Ability(Q(Max)),
                    Attack,
                ],
                &[
                    Ability(Q(Max)),
                    Attack,
                    Ability(E(Void)),
                    Ability(W(Void)),
                    Ability(Q(Max)),
                    Attack,
                    Ability(Q(Max)),
                ],
            ])?
            .end()
    }
}
