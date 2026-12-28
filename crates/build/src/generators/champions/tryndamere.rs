use super::*;

impl Generator for Tryndamere {
    fn generate(&mut self) -> MayFail {
        // From 0 to the maximum of both
        let Formula::Table { keys, values, .. } = self.value("Innate", Key::P)? else {
            return Err("[Tryndamere] Battle Fury has no table by Fury".into());
        };
        
        let (Some(&fury), Some(&crit_chance)) = (keys.last(), values.last()) else {
            return Err("[Tryndamere] Battle Fury has an empty table".into());
        };

        let attack_damage = self
            .value("Maximum Bonus Attack Damage", Key::Q)?
            .default_values()
            .ok_or("[Tryndamere] Maximum Bonus Attack Damage has no values")?;

        let [missing_health] = self
            .description(Key::Q, "Passive")?
            .capture(regex!(r"maximum amount at ([\d.]+)% missing health"))?;

        self.constant("BATTLE_FURY_MAX_FURY", fury as f64)?
            .constant("BATTLE_FURY_MAX_CRIT_CHANCE", crit_chance)?
            .constant("BLOODLUST_MAX_ATTACK_DAMAGE", attack_damage)?
            .constant("BLOODLUST_MAX_MISSING_HEALTH", missing_health / 100.0)?
            .take("Physical Damage", E(Void))?
            .damage_type(E(Void), Physical)
            .combos([
                &[Ability(E(Void)), Attack],
                &[Attack, Attack, Ability(E(Void)), Attack],
                &[
                    Ability(E(Void)),
                    Attack,
                    Attack,
                    Attack,
                    Attack,
                    Ability(E(Void)),
                    Attack,
                ],
                &[Attack, Ability(E(Void))],
                &[Ability(E(Void)), Attack, Attack, Attack, Attack],
                &[Attack, Attack, Attack, Ability(E(Void)), Attack],
            ])?
            .end()
    }
}
