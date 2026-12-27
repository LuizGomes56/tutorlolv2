use super::*;

impl Generator for PressTheAttack {
    fn generate(&mut self) -> MayFail {
        for attack in [Melee, Ranged] {
            let damage = self.native("description", attack, SourceForm::Base)?;
            self.assign(attack, Min, &damage);
        }

        // After the third stack
        let [bonus_damage] = self
            .description("description")?
            .capture(regex!(r"(\d+)% increased damage against champions"))?;

        self.constant("BONUS_DAMAGE", bonus_damage / 100.0)?
            .damage_type(Adaptive)
            .end()
    }
}
