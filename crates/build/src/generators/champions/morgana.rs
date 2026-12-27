use super::*;

impl Generator for Morgana {
    fn generate(&mut self) -> MayFail {
        let monsters = self.ratio_against(Key::W, "monsters")?;
        let changed = |w| f![w * monsters];

        self.take("Magic Damage", Q(Void))?
            .take("Minimum Total Damage", W(Min))?
            .take("Minimum Damage Per Tick", W(_1Min))?
            .take("Maximum Total Damage", W(Max))?
            .take("Maximum Damage Per Tick", W(_1Max))?
            .take("Magic Damage", R(Min))?
            .take("Total Magic Damage", R(Max))?
            .edit(W(Min), changed)
            .edit(W(Max), changed)
            .edit(W(_1Min), changed)
            .edit(W(_1Max), changed)
            .combos([
                &[
                    Ability(Q(Void)),
                    Ability(W(Min)),
                    Ability(R(Max)),
                    Attack,
                    Attack,
                    Ability(W(Min)),
                    Attack,
                ],
                &[
                    Ability(R(Max)),
                    Ability(Q(Void)),
                    Ability(W(Max)),
                    Attack,
                    Attack,
                    Attack,
                ],
                &[Ability(Q(Void)), Ability(W(Max))],
                &[
                    Ability(R(Max)),
                    Ability(Q(Void)),
                    Ability(W(Max)),
                    Attack,
                    Attack,
                ],
                &[
                    Ability(Q(Void)),
                    Ability(W(Min)),
                    Ability(R(Max)),
                    Attack,
                    Attack,
                    Attack,
                    Ability(W(Min)),
                    Attack,
                ],
                &[
                    Ability(R(Max)),
                    Ability(W(Max)),
                    Attack,
                    Ability(Q(Void)),
                    Attack,
                ],
            ])?
            .end()
    }
}
