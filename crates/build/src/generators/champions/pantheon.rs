use super::*;

impl Generator for Pantheon {
    fn generate(&mut self) -> MayFail {
        let minions = self.ratio_against(Key::Q, "minions")?;
        let monsters = self.ratio_against(Key::Q, "monsters")?;
        let changed = |q| f![q * minions * monsters];
        let strikes_to_minions = self.ratio_against(Key::E, "minions")?;

        let grand_starfall_armor_penetration = self
            .value("Armor Penetration", Key::R)?
            .default_values()
            .ok_or("[Pantheon] Armor Penetration has no values")?;

        self.constant(
            "GRAND_STARFALL_ARMOR_PENETRATION",
            grand_starfall_armor_penetration,
        )?;

        // A value written in a shape map changes can't read, by the position of its
        // numbers, as {{fd|3}}% of "3% per 100 bonus AD"
        let (mode, numbers) = self.map_numbers(Key::W, "AP ratio")?;
        let [per_100, ..] = numbers[..] else {
            return Err("[Pantheon] W: no number in \"AP ratio\"".into());
        };

        // Mortal Will's empowered attack strikes several times, each hit applying
        // on-hit effects, see `ChampionId::onhits`
        let [strikes] = self
            .description(Key::W, "Mortal Will")?
            .capture(regex!(r"strike the target (\d+) times"))?;

        self.constant("W_EMPOWERED_STRIKES", strikes)?
            .take("Hurl Physical Damage", Q(_1Max))?
            .take("Hurl Secondary Physical Damage", Q(_1Min))?
            .take("Increased Hurl Damage", Q(_2Max))?
            .take("Increased Hurl Secondary Damage", Q(_2Min))?
            .take("Increased Thrust Damage", Q(_3Max))?
            .take("Thrust Physical Damage", Q(_3Min))?
            .take("Mortal Will", Q(Void))?
            .damage_type(Q(Void), Physical)
            .comment(Q(Void), "Mortal Will: bonus damage of the empowered Comet Spear")
            .edit(Q(Void), changed)
            .take("Physical Damage", W(Void))?
            .map_ratio(
                W(Void),
                mode,
                &[EnemyMaxHealth, AbilityPower],
                per_100 / 100.0,
            )?
            .take_nth("Mortal Will", 0, W(_1))?
            .damage_type(W(_1), Physical)
            .comment(W(_1), "Mortal Will: empowered attack damage per hit")
            .take_nth("Mortal Will", 1, W(_2))?
            .damage_type(W(_2), Physical)
            .comment(
                W(_2),
                &format!("Mortal Will: empowered attack, {strikes} hits"),
            )
            .role(W(_1), AttackRole::IsAttack)
            .role(W(_2), AttackRole::IsAttack)
            .take("Physical Damage", E(Void))?
            .take("Magic Damage", R(Max))?
            .take("Reduced Damage", R(Min))?
            // Comet Spear's thrust while landing, by its rank
            .take("Active", R(_1))?
            .damage_type(W(Void), Physical)
            .damage_type(E(Void), Physical)
            .take_nth("Active", 1, E(_1))?
            .damage_type(E(_1), Physical)
            .edit(E(_1), |e| f![e * strikes_to_minions])
            .comment(E(_1), "Strikes of the whole channel")
            .damage_type(R(_1), Physical)
            .damage_type(R(Min), Magic)
            .damage_type(R(Max), Magic)
            .edit(Q(_1Min), changed)
            .edit(Q(_1Max), changed)
            .edit(Q(_2Min), changed)
            .edit(Q(_2Max), changed)
            .edit(Q(_3Min), changed)
            .edit(Q(_3Max), changed)
            .limit(W(Void), Limit::damage(CapPart::Damage).minimum())?
            .limit(W(Void), Limit::damage(CapPart::Damage))?
            .combos([
                &[
                    Ability(R(Max)),
                    Ability(Q(_1Max)),
                    Attack,
                    Ability(W(Void)),
                    Attack,
                    Ability(E(Void)),
                    Attack,
                    Ability(Q(_1Max)),
                ],
                &[
                    Ability(R(Max)),
                    Ability(W(Void)),
                    Attack,
                    Ability(Q(_1Max)),
                    Attack,
                    Ability(E(Void)),
                ],
                &[
                    Ability(Q(_1Max)),
                    Attack,
                    Ability(W(Void)),
                    Attack,
                    Ability(E(Void)),
                    Attack,
                    Ability(Q(_1Max)),
                ],
                &[
                    Ability(W(Void)),
                    Attack,
                    Ability(Q(_1Max)),
                    Attack,
                    Ability(E(Void)),
                ],
                &[
                    Ability(W(Void)),
                    Ability(Q(_1Max)),
                    Attack,
                    Ability(E(Void)),
                ],
                &[
                    Ability(W(Void)),
                    Attack,
                    Ability(Q(_1Max)),
                    Ability(E(Void)),
                ],
            ])?
            .end()
    }
}
