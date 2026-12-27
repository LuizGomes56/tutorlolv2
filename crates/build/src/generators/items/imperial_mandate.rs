use super::*;

impl Generator for ImperialMandate {
    fn generate(&mut self) -> MayFail {
        // Command, on the marked champion
        let [bonus_damage] = self.description(Named("Command"))?.capture(regex!(
            r"increasing the damage they take from all sources by (\d+)%"
        ))?;

        self.constant("COMMAND_BONUS_DAMAGE", bonus_damage / 100.0)?;

        Ok(())
    }
}
