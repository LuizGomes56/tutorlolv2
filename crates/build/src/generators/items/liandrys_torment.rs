use super::*;

impl Generator for LiandrysTorment {
    fn generate(&mut self) -> MayFail {
        // Torment: damage per tick, and the total over 3 seconds. Each has its own
        // cap against monsters
        let tick = self.formula(Named("Torment"))?;
        let tick = self.limit(Named("Torment"), CapPart::PerTick, tick)?;
        let total = self.alternate_formula(Named("Torment"))?;
        let total = self.limit(Named("Torment"), CapPart::HealthRatio, total)?;

        self.damage_type(Magic).set_min(tick).set_max(total).end()
    }
}
