use super::*;

impl Generator for Lillia {
    fn generate(&mut self) -> MayFail {
        let minions = self.ratio_against(Key::W, "minions")?;

        self.take_nth("Innate", 0, P(Void))?
            .comment(P(Void), "Dream Dust total magic damage over 3 seconds")
            .map_change(P(Void), "Total base damage health ratio")?
            .take("Magic Damage", Q(Min))?
            .damage_type(Q(Min), Magic)
            // The outer edge adds the same amount as true damage
            .derive(Q(Max), Q(Min), |q| {
                f![(q) * MagicMultiplier + (q) * TrueMultiplier]
            })?
            .damage_type(Q(Max), Mixed)
            .take("Magic Damage", W(Min))?
            .take("Increased Damage", W(Max))?
            .take("Magic Damage", E(Void))?
            .take("Magic Damage", R(Void))?
            .limit(P(Void), Limit::damage(CapPart::HealthRatio))?
            .edit(W(Min), |w| f![w * minions])
            .edit(W(Max), |w| f![w * minions])
            .combos([
                &[
                    Ability(E(Void)),
                    Ability(Q(Min)),
                    Ability(R(Void)),
                    Ability(W(Max)),
                    Ability(Q(Min)),
                ],
                &[Ability(Q(Max)), Ability(R(Void))],
                &[
                    Ability(E(Void)),
                    Ability(R(Void)),
                    Ability(Q(Max)),
                    Attack,
                    Ability(W(Max)),
                ],
                &[
                    Ability(E(Void)),
                    Ability(R(Void)),
                    Ability(W(Max)),
                    Ability(Q(Max)),
                ],
                &[
                    Attack,
                    Ability(Q(Min)),
                    Attack,
                    Ability(W(Max)),
                    Attack,
                    Ability(E(Void)),
                    Attack,
                    Attack,
                    Ability(Q(Min)),
                ],
                &[Ability(E(Void)), Ability(W(Max)), Ability(Q(Max))],
            ])?
            .end()
    }
}
