use super::*;

impl Generator for Thresh {
    fn generate(&mut self) -> MayFail {
        let [ability_power, armor] = self.description(Key::P, "Soul")?.capture(regex!(
            r"gains ([\d.]+) ability power and ([\d.]+) bonus armor"
        ))?;

        self.constant("SOUL_ABILITY_POWER", ability_power)?
            .constant("SOUL_ARMOR", armor)?
            .take("Magic Damage", Q(Void))?
            .take("Magic Damage", E(Void))?
            .take("Minimum Bonus Magic Damage", E(_1Min))?
            .take("Maximum Bonus Magic Damage", E(_1Max))?
            .take("Magic Damage", R(Void))?
            .trigger(E(_1Min), Trigger::EveryHit)
            .combos([
                &[
                    Ability(Q(Void)),
                    Ability(Q(Void)),
                    Ability(E(Void)),
                    Ability(R(Void)),
                    Attack,
                ],
                &[Ability(Q(Void)), Ability(Q(Void)), Ability(E(Void)), Attack],
                &[Ability(Q(Void)), Ability(R(Void)), Ability(E(Void)), Attack],
                &[Ability(E(Void)), Ability(Q(Void)), Ability(R(Void)), Attack],
                &[Ability(R(Void)), Ability(E(Void)), Ability(Q(Void)), Attack],
                &[Ability(E(Void)), Ability(Q(Void)), Attack],
                &[Ability(Q(Void)), Ability(E(Void)), Attack],
                &[
                    Ability(E(Void)),
                    Attack,
                    Ability(Q(Void)),
                    Ability(Q(Void)),
                    Attack,
                ],
                &[Attack, Ability(E(Void)), Attack],
            ])?
            .end()
    }
}
