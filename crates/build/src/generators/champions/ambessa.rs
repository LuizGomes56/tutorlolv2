use super::*;

impl Generator for Ambessa {
    fn generate(&mut self) -> MayFail {
        self.take_nth("Medarda Maxim", 0, P(Void))?
            .take_in("Cunning Sweep", "Physical Damage", Q(Min))?
            .take_in("Sundering Slam", "Physical Damage", Q(_1Min))?
            .take_in("Cunning Sweep", "Increased Physical Damage", Q(Max))?
            .take_in("Sundering Slam", "Increased Physical Damage", Q(_1Max))?
            .take("Physical Damage", W(Min))?
            .take("Increased Physical Damage", W(Max))?
            .take("Physical Damage", E(Min))?
            .take("Total Physical Damage", E(Max))?
            .take("Physical Damage", R(Void))?
            .damage_type(P(Void), Physical);

        // Both sweeps' health ratio, of the increased damage, which is halved elsewhere
        let (mode, health) = self.map_value(Key::Q, "Health ratio")?;

        let [increase] = self
            .description_in(Key::Q, "Cunning Sweep", "Active")?
            .capture(regex!(
                r"The damage is (\w+) against enemies hit by the outer edge"
            ))?;

        let [slam_increase] = self
            .description_in(Key::Q, "Sundering Slam", "Active")?
            .capture(regex!(r"The damage is (\w+) against the first enemy hit"))?;

        let monsters = self.bonus_against(Key::Q, "monsters")?;

        for (id, share) in [
            (Q(Max), 1.0),
            (Q(_1Max), 1.0),
            (Q(Min), 1.0 / increase),
            (Q(_1Min), 1.0 / slam_increase),
        ] {
            self.map_ratio(id, mode, &[EnemyMaxHealth], health.clone().times(share))?
                .edit(id, |q| f![q + monsters])
                .limit(id, Limit::health(CapPart::HealthRatio))?;
        }

        self
            .role(P(Void), AttackRole::EmpowersAttack)
            .combos([
                &[
                    Ability(Q(Min)),
                    Ability(E(Max)),
                    Ability(P(Void)),
                    Attack,
                    Ability(Q(Min)),
                    Ability(R(Void)),
                    Ability(P(Void)),
                    Attack,
                ],
                &[
                    Ability(W(Max)),
                    Ability(P(Void)),
                    Attack,
                    Ability(Q(Min)),
                    Ability(P(Void)),
                    Attack,
                    Ability(E(Max)),
                    Ability(P(Void)),
                    Attack,
                    Ability(Q(Min)),
                ],
                &[
                    Ability(R(Void)),
                    Ability(Q(Min)),
                    Ability(W(Max)),
                    Ability(P(Void)),
                    Attack,
                    Ability(Q(Min)),
                    Ability(P(Void)),
                    Attack,
                    Ability(E(Max)),
                    Ability(P(Void)),
                    Attack,
                ],
                &[
                    Ability(E(Max)),
                    Ability(P(Void)),
                    Attack,
                    Ability(Q(Min)),
                    Ability(R(Void)),
                    Ability(P(Void)),
                    Attack,
                    Ability(Q(Min)),
                    Ability(P(Void)),
                    Attack,
                ],
                &[
                    Ability(Q(Min)),
                    Ability(P(Void)),
                    Attack,
                    Ability(E(Max)),
                    Ability(P(Void)),
                    Attack,
                    Ability(R(Void)),
                    Ability(Q(Min)),
                ],
                &[
                    Ability(Q(Min)),
                    Ability(P(Void)),
                    Attack,
                    Ability(E(Max)),
                    Ability(P(Void)),
                    Attack,
                    Ability(Q(Min)),
                    Ability(W(Max)),
                ],
            ])?
        .end()
    }
}
