use super::*;

impl Generator for Twitch {
    fn generate(&mut self) -> MayFail {
        let spray_and_pray = self.value("Bonus Attack Damage", Key::R)?;

        self.attack_damage_buff(R(Void), spray_and_pray)
            .take_nth("Deadly Venom", 0, P(Min))?
            .take_nth("Deadly Venom", 1, P(Max))?
            .take_nth("Deadly Venom", 2, P(_1Min))?
            .take_nth("Deadly Venom", 3, P(_1Max))?
            .take("Base Physical Damage", E(Void))?
            .take("Physical Damage Per Stack", E(_1))?
            .map_change(E(_1), "Bonus AD ratio per stack")?;

        // Deadly Venom ticks every second over its duration: per stack, the ticks of 1
        // stack and of every stack
        let [duration, stacks] = self.description(Key::P, "Innate")?.capture(regex!(
            r"Deadly Venom for ([\d.]+) seconds.*?stacking up to (\d+) times"
        ))?;

        let ticks = ticks(1.0, duration)?;
        let (mode, per_tick) = self.map_value(Key::P, "AP ratio per tick")?;

        self.map_ratio(P(Min), mode, &[AbilityPower], per_tick.clone())?
            .map_ratio(P(Max), mode, &[AbilityPower], per_tick.clone().times(ticks))?
            .map_ratio(
                P(_1Min),
                mode,
                &[AbilityPower],
                per_tick.clone().times(stacks),
            )?
            .map_ratio(
                P(_1Max),
                mode,
                &[AbilityPower],
                per_tick.times(stacks * ticks),
            )?;

        // Contaminate's damages of 1 and of every stack: physical by stack and
        // magic by AP per stack, each against its own resistance
        let base = self.damage(E(Void))?;
        let per_stack = self.damage(E(_1))?;
        let magic = self.value("Active", Key::E)?;
        let magic = self.map_changed(Key::E, "AP ratio per stack", magic)?;

        self.derive(E(Min), E(Void), |_| {
            f![(base + per_stack) * PhysicalMultiplier + magic * MagicMultiplier]
        })?
        .derive(E(Max), E(Void), |_| {
            f![(base + stacks * per_stack) * PhysicalMultiplier + stacks * magic * MagicMultiplier]
        })?
        .damage_type(E(Min), Mixed)
        .damage_type(E(Max), Mixed)
        .comment(E(Min), "Mixed Damage with 1 stack")
        .comment(E(Max), "Mixed Damage with every stack");

        self.combos([
            &[
                Ability(R(Void)),
                Attack,
                Attack,
                Ability(E(Void)),
                Attack,
                Attack,
            ],
            &[
                Ability(R(Void)),
                Attack,
                Attack,
                Attack,
                Ability(E(Void)),
                Attack,
                Attack,
            ],
            &[Ability(R(Void)), Attack, Attack, Attack, Ability(E(Void))],
            &[
                Attack,
                Attack,
                Attack,
                Attack,
                Ability(E(Void)),
                Attack,
                Attack,
                Attack,
            ],
            &[Attack, Attack, Attack, Attack, Ability(E(Void))],
            &[Attack, Attack, Attack, Ability(E(Void))],
            &[
                Attack,
                Attack,
                Ability(R(Void)),
                Attack,
                Attack,
                Ability(E(Void)),
            ],
        ])?
        .end()
    }
}
