use super::*;

impl Generator for GuinsoosRageblade {
    fn generate(&mut self) -> MayFail {
        // Attack speed in percent for each stack, up to a maximum
        let [attack_speed, max_stacks] =
            self.description(Named("Seething Strike"))?.capture(regex!(
                r"\|(\d+)% '''bonus''' attack speed\}\} for \d+ seconds, stacking up to (\d+) times"
            ))?;

        self.constant("SEETHING_STRIKE_ATTACK_SPEED_PER_STACK", attack_speed)?
            .constant("SEETHING_STRIKE_MAX_STACKS", max_stacks)?
            // Wrath
            .damage_type(Magic)
            .trigger(Trigger::EveryHit)
            .min(Named("Wrath"))?
            .end()
    }
}
