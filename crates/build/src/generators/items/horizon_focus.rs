use super::*;

impl Generator for HorizonFocus {
    fn generate(&mut self) -> MayFail {
        // Hypershot
        let [bonus_damage] = self
            .description(Named("Hypershot"))?
            .capture(regex!(r"increasing your damage dealt to them by (\d+)%"))?;

        self.constant("HYPERSHOT_BONUS_DAMAGE", bonus_damage / 100.0)?;

        Ok(())
    }
}
