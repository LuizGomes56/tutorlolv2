use super::*;

impl Generator for TheCollector {
    fn generate(&mut self) -> MayFail {
        let [execute] = self.description(Named("Death"))?.capture(regex!(
            r"below \{\{as\|([\d.]+)% of their '''maximum''' health\}\}"
        ))?;

        self.constant("DEATH_EXECUTE_MAX_HEALTH_RATIO", execute / 100.0)?;

        Ok(())
    }
}
