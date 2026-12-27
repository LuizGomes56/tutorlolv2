use super::*;

impl Generator for HauntingGuise {
    fn generate(&mut self) -> MayFail {
        // Madness, at maximum stacks
        let [bonus_damage] = self.description(Named("Madness"))?.capture(regex!(
            r"increased damage, stacking up to \d+ times for a total of (\d+)%"
        ))?;

        self.constant("MADNESS_MAX_DAMAGE", bonus_damage / 100.0)?;

        Ok(())
    }
}
