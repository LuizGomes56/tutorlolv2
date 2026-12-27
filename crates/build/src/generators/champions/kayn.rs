use super::*;

impl Generator for Kayn {
    fn generate(&mut self) -> MayFail {
        let non_champions = self.bonus_against(Key::Q, "minions and monsters")?;

        // "{{fd|2.5}}% per 100 bonus AD", by the position of its numbers
        let (mode, numbers) = self.map_numbers(Key::Q, "Darkin bonus AD ratio")?;
        let [per_100, ..] = numbers[..] else {
            return Err("[Kayn] Q: no number in \"Darkin bonus AD ratio\"".into());
        };

        let (r_mode, numbers) = self.map_numbers(Key::R, "Darkin damage bonus AD ratio")?;
        let [r_per_100, ..] = numbers[..] else {
            return Err("[Kayn] R: no number in \"Darkin damage bonus AD ratio\"".into());
        };

        self.take("Physical Damage", Q(Min))?
            .map_change(Q(Min), "Bonus AD ratio per hit")?
            .take("Total Physical Damage", Q(Max))?
            .map_change(Q(Max), "Total bonus AD ratio")?
            .take("Physical Damage", W(Void))?
            .take("Physical Damage", R(Void))?
            // As Rhaast
            .take_nth("Darkin Slayer Bonus", 0, Q(_1Min))?
            .map_change(Q(_1Min), "Darkin health ratio")?
            .map_ratio(Q(_1Min), mode, &[EnemyMaxHealth, BonusAd], per_100 / 100.0)?
            .limit(Q(_1Min), Limit::damage(CapPart::PerHit))?
            .derive(Q(_1Max), Q(_1Min), |q| q.times(2.0))?
            .comment(Q(_1Min), "Darkin Slayer: damage per hit")
            .comment(Q(_1Max), "Darkin Slayer: total damage")
            .take_nth("Darkin Slayer Bonus", 0, R(_1))?
            .map_change(R(_1), "Darkin base damage health ratio")?
            .map_ratio(R(_1), r_mode, &[EnemyMaxHealth, BonusAd], r_per_100 / 100.0)?
            .comment(R(_1), "Darkin Slayer: damage")
            // Both hits deal it, over the cap of the Darkin Slayer's
            .edit(Q(_1Min), |q| f![q + non_champions])
            .edit(Q(_1Max), |q| f![q + 2 * non_champions])
            .edit(Q(Min), |q| f![q + non_champions])
            .edit(Q(Max), |q| f![q + 2 * non_champions])
            .combos([
                &[Ability(W(Void)), Ability(Q(Max))],
                &[
                    Ability(W(Void)),
                    Ability(Q(Max)),
                    Ability(R(Void)),
                    Ability(R(Void)),
                ],
                &[
                    Ability(Q(Min)),
                    Ability(W(Void)),
                    Ability(R(Void)),
                    Ability(Q(Min)),
                    Attack,
                ],
                &[
                    Attack,
                    Ability(Q(Min)),
                    Attack,
                    Ability(R(Void)),
                    Ability(R(Void)),
                    Attack,
                    Ability(W(Void)),
                    Attack,
                    Ability(Q(Min)),
                    Attack,
                ],
                &[
                    Ability(Q(Min)),
                    Attack,
                    Ability(W(Void)),
                    Attack,
                    Attack,
                    Ability(R(Void)),
                    Ability(R(Void)),
                    Ability(Q(Min)),
                    Attack,
                ],
                &[
                    Attack,
                    Ability(Q(Min)),
                    Attack,
                    Ability(W(Void)),
                    Attack,
                    Ability(R(Void)),
                    Ability(Q(Min)),
                    Attack,
                ],
                &[
                    Ability(Q(Min)),
                    Ability(R(Void)),
                    Attack,
                    Ability(W(Void)),
                    Ability(Q(Min)),
                    Attack,
                ],
                &[
                    Ability(Q(Min)),
                    Attack,
                    Ability(R(Void)),
                    Ability(W(Void)),
                    Ability(Q(Min)),
                    Attack,
                ],
                &[
                    Ability(W(Void)),
                    Ability(Q(Min)),
                    Attack,
                    Ability(R(Void)),
                    Attack,
                    Ability(Q(Min)),
                ],
                &[
                    Attack,
                    Ability(Q(Min)),
                    Attack,
                    Ability(W(Void)),
                    Ability(R(Void)),
                    Attack,
                    Ability(Q(Min)),
                    Attack,
                ],
                &[
                    Ability(W(Void)),
                    Ability(Q(Max)),
                    Attack,
                    Ability(R(Void)),
                    Ability(R(Void)),
                ],
                &[Ability(W(Void)), Ability(Q(Max)), Attack],
                &[Ability(Q(Max)), Attack, Ability(W(Void)), Attack],
            ])?
            .end()
    }
}
