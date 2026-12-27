use super::*;

impl Generator for Riftmaker {
    fn generate(&mut self) -> MayFail {
        // Void Corruption
        let [damage_per_second, max_damage] =
            self.description(Named("Void Corruption"))?.capture(regex!(
                r"For each second .* deal (\d+)% increased damage, stacking up to \d+ times for a total of (\d+)%"
            ))?;

        self.constant(
            "VOID_CORRUPTION_DAMAGE_PER_SECOND",
            damage_per_second / 100.0,
        )?
        .constant("VOID_CORRUPTION_MAX_DAMAGE", max_damage / 100.0)?;

        // Void Infusion
        let void_infusion = self.stat_ratio(Named("Void Infusion"))?;

        self.constant("VOID_INFUSION_BONUS_HEALTH_RATIO", void_infusion)?;

        Ok(())
    }
}
