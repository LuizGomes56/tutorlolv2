use super::*;

impl Generator for Viktor {
    fn generate(&mut self) -> MayFail {
        // The storm strikes every second over its duration
        let [duration] = self.description(Key::R, "Active")?.capture(regex!(
            r"moving storm for ([\d.]+) seconds, striking a bolt of electricity onto enemies within it every second"
        ))?;

        let ticks = ticks(1.0, duration)?;

        // Death Ray's laser, which deals damage before its aftershock
        let laser = self.value_nth("Magic Damage", 0, Key::E)?;
        let laser = self.map_changed(Key::E, "Laser AP ratio", laser)?;

        self.take("Modified Magic Damage", Q(Void))?
            .map_change(Q(Void), "Discharge base damage")?
            .map_change(Q(Void), "Discharge AP ratio")?
            .take("Magic Damage", Q(Min))?
            .map_change(Q(Min), "Device base damage")?
            .map_change(Q(Min), "Device AP ratio")?
            .take("Total Magic Damage", Q(Max))?
            .take_nth("Magic Damage", 1, E(Min))?
            .take("Total Magic Damage", E(Max))?
            .take("Magic Damage", R(Void))?
            .map_change(R(Void), "Initial base damage")?
            .take("Magic Damage Per Tick", R(Min))?
            .take("Total Magic Damage", R(Max))?;

        let device = self.damage(Q(Min))?;
        let discharge = self.damage(Q(Void))?;
        let aftershock = self.damage(E(Min))?;
        let initial = self.damage(R(Void))?;
        let tick = self.damage(R(Min))?;

        self.set(Q(Max), f![device + discharge])
            .set(E(Max), f![laser + aftershock])
            // The initial hit and its ticks
            .set(R(Max), f![initial + ticks * tick])
            .role(Q(Void), AttackRole::IsAttack)
            .combos([
                &[
                    Ability(R(Void)),
                    Ability(Q(Min)),
                    Ability(E(Max)),
                    Ability(Q(Void)),
                    Attack,
                    Attack,
                ],
                &[
                    Ability(Q(Min)),
                    Ability(Q(Void)),
                    Ability(E(Max)),
                    Ability(R(Void)),
                    Attack,
                    Attack,
                ],
                &[
                    Ability(R(Void)),
                    Ability(Q(Min)),
                    Ability(Q(Void)),
                    Ability(E(Max)),
                    Attack,
                    Attack,
                    Attack,
                ],
                &[
                    Attack,
                    Ability(Q(Min)),
                    Ability(Q(Void)),
                    Ability(E(Max)),
                    Ability(R(Void)),
                    Attack,
                    Attack,
                    Attack,
                ],
                &[Ability(Q(Min)), Ability(Q(Void)), Ability(E(Max))],
            ])?
            .end()
    }
}
