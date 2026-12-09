use super::*;

impl Generator for BladeOfTheRuinedKing {
    fn generate(&mut self) -> MayFail {
        let melee = self.formula_for(Named("Mist's Edge"), Melee)?;
        let ranged = self.formula_for(Named("Mist's Edge"), Ranged)?;

        // Old formula in which basic attack is included as well as the physical
        // damage multiplier
        //
        // let ratio = |attack_type| -> MayFail<Formula> {
        //     Ok(self
        //         .formula_for(Named("Mist's Edge"), attack_type)?
        //         .replace_var(EnemyCurrentHealth, &Formula::Const(1.0)))
        // };
        //
        // let melee_ratio = ratio(Melee)?;
        // let ranged_ratio = ratio(Ranged)?;
        //
        // let damage = |scaling: Formula| {
        //     let modifier = f![(1 - scaling * PhysicalMultiplier)];
        //     f![EnemyCurrentHealth
        //         - ((scaling * EnemyCurrentHealth * modifier - AttackDamage
        //             + AttackDamage * modifier)
        //             / scaling)]
        // };

        self.damage_type(Physical)
            .trigger(Trigger::EveryHit)
            .assign(Melee, Min, melee)
            .assign(Ranged, Min, ranged)
            .end()
    }
}
