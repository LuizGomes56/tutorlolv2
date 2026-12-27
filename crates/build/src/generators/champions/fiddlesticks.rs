use super::*;

impl Generator for Fiddlesticks {
    fn generate(&mut self) -> MayFail {
        let minimum = self.value("Minimum Damage", Key::Q)?;
        let increased_minimum = self.value("Increased Minimum Damage", Key::Q)?;

        let minions = self.ratio_against(Key::W, "minions")?;
        let monsters = self.ratio_against(Key::W, "monsters")?;
        let changed = |w| f![w * minions * monsters];

        self.take("Magic Damage", Q(Min))?
            .take("Increased Magic Damage", Q(Max))?
            .comment(Q(Max), "Against feared or recently feared enemies")
            .take("Damage per Instance", W(Min))?
            .take("Total Magic Damage", W(Max))?
            .take("Last Tick of Damage", W(_1))?
            .take("Magic Damage", E(Void))?
            .take("Magic Damage per Tick", R(Min))?
            .take("Total Magic Damage", R(Max))?
            .edit(W(Min), changed)
            .edit(W(Max), changed)
            .edit(W(_1), changed)
            .edit(Q(Min), |q| q.max(minimum.clone()))
            .edit(Q(Max), |q| q.max(increased_minimum.clone()))
            .limit(Q(Min), Limit::damage(CapPart::Damage))?
            .limit(Q(Max), Limit::damage(CapPart::Damage))?
            // The final tick
            .limit(W(Max), Limit::health(CapPart::Damage))?
            .limit(W(_1), Limit::health(CapPart::Damage))?
            .combos([
                &[
                    Ability(R(Max)),
                    Ability(Q(Max)),
                    Ability(E(Void)),
                    Ability(W(Max)),
                ],
                &[Ability(Q(Max)), Ability(W(Max)), Ability(E(Void)), Attack],
                &[
                    Ability(E(Void)),
                    Ability(R(Max)),
                    Ability(Q(Max)),
                    Ability(W(Max)),
                ],
                &[Ability(Q(Max)), Ability(E(Void)), Ability(W(Max))],
                &[Ability(E(Void)), Ability(Q(Max)), Ability(W(Max))],
                &[
                    Ability(R(Max)),
                    Ability(Q(Max)),
                    Ability(W(Max)),
                    Ability(E(Void)),
                    Attack,
                ],
            ])?
            .end()
    }
}
