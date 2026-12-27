use super::*;

impl Generator for Neeko {
    fn generate(&mut self) -> MayFail {
        let q_monsters = self
            .value("Bonus Monster Damage", Key::Q)?
            .against(Monsters, Formula::Const(0.0));

        let w_monsters = self.bonus_against(Key::W, "monsters")?;

        self.take("Subsequent Magic Damage", Q(_1))?
            .map_change(Q(_1), "Second and third hit base damage")?
            .take("Initial Magic Damage", Q(Min))?
            .map_change(Q(Min), "Initial hit base damage")?
            .take("Total Maximum Magic Damage", Q(Max))?
            .take("Bonus Magic Damage", W(Void))?
            .trigger(W(Void), Trigger::NthOnhit(3))
            .map_change(W(Void), "On-hit base damage")?
            .map_change(W(Void), "On-hit AP ratio")?
            .take("Magic Damage", E(Void))?
            .take("Magic Damage", R(Void))?;

        let initial = self.damage(Q(Min))?;
        let subsequent = self.damage(Q(_1))?;

        self.set(Q(Max), initial + subsequent.scale(2.))
            // Each of the three blooms deals it
            .edit(Q(Min), |q| f![q + q_monsters])
            .edit(Q(_1), |q| f![q + q_monsters])
            .edit(Q(Max), |q| f![q + 3 * q_monsters])
            .edit(W(Void), |w| f![w + w_monsters])
            .combos([
                &[
                    Ability(E(Void)),
                    Ability(Q(Max)),
                    Attack,
                    Ability(W(Void)),
                    Ability(R(Void)),
                ],
                &[Ability(Q(_1)), Attack, Ability(W(Void))],
            ])?
            .end()
    }
}
