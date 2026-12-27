use super::*;

impl Generator for Aatrox {
    fn generate(&mut self) -> MayFail {
        let w_minions = self.value("Minion Damage", Key::W)?;
        // A percentage by level, of every cast
        let q_minions = self
            .value("Third Cast", Key::Q)?
            .times(0.01)
            .against(Minions, Formula::Const(1.0));

        let world_ender = self.value("Bonus Attack Damage", Key::R)?;

        // The bonus magic damage, then its cap against monsters
        self.attack_damage_buff(R(Void), world_ender)
            .take_nth("Innate", 0, P(Void))?
            .take("First Cast Damage", Q(_1Min))?
            .take("First Sweetspot Damage", Q(_1Max))?
            .take("Second Cast Damage", Q(_2Min))?
            .take("Second Sweetspot Damage", Q(_2Max))?
            .take("Third Cast Damage", Q(_3Min))?
            .take("Third Sweetspot Damage", Q(_3Max))?
            // The three casts together
            .take("Maximum Non-Minion Non-Sweetspot Damage", Q(Min))?
            .take("Maximum Non-Minion Sweetspot Damage", Q(Max))?
            .take("Physical Damage", W(Min))?
            .take("Total Damage", W(Max))?
            .edit(W(Min), |w| w_minions.clone().against(Minions, w))
            .limit(P(Void), Limit::damage(CapPart::HealthRatio))?;

        // The bonus of the first cast is increased by the next ones and by the Sweetspot,
        // as its base damage
        let monsters = self.bonus_against(Key::Q, "monsters")?;
        let base = |damage: Formula| {
            damage
                .eval(&Sample::new([(QLevel, 1.0), (AttackDamage, 0.0)]))
                .ok_or("[Aatrox] Q has no base damage")
        };
        let first = base(self.damage(Q(_1Min))?)?;

        for id in [
            Q(_1Min),
            Q(_1Max),
            Q(_2Min),
            Q(_2Max),
            Q(_3Min),
            Q(_3Max),
            Q(Min),
            Q(Max),
        ] {
            let increase = base(self.damage(id)?)? / first;
            self.edit(id, |q| f![q * q_minions + increase * monsters]);
        }

        self.role(P(Void), AttackRole::EmpowersAttack)
            .combos([
                &[
                    Ability(Q(_1Min)),
                    Ability(P(Void)),
                    Attack,
                    Ability(W(Min)),
                    Ability(Q(_2Min)),
                    Attack,
                    Ability(W(Min)),
                    Ability(Q(_3Min)),
                    Attack,
                ],
                &[
                    Ability(Q(_1Max)),
                    Ability(P(Void)),
                    Attack,
                    Ability(W(Min)),
                    Ability(Q(_2Max)),
                    Attack,
                    Ability(W(Min)),
                    Ability(Q(_3Max)),
                    Attack,
                ],
                &[
                    Ability(R(Void)),
                    Ability(Q(_1Min)),
                    Ability(W(Min)),
                    Ability(P(Void)),
                    Attack,
                    Ability(Q(_2Min)),
                    Attack,
                    Ability(Q(_3Min)),
                ],
            ])?
            .end()
    }
}
