use super::*;

impl Generator for Brand {
    fn generate(&mut self) -> MayFail {
        let monsters = self.ratio_against(Key::P, "monsters")?;

        // The caps of the whole damage of a stack, by the stacks on the target
        let cap = |nth| -> MayFail<Formula> {
            self.value_nth("Ablaze", nth, Key::P)?
                .eval(&Sample::new([(Stacks, 1.0)]))
                .map(Formula::Const)
                .ok_or_else(|| "[Brand] Ablaze has no cap of one stack".into())
        };

        let non_epic_cap = cap(4)?;
        let epic_cap = cap(5)?;

        // The values based on stacks are the damage cap against monsters
        self.take_nth("Ablaze", 0, P(Void))?
            .map_change(P(Void), "Total damage over time")?
            .take_nth("Ablaze", 6, P(_1))?
            .take("Magic Damage", Q(Void))?
            .take("Increased Damage", W(Max))?
            .take("Magic Damage", W(Min))?
            .take("Magic Damage", E(Void))?
            .take("Magic Damage", R(Min))?
            .take("Total Single-Target Damage", R(Max))?
            .edit(P(Void), |p| {
                f![p * monsters]
                    .capped(NonEpicMonsters, non_epic_cap.clone())
                    .capped(EpicMonsters, epic_cap.clone())
            })
            .limit(P(_1), Limit::damage(CapPart::Damage))?
            .combos([
                &[Ability(Q(Void)), Ability(E(Void)), Ability(W(Max))],
                &[
                    Ability(R(Max)),
                    Ability(Q(Void)),
                    Ability(E(Void)),
                    Ability(W(Max)),
                    Attack,
                ],
                &[
                    Ability(E(Void)),
                    Ability(R(Max)),
                    Ability(Q(Void)),
                    Ability(W(Max)),
                ],
                &[
                    Ability(E(Void)),
                    Ability(Q(Void)),
                    Ability(W(Max)),
                    Ability(R(Max)),
                    Attack,
                    Attack,
                ],
                &[
                    Ability(W(Max)),
                    Ability(Q(Void)),
                    Ability(E(Void)),
                    Ability(R(Max)),
                    Attack,
                ],
                &[
                    Ability(Q(Void)),
                    Ability(E(Void)),
                    Ability(W(Max)),
                    Ability(R(Max)),
                    Attack,
                ],
                &[
                    Ability(E(Void)),
                    Ability(W(Max)),
                    Ability(R(Max)),
                    Ability(Q(Void)),
                    Attack,
                ],
                &[Ability(E(Void)), Ability(Q(Void)), Ability(W(Max))],
                &[Ability(W(Max)), Ability(E(Void)), Ability(Q(Void))],
            ])?
            .end()
    }
}
