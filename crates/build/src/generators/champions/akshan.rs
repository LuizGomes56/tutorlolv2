use super::*;

impl Generator for Akshan {
    fn generate(&mut self) -> MayFail {
        // A percentage by rank
        let non_champions = self
            .value("Non-Champion Damage", Key::Q)?
            .times(0.01)
            .against(NonChampions, Formula::Const(1.0));

        // The shots of Heroic Swing and Comeuppance apply on-hit effects at a reduced
        // effectiveness, see `ChampionId::onhits`
        let [e_onhit] = self
            .description(Key::E, "Second Cast")?
            .capture(regex!(r"reduced to (\d+)% effectiveness"))?;
   
        let [r_onhit] = self
            .description(Key::R, "Recast")?
            .capture(regex!(r"reduced to (\d+)% effectiveness"))?;

        let second_shot_to_minions = self.value_nth("Innate", 1, Key::P)?;

        self.constant("E_ONHIT_EFFECTIVENESS", e_onhit / 100.0)?
            .constant("R_ONHIT_EFFECTIVENESS", r_onhit / 100.0)?
            .take_nth("Innate", 3, P(Void))?
            .damage_type(P(Void), Magic)
            .comment(P(Void), "Dirty Fighting third stack bonus magic damage")
            .trigger(P(Void), Trigger::NthHit(3))
            // Every basic attack fires another shot, which applies on-hit effects
            .take_nth("Innate", 0, P(_1))?
            .edit(P(_1), |p| second_shot_to_minions.clone().against(Minions, p))
            .damage_type(P(_1), Physical)
            .role(P(_1), AttackRole::AppliesOnhit)
            .comment(P(_1), "Additional shot of each basic attack")
            .take("Physical Damage", Q(Min))?
            .take("Total Physical Damage", Q(Max))?
            .take("Physical Damage per Shot", E(Void))?
            .take("Damage to target on 67% missing hp", R(_1Max))?
            .take("Maximum Physical Damage per Bullet", R(Max))?
            .take("Minimum Charged Physical Damage", R(_1Min))?
            .take("Minimum Physical Damage per Bullet", R(Min))?
            .role(E(Void), AttackRole::AppliesOnhit)
            .role(R(Min), AttackRole::AppliesOnhit)
            .role(R(Max), AttackRole::AppliesOnhit);

        // Arena's shots: "Bonus AD ratio changed to 24.59% bonus AD", from 25% AD, and
        // "Attack speed ratio changed to 1 + 0.45 per 100% bonus attack speed", a
        // `{{fd}}` that map changes can't read
        let (mode, bonus_ad) = self.map_value(Key::E, "Bonus AD ratio")?;

        // Its base, from `(base + 25% AD) * (1 + …)`
        let base = match self.value("Physical Damage per Shot", Key::E)? {
            Formula::Product(mut factors) if !factors.is_empty() => {
                factors.swap_remove(0).base_mut().cloned()
            }
            _ => None,
        }
        .ok_or("[Akshan] E has no base")?;

        let (_, numbers) = self.map_numbers(Key::E, "Attack speed ratio")?;
        let [_, per_100, ..] = numbers[..] else {
            return Err("[Akshan] E: no ratio in \"Attack speed ratio\"".into());
        };

        let arena = f![(base + bonus_ad * BonusAd) * (1 + per_100 * BonusAttackSpeed / 100)];

        self.edit(E(Void), |shot| shot.with_map(mode, arena.clone()))
            .edit(Q(Min), |q| f![q * non_champions])
            .edit(Q(Max), |q| f![q * non_champions])
            .combos([
                &[
                    Attack,
                    Ability(P(_1)),
                    Attack,
                    Ability(P(_1)),
                    Ability(Q(Max)),
                    Attack,
                    Ability(P(_1)),
                    Ability(E(Void)),
                    Ability(R(Max)),
                ],
                &[
                    Attack,
                    Ability(P(_1)),
                    Attack,
                    Ability(P(_1)),
                    Ability(Q(Max)),
                ],
                &[
                    Attack,
                    Ability(P(_1)),
                    Attack,
                    Ability(P(_1)),
                    Ability(Q(Max)),
                    Attack,
                    Ability(P(_1)),
                    Attack,
                    Ability(P(_1)),
                    Ability(R(Max)),
                    Ability(E(Void)),
                ],
                &[
                    Attack,
                    Ability(P(_1)),
                    Attack,
                    Ability(P(_1)),
                    Ability(Q(Max)),
                    Attack,
                    Ability(P(_1)),
                    Attack,
                    Ability(P(_1)),
                    Ability(E(Void)),
                    Attack,
                    Ability(P(_1)),
                    Attack,
                    Ability(P(_1)),
                    Attack,
                    Ability(P(_1)),
                    Ability(E(Void)),
                ],
                &[
                    Attack,
                    Ability(P(_1)),
                    Attack,
                    Ability(P(_1)),
                    Ability(Q(Max)),
                    Attack,
                    Ability(P(_1)),
                    Attack,
                    Ability(P(_1)),
                    Ability(E(Void)),
                ],
            ])?
            .end()
    }
}
