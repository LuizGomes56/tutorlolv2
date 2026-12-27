use super::*;

impl Generator for Sett {
    fn generate(&mut self) -> MayFail {
        let monsters = self
            .value("Active", Key::E)?
            .against(Monsters, Formula::Const(0.0));

        let [attacks] = self
            .description(Key::Q, "Active")?
            .capture(regex!(r"empowers his next (\w+) basic attacks"))?;

        // A value written in a shape map changes can't read, by the position of its
        // numbers, as {{fd|3}}% of "3% per 100 bonus AD"
        let (mode, numbers) = self.map_numbers(Key::W, "Damage base Grit ratio")?;
        let [grit, ..] = numbers[..] else {
            return Err("[Sett] W: no number in \"Damage base Grit ratio\"".into());
        };

        // Grit, his resource, caps at a share of his maximum health. The calculator
        // takes it as his mana, see `PlayerStats` in `calculator`
        let [grit_cap] = self
            .description(Key::W, "Passive")?
            .capture(regex!(r"up to a cap of (\d+)% of his maximum health"))?;

        self.constant("GRIT_MAX_HEALTH_RATIO", grit_cap / 100.0)?
            .take("Innate - Heavy Hands", P(Void))?
            // The bonus of Knuckle Down's attacks, without the attack itself
            .take("Physical Damage Per Hit", Q(Min))?
            .edit(Q(Min), |q| f![q - AttackDamage])
            .take("Total Physical Damage", Q(Max))?
            .edit(Q(Max), |q| f![q - attacks * AttackDamage])
            // Haymaker by Grit, his mana: the actual damage with his current Grit, and its
            // range from none to resourceMax
            .take("Damage", W(_1Max))?
            .map_ratio(W(_1Max), mode, &[MaxMana], grit / 100.0)?
            .derive(W(Void), W(_1Max), |w| {
                w.replace_var(MaxMana, &Formula::Var(CurrentMana))
            })?
            .derive(W(_1Min), W(_1Max), |w| {
                w.replace_var(MaxMana, &Formula::Const(0.0))
            })?
            .take("Physical Damage", E(Void))?
            .take("Reduced Damage", R(Min))?
            .take("Physical Damage", R(Max))?
            .damage_type(P(Void), Physical)
            .damage_type(W(Void), Physical)
            .damage_type(W(_1Min), Physical)
            .damage_type(W(_1Max), Physical)
            // Enemies in the line in the middle take true damage instead
            .derive(W(_2), W(Void), |w| w)?
            .derive(W(_2Min), W(_1Min), |w| w)?
            .derive(W(_2Max), W(_1Max), |w| w)?
            .damage_type(W(_2), True)
            .damage_type(W(_2Min), True)
            .damage_type(W(_2Max), True)
            .comment(W(_2), "Haymaker true damage in the center line")
            .comment(
                W(_2Min),
                "Haymaker true damage in the center line, without Grit",
            )
            .comment(
                W(_2Max),
                "Haymaker true damage in the center line, at full Grit",
            )
            .damage_type(R(Min), Physical)
            .damage_type(R(Max), Physical)
            .limit(Q(Min), Limit::damage(CapPart::Damage))?
            .limit(Q(Max), Limit::damage(CapPart::Damage).times(attacks))?
            .edit(E(Void), |e| f![e + monsters])
            .trigger(Q(Min), Trigger::NextAttacks(attacks as u8))
            // Every second punch is a Right Punch
            .trigger(P(Void), Trigger::NthAttack(2))
            .combos([
                &[Ability(Q(Min)), Ability(E(Void)), Ability(R(Max))],
                &[
                    Ability(R(Max)),
                    Ability(E(Void)),
                    Ability(W(Void)),
                    Ability(Q(Min)),
                    Attack,
                    Attack,
                ],
                &[
                    Ability(R(Max)),
                    Ability(E(Void)),
                    Attack,
                    Attack,
                    Ability(Q(Min)),
                    Attack,
                    Attack,
                    Ability(W(Void)),
                ],
                &[
                    Ability(E(Void)),
                    Attack,
                    Attack,
                    Ability(Q(Min)),
                    Attack,
                    Attack,
                    Ability(R(Max)),
                    Attack,
                    Attack,
                    Ability(W(Void)),
                ],
                &[Attack, Attack, Ability(Q(Min)), Attack, Attack],
                &[
                    Attack,
                    Attack,
                    Ability(Q(Min)),
                    Attack,
                    Attack,
                    Ability(E(Void)),
                    Attack,
                    Attack,
                    Ability(W(Void)),
                ],
                &[
                    Ability(E(Void)),
                    Attack,
                    Attack,
                    Ability(Q(Min)),
                    Attack,
                    Attack,
                    Ability(W(Void)),
                ],
                &[
                    Ability(Q(Min)),
                    Ability(E(Void)),
                    Attack,
                    Attack,
                    Ability(W(Void)),
                ],
            ])?
            .end()
    }
}
