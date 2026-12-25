use super::*;

impl Generator for ZazZaksRealmspike {
    fn generate(&mut self) -> MayFail {
        // Explosion after dealing ability damage. The cap against monsters is of the
        // whole damage: its part is named after the last scaling before it
        let damage = self.formula(Named("Void Explosion"))?;
        let damage = self.limit(Named("Void Explosion"), CapPart::HealthRatio, damage)?;

        self.damage_type(Magic).set_min(damage).end()
    }
}
