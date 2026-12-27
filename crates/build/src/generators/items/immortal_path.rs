use super::*;

impl Generator for ImmortalPath {
    fn generate(&mut self) -> MayFail {
        // Now and Forever, while above half of the maximum health
        let [bonus_damage] = self
            .description(Named("Now and Forever"))?
            .capture(regex!(r"you deal (\d+)% increased damage"))?;

        self.constant("NOW_AND_FOREVER_BONUS_DAMAGE", bonus_damage / 100.0)?;

        Ok(())
    }
}
