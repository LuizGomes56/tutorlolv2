use super::*;

impl Generator for Galio {
    fn generate(&mut self) -> MayFail {
        let non_champions = self.ratio_against(Key::E, "non-champions")?;

        let [duration, every] = self.description(Key::Q, "Active")?.capture(regex!(
            r"tornado that persists for ([\d.]+) seconds.*?every ([\d.]+) seconds"
        ))?;

        let ticks = ticks(every, duration)?;

        self.take_nth("Innate", 0, P(Void))?
            .comment(P(Void), "Colossal Smash empowered basic attack")
            .take("Magic Damage", Q(Void))?
            .take_nth("Active", 1, Q(_1))?
            .comment(Q(_1), "Tornado, total damage")
            .limit(Q(_1), Limit::damage(CapPart::PerTick).times(ticks))?
            .take("Minimum Magic Damage", W(Min))?
            .take("Maximum Magic Damage", W(Max))?
            .take("Magic Damage", E(Void))?
            .take("Magic Damage", R(Void))?
            .edit(E(Void), |e| f![e * non_champions])
            .role(P(Void), AttackRole::IsAttack)
            .combos([
                &[
                    Ability(P(Void)),
                    Ability(E(Void)),
                    Ability(Q(Void)),
                    Attack,
                    Ability(W(Max)),
                    Attack,
                    Attack,
                ],
                &[
                    Ability(W(Max)),
                    Ability(E(Void)),
                    Ability(Q(Void)),
                    Ability(P(Void)),
                ],
                &[
                    Ability(W(Max)),
                    Ability(Q(Void)),
                    Ability(P(Void)),
                    Ability(E(Void)),
                    Attack,
                ],
                &[
                    Ability(Q(Void)),
                    Ability(P(Void)),
                    Ability(E(Void)),
                    Ability(W(Max)),
                    Attack,
                ],
                &[
                    Ability(E(Void)),
                    Ability(W(Max)),
                    Ability(Q(Void)),
                    Ability(P(Void)),
                ],
                &[Ability(Q(Void)), Ability(P(Void))],
                &[
                    Ability(E(Void)),
                    Ability(Q(Void)),
                    Ability(P(Void)),
                    Ability(W(Max)),
                    Attack,
                ],
                &[
                    Ability(E(Void)),
                    Ability(Q(Void)),
                    Ability(W(Max)),
                    Ability(P(Void)),
                ],
                &[
                    Ability(R(Void)),
                    Ability(W(Max)),
                    Ability(Q(Void)),
                    Ability(E(Void)),
                    Ability(P(Void)),
                ],
            ])?
            .end()
    }
}
