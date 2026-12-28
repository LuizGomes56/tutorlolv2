use super::*;

impl Generator for Jhin {
    fn generate(&mut self) -> MayFail {
        let w_minions = self.ratio_against(Key::W, "minions")?;
        let e_minions = self.ratio_against(Key::E, "minions")?;

        const EVERY_MOMENT_MATTERS: &str = "Innate - Every Moment Matters";

        let attack_damage = self
            .value(EVERY_MOMENT_MATTERS, Key::P)?
            .default_values()
            .ok_or("[Jhin] Every Moment Matters has no values")?
            .into_iter()
            .map(|percent| percent / 100.0)
            .collect::<Vec<_>>();

        // More for each 1% of these stats
        let [crit, attack_speed] = self
            .description(Key::P, EVERY_MOMENT_MATTERS)?
            .capture(regex!(
                r"\+ ([\d.]+)% per 1% critical strike chance\) \(\+ ([\d.]+)% per 1% bonus attack speed\)AD"
            ))?;

        self.constant("EVERY_MOMENT_MATTERS_AD_RATIO", attack_damage)?
            .constant("EVERY_MOMENT_MATTERS_CRIT_RATIO", crit / 100.0)?
            .constant(
                "EVERY_MOMENT_MATTERS_ATTACK_SPEED_RATIO",
                attack_speed / 100.0,
            )?
            .take("Innate - Death In 4 Acts", P(Void))?
            .comment(P(Void), "Fourth shot bonus damage")
            .take("Physical Damage", Q(Min))?
            .take("Maximum Final Bounce Physical Damage", Q(Max))?
            .take("Bonus Damage per Target Death", Q(_1))?
            .damage_type(Q(_1), Physical)
            .take("Physical Damage", W(Void))?
            .take("Magic Damage", E(Void))?
            .take("Minimum Physical Damage per Bullet", R(Min))?
            .take("Maximum Physical Damage per Bullet", R(Max))?
            .take("Minimum Fourth Shot Damage", R(_1Min))?
            .take("Maximum Fourth Shot Damage", R(_1Max))?
            .limit(P(Void), Limit::damage(CapPart::HealthRatio))?
            .edit(W(Void), |w| f![w * w_minions])
            .edit(E(Void), |e| f![e * e_minions])
            // The last of his 4 rounds
            .trigger(P(Void), Trigger::NthAttack(4))
            .combos([
                &[
                    Attack,
                    Ability(E(Void)),
                    Ability(Q(Max)),
                    Ability(W(Void)),
                    Ability(R(Max)),
                    Ability(R(Max)),
                    Ability(R(Max)),
                    Ability(R(Max)),
                    Ability(R(Max)),
                ],
                &[
                    Attack,
                    Ability(E(Void)),
                    Ability(Q(Max)),
                    Ability(W(Void)),
                    Attack,
                ],
                &[Ability(Q(Max)), Attack],
                &[
                    Attack,
                    Ability(E(Void)),
                    Ability(W(Void)),
                    Attack,
                    Attack,
                    Ability(Q(Max)),
                    Attack,
                ],
                &[Attack, Attack, Attack, Ability(Q(Max)), Attack],
                &[
                    Attack,
                    Ability(W(Void)),
                    Attack,
                    Ability(Q(Max)),
                    Attack,
                    Attack,
                ],
            ])?
            .end()
    }
}
