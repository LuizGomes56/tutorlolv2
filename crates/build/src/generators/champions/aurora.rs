use super::*;

impl Generator for Aurora {
    fn generate(&mut self) -> MayFail {
        let minions = self.ratio_against(Key::Q, "minions")?;
        let monsters = self.ratio_against(Key::Q, "monsters")?;
        let changed = |q| f![q * minions * monsters];

        self.take_nth("Innate", 0, P(Void))?
            .comment(P(Void), "Third stack bonus magic damage")
            .take("Maximum Magic Damage", Q(Max))?
            .take("Minimum Magic Damage", Q(Min))?
            .take("Subsequent Bolt Maximum Magic Damage", Q(_1Max))?
            .take("Subsequent Bolt Minimum Magic Damage", Q(_1Min))?
            .take("Magic Damage", E(Void))?
            .take("Magic Damage", R(Void))?
            .limit(P(Void), Limit::damage(CapPart::HealthRatio))?
            .edit(Q(Min), changed)
            .edit(Q(Max), changed)
            .edit(Q(_1Min), changed)
            .edit(Q(_1Max), changed)
            .combos([
                &[
                    Ability(R(Void)),
                    Ability(Q(Min)),
                    Ability(E(Void)),
                    Ability(Q(Min)),
                ],
                &[
                    Ability(R(Void)),
                    Ability(Q(Min)),
                    Ability(E(Void)),
                    Attack,
                    Ability(Q(Min)),
                ],
                &[Ability(Q(Min)), Ability(E(Void)), Ability(Q(Min))],
                &[Ability(Q(Min)), Attack, Ability(E(Void)), Ability(Q(Min))],
            ])?
            .end()
    }
}
