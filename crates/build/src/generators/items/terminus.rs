use super::*;

impl Generator for Terminus {
    fn generate(&mut self) -> MayFail {
        // Juxtaposition: penetration of the Dark hits at maximum stacks, in percent as
        // the penetration of the engine
        let [max_stacks, penetration] = self
            .description(Named("Juxtaposition"))?
            .capture(regex!(
                r"stacks up to (\d+) times.*''Dark'' hits grant (\d+)% \{\{as\|armor penetration\}\}"
            ))?;

        let on_modes = self
            .map_texts(regex!(
                r"^Armor and magic penetration per Dark stack changed to"
            ))?
            .into_iter()
            .map(|(mode, text)| {
                let [penetration] = text.capture(regex!(r"(\d+)%"))?;
                Ok((mode, max_stacks * penetration))
            })
            .collect::<MayFail<Vec<_>>>()?;

        self.constant("JUXTAPOSITION_MAX_PENETRATION", max_stacks * penetration)?
            .map_constant("JUXTAPOSITION_MAX_PENETRATION", on_modes)?;

        // Shadow
        self.damage_type(Magic)
            .trigger(Trigger::EveryHit)
            .min(Named("Shadow"))?
            .end()
    }
}
