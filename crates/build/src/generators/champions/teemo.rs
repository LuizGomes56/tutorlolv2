use super::*;

impl Generator for Teemo {
    fn generate(&mut self) -> MayFail {
        let monsters = self.ratio_against(Key::E, "monsters")?;
        let changed = |e| f![e * monsters];

        self.take("Magic Damage", Q(Void))?
            .take("Magic Damage On-Hit", E(Void))?
            .trigger(E(Void), Trigger::EveryHit)
            .take("Magic Damage per Tick", E(Min))?
            .take("Total Poison Damage", E(Max))?
            // Each hit renews the poison, which counts once
            .trigger(E(Max), Trigger::FirstHit)
            .take("Magic Damage per Tick", R(Min))?
            .take("Total Magic Damage", R(Max))?
            .edit(E(Void), changed)
            .edit(E(Min), changed)
            .edit(E(Max), changed)
            .combos([
                &[
                    Ability(R(Max)),
                    Ability(R(Max)),
                    Attack,
                    Ability(Q(Void)),
                    Attack,
                    Attack,
                    Attack,
                    Attack,
                ],
                &[Attack, Ability(Q(Void))],
                &[Ability(R(Max)), Ability(Q(Void)), Attack],
                &[
                    Attack,
                    Ability(R(Max)),
                    Attack,
                    Attack,
                    Ability(Q(Void)),
                    Attack,
                    Attack,
                ],
                &[Attack, Attack, Ability(Q(Void)), Attack, Attack],
            ])?
            .end()
    }
}
