use super::*;

impl Generator for Malzahar {
    fn generate(&mut self) -> MayFail {
        let epics = self.ratio_against(Key::W, "epic monsters")?;

        // Null Zone's damage is capped by tick
        let [duration, every] = self.description(Key::R, "Active")?.capture(regex!(
            r"lasts ([\d.]+) seconds, dealing magic damage every ([\d.]+) seconds"
        ))?;

        let ticks = ticks(every, duration)?;

        self.take("Magic Damage", Q(Void))?
            .take("Magic Damage", W(Void))?
            .map_change(W(Void), "Voidling bonus AD ratio")?
            .take("Magic Damage Per Tick", E(Min))?
            .take("Total Magic Damage", E(Max))?
            .take_nth("Magic Damage Per Tick", 1, R(Min))?
            .take_nth("Total Magic Damage", 1, R(Max))?
            .limit(R(Min), Limit::damage(CapPart::PerTick))?
            .limit(R(Max), Limit::damage(CapPart::PerTick).times(ticks))?
            .edit(W(Void), |w| f![w * epics])
            .combos([
                &[
                    Ability(Q(Void)),
                    Ability(W(Void)),
                    Ability(E(Max)),
                    Ability(R(Max)),
                ],
                &[
                    Attack,
                    Ability(E(Max)),
                    Ability(W(Void)),
                    Attack,
                    Ability(Q(Void)),
                    Attack,
                    Ability(R(Max)),
                    Attack,
                ],
                &[
                    Ability(E(Max)),
                    Ability(R(Max)),
                    Ability(Q(Void)),
                    Ability(W(Void)),
                    Attack,
                ],
                &[
                    Ability(Q(Void)),
                    Ability(W(Void)),
                    Ability(E(Max)),
                    Attack,
                    Attack,
                    Ability(R(Max)),
                    Ability(Q(Void)),
                    Attack,
                    Ability(W(Void)),
                    Attack,
                ],
                &[Ability(E(Max)), Ability(Q(Void)), Ability(W(Void)), Attack],
                &[
                    Ability(E(Max)),
                    Ability(W(Void)),
                    Ability(Q(Void)),
                    Ability(R(Max)),
                ],
            ])?
            .end()
    }
}
