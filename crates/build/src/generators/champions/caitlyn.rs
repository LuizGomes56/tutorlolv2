use super::*;

impl Generator for Caitlyn {
    fn generate(&mut self) -> MayFail {
        // Headshot's AD ratio against non-champions, instead of the one by level
        let [non_champions] = self
            .description(Key::P, "Headshot")?
            .capture(regex!(r"increased to (\d+)% .*?AD against non-champions"))?;

        self.take("Headshot", P(Void))?
            .comment(P(Void), "Headshot bonus physical damage")
            .take("Physical Damage", Q(Max))?
            .take("Reduced Damage", Q(Min))?
            .take("Headshot Damage Increase", W(Void))?
            .damage_type(W(Void), Physical)
            .comment(W(Void), "Bonus Headshot damage against trapped enemies")
            .take("Magic Damage", E(Void))?
            .take("Physical damage", R(Void))?
            .edit(P(Void), |mut p| {
                if let Some(ratio) = p.stat_ratio_mut(AttackDamage).into_iter().next() {
                    *ratio =
                        Formula::Const(non_champions / 100.0).against(NonChampions, ratio.clone());
                }

                p
            })
            .combos([
                &[
                    Ability(W(Void)),
                    Ability(Q(Max)),
                    Ability(E(Void)),
                    Ability(W(Void)),
                    Attack,
                    Attack,
                    Attack,
                ],
                &[
                    Ability(W(Void)),
                    Ability(Q(Max)),
                    Attack,
                    Attack,
                    Ability(E(Void)),
                    Ability(W(Void)),
                    Attack,
                    Ability(R(Void)),
                    Attack,
                ],
                &[Ability(E(Void)), Attack, Attack],
                &[Ability(R(Void)), Ability(E(Void)), Ability(Q(Max)), Attack],
                &[
                    Ability(Q(Max)),
                    Ability(E(Void)),
                    Ability(W(Void)),
                    Attack,
                    Attack,
                ],
                &[Ability(E(Void)), Ability(Q(Max)), Attack, Attack],
                &[
                    Ability(E(Void)),
                    Ability(W(Void)),
                    Attack,
                    Ability(Q(Max)),
                    Attack,
                ],
                &[Ability(E(Void)), Ability(Q(Max)), Ability(R(Void))],
                &[
                    Ability(W(Void)),
                    Attack,
                    Ability(E(Void)),
                    Ability(Q(Max)),
                    Ability(R(Void)),
                    Attack,
                ],
                &[
                    Ability(W(Void)),
                    Ability(E(Void)),
                    Ability(Q(Max)),
                    Attack,
                    Attack,
                    Ability(R(Void)),
                ],
                &[Ability(E(Void)), Ability(Q(Max)), Attack],
            ])?
            .end()
    }
}
