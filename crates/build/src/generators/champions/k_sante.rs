use super::*;

impl Generator for KSante {
    fn generate(&mut self) -> MayFail {
        // "{{pp|2 + (2-1)/17*(x-1) for 20|key=%}}" of the target's maximum health, by
        // the position of its numbers: a start and its growth to level 18
        let (mode, numbers) = self.map_numbers(Key::P, "Health ratio")?;
        let [start, high, low, levels, ..] = numbers[..] else {
            return Err("[KSante] P: no growth in \"Health ratio\"".into());
        };

        let health = f![start / 100 + (high - low) / levels / 100 * (Level - 1)];

        // All Out's bonus true damage at the end of the channel
        let all_out = self.value("Maximum Bonus True Damage", Key::W)?;

        self.take_nth("Innate", 0, P(Void))?
            .damage_type(P(Void), Physical)
            .comment(P(Void), "Mark consumption bonus damage")
            .map_ratio(P(Void), mode, &[EnemyMaxHealth], health)?
            .limit(P(Void), Limit::health(CapPart::HealthRatio))?
            .take("Physical Damage", Q(Void))?
            .take("Physical Damage", W(Min))?
            // Path Maker's cap doesn't mention the true damage of All Out
            .limit(W(Min), Limit::damage(CapPart::Damage))?
            // Abilities deal it too, but combos only add it to attacks
            .take("All Out Bonus", P(_1))?
            .damage_type(P(_1), Physical)
            .trigger(P(_1), Trigger::WhileActive)
            .comment(P(_1), "All Out: bonus damage of each attack and ability")
            .derive(W(Max), W(Min), |w| {
                f![(w) * PhysicalMultiplier + (all_out) * TrueMultiplier]
            })?
            .damage_type(W(Max), Mixed)
            .take("Strike Physical Damage", R(Min))?
            .take("Total Physical Damage", R(Max))?;

        // Against minions, its term of the target's health has a minimum instead
        let minimum = self
            .value_nth("Innate", 1, Key::P)?
            .against(Minions, Formula::Const(0.0));

        let mark = self
            .damage(P(Void))?
            .edit_health(&|health| health.max(minimum.clone()))
            .ok_or("[KSante] P has no single term of the target's health")?;

        self.set(P(Void), mark)
            .role(P(Void), AttackRole::EmpowersAttack)
            .combos([
                &[
                    Ability(Q(Void)),
                    Ability(P(Void)),
                    Attack,
                    Ability(R(Max)),
                    Ability(P(_1)),
                    Ability(P(Void)),
                    Attack,
                    Ability(W(Max)),
                    Ability(P(Void)),
                    Attack,
                    Ability(Q(Void)),
                    Ability(P(Void)),
                    Attack,
                ],
                &[
                    Ability(R(Max)),
                    Ability(P(_1)),
                    Ability(Q(Void)),
                    Ability(P(Void)),
                    Attack,
                    Ability(W(Max)),
                    Ability(P(Void)),
                    Attack,
                    Ability(Q(Void)),
                ],
                &[
                    Ability(Q(Void)),
                    Ability(Q(Void)),
                    Ability(Q(Void)),
                    Ability(R(Max)),
                    Ability(P(_1)),
                    Ability(P(Void)),
                    Attack,
                    Ability(W(Max)),
                    Ability(P(Void)),
                    Attack,
                    Ability(Q(Void)),
                ],
                &[
                    Ability(W(Max)),
                    Ability(P(Void)),
                    Attack,
                    Ability(Q(Void)),
                    Ability(P(Void)),
                    Attack,
                    Ability(R(Max)),
                    Ability(P(_1)),
                    Ability(P(Void)),
                    Attack,
                    Ability(Q(Void)),
                    Ability(P(Void)),
                    Attack,
                ],
                &[
                    Attack,
                    Ability(Q(Void)),
                    Ability(P(Void)),
                    Attack,
                    Ability(R(Max)),
                    Ability(P(_1)),
                    Ability(P(Void)),
                    Attack,
                    Ability(W(Max)),
                    Ability(P(Void)),
                    Attack,
                    Ability(Q(Void)),
                    Ability(P(Void)),
                    Attack,
                ],
                &[
                    Ability(Q(Void)),
                    Ability(P(Void)),
                    Attack,
                    Attack,
                    Attack,
                    Ability(Q(Void)),
                    Ability(P(Void)),
                    Attack,
                    Ability(W(Max)),
                    Ability(P(Void)),
                    Attack,
                    Ability(Q(Void)),
                ],
                &[
                    Ability(Q(Void)),
                    Ability(P(Void)),
                    Attack,
                    Attack,
                    Attack,
                    Ability(Q(Void)),
                    Ability(P(Void)),
                    Attack,
                    Attack,
                    Attack,
                    Ability(Q(Void)),
                    Ability(P(Void)),
                    Attack,
                ],
            ])?
            .end()
    }
}
