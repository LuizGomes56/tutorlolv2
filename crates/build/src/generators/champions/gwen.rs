use super::*;

impl Generator for Gwen {
    fn generate(&mut self) -> MayFail {
        let minions = self.ratio_against(Key::Q, "minions")?;

        // The center of a snip converts a share of its damage to true damage
        let [share] = self
            .description(Key::Q, "Active")?
            .capture(regex!(r"converts (\d+)% of the damage to true damage"))?;

        let share = share / 100.0;
        let center = |q| f![(q) * (1 - share) * MagicMultiplier + (q) * share * TrueMultiplier];

        let [slash, slash_ratio] = self
            .description(Key::E, "Active")?
            .capture(regex!(
                r"to deal (\d+) \(\+ (\d+)% AP\) bonus magic damage on-hit"
            ))?;

        // Her passive in the damage of her abilities, by its number of hits
        let passive = Limit::health(CapPart::Damage).of(Key::P);

        self.take_nth("Innate", 0, P(Void))?
            .comment(P(Void), "A Thousand Cuts on-hit magic damage")
            .trigger(P(Void), Trigger::EveryHit)
            .take("Minimum Center Damage", Q(Min))?
            .take("Maximum Center Damage", Q(Max))?
            .take("Center Damage per Snip", Q(_1))?
            .take("Final Snip Center Damage", Q(_2))?
            // The center of each snip, 2 to 6 of them, applies her passive
            .limit(Q(Min), passive.times(2.0))?
            .limit(Q(Max), passive.times(6.0))?
            .limit(Q(_1), passive)?
            .limit(Q(_2), passive)?
            // The center of a snip converts half of its damage to true damage
            .edit(Q(Min), center)
            .edit(Q(Max), center)
            .edit(Q(_1), center)
            .edit(Q(_2), center)
            // Outside the center of the snips
            .take("Damage per Snip", Q(_3))?
            .take("Final Snip Damage", Q(_4))?
            .take("Minimum Damage", Q(_5Min))?
            .take("Maximum Damage", Q(_5Max))?
            .damage_type(Q(_3), Magic)
            .damage_type(Q(_4), Magic)
            .damage_type(Q(_5Min), Magic)
            .damage_type(Q(_5Max), Magic)
            .insert(
                E(Void),
                Damage {
                    name: "Skip 'n Slash".into(),
                    damage_type: Magic,
                    attributes: Attrs::NONE,
                    comment: "Bonus magic damage on-hit".into(),
                    formula: f![slash + slash_ratio / 100 * AbilityPower],
                },
            )?
            // It lasts a while
            .trigger(E(Void), Trigger::WhileActive)
            .take("Damage with A Thousand Cuts", R(Min))?
            .take("Maximum Total Damage", R(Max))?
            .take("Second Cast Total Damage", R(_1))?
            .take("Third Cast Total Damage", R(_2))?
            // And so does each needle: 1, 3 and 5 by cast, 9 in total
            .limit(R(Min), passive)?
            .limit(R(_1), passive.times(3.0))?
            .limit(R(_2), passive.times(5.0))?
            .limit(R(Max), passive.times(9.0))?
            .limit(P(Void), Limit::damage(CapPart::Damage))?;

        for id in [
            Q(Min),
            Q(Max),
            Q(_1),
            Q(_2),
            Q(_3),
            Q(_4),
            Q(_5Min),
            Q(_5Max),
        ] {
            self.edit(id, |q| f![q * minions]);
        }

        self
            .combos([
                &[
                    Ability(R(Min)),
                    Ability(E(Void)),
                    Attack,
                    Attack,
                    Ability(R(_1)),
                    Ability(Q(Max)),
                    Attack,
                    Ability(R(_2)),
                ],
                &[
                    Attack,
                    Ability(E(Void)),
                    Attack,
                    Attack,
                    Attack,
                    Ability(Q(Max)),
                    Attack,
                ],
                &[
                    Ability(R(Min)),
                    Ability(E(Void)),
                    Attack,
                    Ability(R(_1)),
                    Attack,
                    Ability(R(_2)),
                ],
                &[
                    Ability(R(Min)),
                    Ability(E(Void)),
                    Attack,
                    Attack,
                    Ability(R(_1)),
                    Attack,
                    Attack,
                    Ability(R(_2)),
                    Ability(Q(Max)),
                    Attack,
                ],
                &[Attack, Ability(E(Void)), Attack, Ability(Q(Max)), Attack],
            ])?
            .end()
    }
}
