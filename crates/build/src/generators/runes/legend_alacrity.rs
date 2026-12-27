use super::*;

impl Generator for LegendAlacrity {
    fn generate(&mut self) -> MayFail {
        // Bonus attack speed in percent: a base amount, and more for each stack. The
        // wiki declares both as variables, which the plain description only names
        let [base, per_stack] = self.data.raw_source.capture(regex!(
            r"(?s)#vardefineecho:basealacrity\|([\d.]+)\}\}.*?#vardefineecho:scalingalacrity\|([\d.]+)\}\}"
        ))?;

        let [max_stacks] = self
            .description("description2")?
            .capture(regex!(r"points earned, up to (\d+)"))?;

        self.constant("BASE_ATTACK_SPEED", base)?
            .constant("ATTACK_SPEED_PER_STACK", per_stack)?
            .constant("MAX_STACKS", max_stacks)?;

        Ok(())
    }
}
