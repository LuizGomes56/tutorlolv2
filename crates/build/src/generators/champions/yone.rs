use super::*;

impl Generator for Yone {
    fn generate(&mut self) -> MayFail {
        // The limits are of both halves of the damage, and `mix` adds them
        let w_minimum = self
            .value_nth("Active", 0, Key::W)?
            .times(0.5)
            .against(Minions, Formula::Const(0.0));

        let mix = |dmg: Formula| f![((dmg) * MagicMultiplier) + ((dmg) * PhysicalMultiplier)];

        self.take("Critical Strike Damage", Q(Max))?
            .take("Physical Damage", Q(Min))?
            .take("Magic Damage", W(Void))?
            .edit(W(Void), |w| w.max(w_minimum.clone()))
            .limit(W(Void), Limit::damage(CapPart::Damage).times(0.5))?
            .edit(W(Void), mix)
            .take("Magic Damage", R(Void))?
            .edit(R(Void), mix)
            .damage_type(W(Void), Mixed)
            .damage_type(R(Void), Mixed)
            // Soul Unbound's recast deals a share of the damage stored, `stacks`
            .take("Damage Stored", E(Void))?
            .comment(E(Void), "Soul Unbound recast, share of the damage stored")
            .combos([
                &[
                    Ability(R(Void)),
                    Ability(Q(Min)),
                    Ability(W(Void)),
                    Attack,
                    Attack,
                    Ability(Q(Min)),
                ],
                &[
                    Ability(Q(Min)),
                    Attack,
                    Ability(W(Void)),
                    Attack,
                    Attack,
                    Ability(Q(Min)),
                    Ability(R(Void)),
                    Ability(Q(Min)),
                ],
                &[
                    Ability(R(Void)),
                    Ability(Q(Min)),
                    Attack,
                    Ability(W(Void)),
                    Attack,
                    Attack,
                    Ability(Q(Min)),
                ],
                &[
                    Ability(Q(Min)),
                    Attack,
                    Ability(R(Void)),
                    Attack,
                    Ability(W(Void)),
                    Attack,
                    Ability(Q(Min)),
                    Attack,
                ],
                &[
                    Ability(Q(Min)),
                    Ability(Q(Min)),
                    Ability(Q(Min)),
                    Attack,
                    Ability(W(Void)),
                    Attack,
                    Attack,
                ],
            ])?
            .end()
    }
}
