use super::*;

impl Generator for AbyssalMask {
    fn generate(&mut self) -> MayFail {
        // Unmake, on magic damage
        let [bonus_damage] = self
            .description(Named("Unmake"))?
            .capture(regex!(r"(\d+)% increased magic damage"))?;

        self.constant("UNMAKE_BONUS_MAGIC_DAMAGE", bonus_damage / 100.0)?;

        Ok(())
    }
}
