use super::*;

impl Generator for JackOfAllTrades {
    fn generate(&mut self) -> MayFail {
        // Adaptive force at two numbers of stacks, the second on top of the first
        let [stacks, force, max_stacks, completion] =
            self.description("description2")?.capture(regex!(
                r"At (\d+) Jack stacks, gain (\d+)\. At (\d+) Jack stacks, gain an additional (\d+)"
            ))?;

        self.constant("STACKS", stacks)?
            .constant("ADAPTIVE_FORCE", force)?
            .constant("COMPLETION_STACKS", max_stacks)?
            .constant("COMPLETION_ADAPTIVE_FORCE", completion)?;

        Ok(())
    }
}
