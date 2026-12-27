use super::*;

impl Generator for LordDominiksRegards {
    fn generate(&mut self) -> MayFail {
        // Giant Slayer
        let [max_damage, max_bonus_health] = self
            .description(Named("Giant Slayer"))?
            .capture(regex!(r"up to a maximum of (\d+)% at (\d+) bonus health"))?;

        self.constant("GIANT_SLAYER_MAX_DAMAGE", max_damage / 100.0)?
            .constant("GIANT_SLAYER_MAX_BONUS_HEALTH", max_bonus_health)?;

        Ok(())
    }
}
