use super::*;

impl Generator for Hwei {
    fn generate(&mut self) -> MayFail {
        let hits = self.empowered_attacks(Key::E, "Active - WE")?;

        let [minions, monsters] = self.description(Key::E, "Active - QE")?.capture(regex!(
            r"reduced to (\d+)% against minions and increased to (\d+)% against monsters"
        ))?;
        let fissure = f![minions / 100].against(Minions, Formula::Const(1.0))
            * f![monsters / 100].against(Monsters, Formula::Const(1.0));

        let bolt = self.ratio_against(Key::W, "minions and non-epic monsters")?;

        self.take("Innate", P(Void))?
            .comment(P(Void), "Explosion of the mark, on the second ability that hits")
            .take_in("Devastating Fire", "Magic Damage", Q(_1))?
            .take_in("Grim Visage", "Magic Damage", Q(_2))?
            .take_in("Gaze of the Abyss", "Magic Damage", W(_1))?
            .take_in("Severing Bolt", "Magic Damage", W(Min))?
            .take("Maximum Damage", W(Max))?
            .take("Total Fissure Magic Damage", E(_1))?
            .take("Bonus Magic Damage", E(_2))?
            .take_in("Crushing Maw", "Magic Damage", E(_3))?
            .take("Magic Damage", R(Min))?
            .take("Maximum Total Damage", R(Max))?
            .comment(Q(_1), "Devastating Fire (QQ)")
            .comment(Q(_2), "Grim Visage (EQ)")
            .comment(W(Min), "Severing Bolt (QW)")
            .comment(W(Max), "Severing Bolt (QW) against low health targets")
            .comment(W(_1), "Gaze of the Abyss (EW)")
            .comment(E(_1), "Molten Fissure (QE)")
            .comment(E(_2), "Stirring Lights (WE)")
            .comment(E(_3), "Crushing Maw (EE)")
            .limit(Q(_1), Limit::health(CapPart::HealthRatio))?;

        let base = self.damage(W(Min))?;

        self.edit(E(_1), |e| f![e * fissure])
            .edit(W(Min), |w| f![w * bolt])
            // Only the increase against low health targets is capped
            .edit(W(Max), |w| f![(w - base) * bolt])
            .limit(W(Max), Limit::damage(CapPart::Bonus))?
            .edit(W(Max), |w| f![base * bolt + w])
            .trigger(E(_2), Trigger::NextAttacks(hits))
            .combos([
                &[
                    Ability(E(_1)),
                    Ability(Q(_1)),
                    Ability(P(Void)),
                    Ability(R(Max)),
                    Ability(W(Max)),
                    Ability(P(Void)),
                    Ability(E(_1)),
                    Ability(Q(_1)),
                    Ability(P(Void)),
                    Ability(Q(_1)),
                    Attack,
                ],
                &[
                    Ability(W(Max)),
                    Ability(E(_1)),
                    Ability(P(Void)),
                    Ability(E(_1)),
                    Ability(Q(_1)),
                    Ability(P(Void)),
                    Ability(R(Max)),
                    Ability(Q(_1)),
                    Ability(P(Void)),
                    Ability(Q(_1)),
                ],
                &[
                    Ability(W(Max)),
                    Ability(Q(_1)),
                    Ability(P(Void)),
                    Ability(R(Max)),
                    Ability(E(_1)),
                    Ability(P(Void)),
                    Ability(Q(_1)),
                    Ability(Q(_1)),
                    Ability(P(Void)),
                    Ability(Q(_1)),
                ],
                &[
                    Ability(E(_1)),
                    Ability(W(Min)),
                    Ability(P(Void)),
                    Ability(W(Min)),
                    Ability(E(_1)),
                    Ability(P(Void)),
                    Ability(Q(_1)),
                    Ability(W(Min)),
                    Ability(P(Void)),
                    Ability(R(Max)),
                ],
                &[
                    Ability(W(Max)),
                    Ability(E(_1)),
                    Ability(P(Void)),
                    Ability(E(_1)),
                    Ability(Q(_1)),
                    Ability(P(Void)),
                    Ability(Q(_1)),
                    Ability(Q(_1)),
                    Ability(P(Void)),
                ],
                &[
                    Ability(R(Max)),
                    Ability(Q(_1)),
                    Ability(P(Void)),
                    Ability(E(_1)),
                    Ability(E(_1)),
                    Ability(P(Void)),
                    Ability(E(_1)),
                ],
            ])?
            .end()
    }
}
