use super::*;

impl Generator for Bloodsong {
    fn generate(&mut self) -> MayFail {
        // Expose Weakness, which Spellblade inflicts on champions
        let [melee, ranged] = self
            .description(Named("Spellblade"))?
            .capture(regex!(r"take \{\{rd\|(\d+)%\|(\d+)%\}\} increased damage"))?;

        self.constant("EXPOSE_WEAKNESS_MELEE_DAMAGE", melee / 100.0)?
            .constant("EXPOSE_WEAKNESS_RANGED_DAMAGE", ranged / 100.0)?;

        // Spellblade
        self.damage_type(Physical)
            .trigger(Trigger::Spellblade)
            .min(Named("Spellblade"))?
            .end()
    }
}
