use super::*;

impl Generator for Udyr {
    fn generate(&mut self) -> MayFail {
        // A percentage by level
        let minions = self
            .value_nth("Active - Stance", 1, Key::R)?
            .times(0.01)
            .against(Minions, Formula::Const(1.0));

        // The attacks the stance empowers, of which the total is
        let attacks = self.empowered_attacks(Key::Q, "Active - Stance")?;

        // "{{fd|1.5}}% per 100 bonus AD", by the position of its numbers
        let (mode, numbers) = self.map_numbers(Key::Q, "Bonus AD ratio")?;
        let [per_100, ..] = numbers[..] else {
            return Err("[Udyr] Q: no number in \"Bonus AD ratio\"".into());
        };

        // The changes of Awaken, by the position of their numbers too
        let (awaken_mode, numbers) = self.map_numbers(Key::Q, "Awaken bonus AD ratio")?;
        let [awaken_per_100, ..] = numbers[..] else {
            return Err("[Udyr] Q: no number in \"Awaken bonus AD ratio\"".into());
        };

        // "{{pp|1 to 2|key=%}}" at levels 1 to 18
        let subject = "Awaken lightning target health ratio per hit";
        let (_, numbers) = self.map_numbers(Key::Q, subject)?;
        let [low, high] = numbers[..] else {
            return Err("[Udyr] Q: no range in Awaken's health ratio".into());
        };

        let lightning = f![low / 100 + (high - low) / 17 / 100 * (Level - 1)];
        let (_, numbers) = self.map_numbers(Key::Q, "Awaken lightning AP ratio per hit")?;
        let [lightning_per_100, ..] = numbers[..] else {
            return Err("[Udyr] Q: no number in Awaken's AP ratio".into());
        };

        let (storm_mode, numbers) = self.map_numbers(Key::R, "Awakened total ratio")?;
        let [storm_per_100, ..] = numbers[..] else {
            return Err("[Udyr] R: no number in \"Awakened total ratio\"".into());
        };

        let [strikes] = self
            .description(Key::Q, "Recast - Awaken")?
            .capture(regex!(r"strike with lightning\s*(\d+) times"))?;

        // Minions take at least this from each strike
        let minimum = self
            .value_nth("Recast - Awaken", 4, Key::Q)?
            .against(Minions, Formula::Const(0.0));

        let storm_attacks = self.empowered_attacks(Key::R, "Active - Stance")?;

        self.take("Bonus Physical Damage", Q(Min))?
            .take("Bonus Physical Damage On-Hit", Q(Void))?
            .take("Total Physical Damage", Q(Max))?
            .map_ratio(Q(Min), mode, &[EnemyMaxHealth, BonusAd], per_100 / 100.0)?
            .map_ratio(
                Q(Max),
                mode,
                &[EnemyMaxHealth, BonusAd],
                f64::from(attacks) * per_100 / 100.0,
            )?
            // What Awaken adds to each of those attacks
            .take_nth("Recast - Awaken", 1, Q(_1))?
            .map_ratio(
                Q(_1),
                awaken_mode,
                &[EnemyMaxHealth, BonusAd],
                awaken_per_100 / 100.0,
            )?
            .damage_type(Q(_1), Physical)
            .comment(Q(_1), "Awaken: additional damage of each empowered attack")
            .trigger(Q(_1), Trigger::NextAttacks(attacks))
            // Its lightning, which strikes several times on each attack
            .take_nth("Recast - Awaken", 2, Q(_2))?
            .map_ratio(Q(_2), awaken_mode, &[EnemyMaxHealth], lightning)?
            .map_ratio(
                Q(_2),
                awaken_mode,
                &[EnemyMaxHealth, AbilityPower],
                lightning_per_100 / 100.0,
            )?
            .edit(Q(_2), |q| q.max(minimum.clone()))
            .limit(Q(_2), Limit::damage(CapPart::Damage))?
            .edit(Q(_2), |q| f![strikes * q])
            .damage_type(Q(_2), Magic)
            .comment(Q(_2), "Awaken: lightning strikes of each empowered attack")
            .trigger(Q(_2), Trigger::NextAttacks(attacks))
            .take_nth("Active - Stance", 0, R(Void))?
            .comment(R(Void), "Each empowered attack")
            .trigger(R(Void), Trigger::NextAttacks(storm_attacks))
            .take_nth("Recast - Awaken", 1, R(_1))?
            .map_ratio(
                R(_1),
                storm_mode,
                &[EnemyMaxHealth, AbilityPower],
                storm_per_100 / 100.0,
            )?
            .comment(R(_1), "Awaken: total additional damage")
            .take("Magic Damage per Tick", R(Min))?
            .take("Total Magic Damage", R(Max))?;

        // The blizzard ticks every few seconds over its duration
        let [duration, every] = self.description(Key::R, "Active - Stance")?.capture(regex!(
            r"blizzard around himself for ([\d.]+) seconds that deals magic damage every ([\d.]+) seconds"
        ))?;

        let ticks = ticks(every, duration)?;
        // The limits of the storm are of each tick
        let storm = Limit::damage(CapPart::PerTick).times(ticks);
        let (mode, per_second) = self.map_value(Key::R, "Base damage per second")?;
        let tick = self
            .map_base(R(Min), mode, per_second.times(every))?
            .damage(R(Min))?;

        self.set(R(Max), f![ticks * tick])
            .damage_type(Q(Void), Physical)
            .damage_type(Q(Min), Physical)
            .damage_type(Q(Max), Physical)
            // The stance empowers its next attacks, and its on-hit damage lasts a
            // while
            .trigger(Q(Min), Trigger::NextAttacks(attacks))
            .trigger(Q(Void), Trigger::WhileActive)
            .edit(R(Min), |r| f![r * minions])
            .edit(R(Max), |r| f![r * minions])
            .edit(R(_1), |r| f![r * minions])
            .limit(R(_1), storm.minimum())?
            .limit(R(_1), storm)?
            .limit(Q(Min), Limit::damage(CapPart::Bonus))?
            // The cap is of each attack
            .limit(
                Q(Max),
                Limit::damage(CapPart::Bonus).times(f64::from(attacks)),
            )?
            .end()
    }
}
