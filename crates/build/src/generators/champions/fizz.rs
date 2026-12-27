use super::*;

impl Generator for Fizz {
    fn generate(&mut self) -> MayFail {
        let monsters = self.bonus_against(Key::W, "monsters")?;
        let attack = self.value("Active", Key::Q)?;

        self.take("Magic Damage", Q(Void))?
            .take("Active Magic Damage", W(Void))?
            .take("Active On-Hit Magic Damage", W(_1))?
            .take("Total Passive Magic Damage", W(_2))?
            // Each hit renews the rend, which counts once; one of its ticks can be
            // listed on its own
            .trigger(W(_2), Trigger::FirstHit)
            .take("Passive Magic Damage per Tick", W(_3))?
            // Its active's on-hit damage, for a while
            .trigger(W(_1), Trigger::WhileActive)
            .take_in("Trickster", "Magic Damage", E(Void))?
            .take("Chomper Damage", R(_1))?
            .take("Guppy Damage", R(Min))?
            .take("Gigalodon Damage", R(Max))?
            // Its damage is magic, plus a basic attack's as physical damage
            .edit(Q(Void), |q| {
                f![(q) * MagicMultiplier + (attack) * PhysicalMultiplier]
            })
            .damage_type(Q(Void), Mixed)
            .comment(Q(Void), "Mixed Damage")
            .role(Q(Void), AttackRole::AppliesOnhit)
            .edit(W(Void), |w| f![w + monsters])
            .edit(W(_1), |w| f![w + monsters])
            .role(W(Void), AttackRole::EmpowersAttack)
            .combos([
                &[
                    Ability(Q(Void)),
                    Ability(R(Max)),
                    Ability(E(Void)),
                    Ability(E(Void)),
                    Attack,
                    Ability(W(Void)),
                    Attack,
                ],
                &[
                    Ability(E(Void)),
                    Attack,
                    Ability(W(Void)),
                    Attack,
                    Ability(W(_1)),
                    Ability(Q(Void)),
                ],
                &[Ability(Q(Void)), Ability(R(Max))],
                &[
                    Ability(E(Void)),
                    Ability(W(Void)),
                    Attack,
                    Ability(W(_1)),
                    Ability(Q(Void)),
                ],
                &[
                    Ability(E(Void)),
                    Ability(E(Void)),
                    Attack,
                    Ability(W(Void)),
                    Attack,
                    Ability(W(_1)),
                    Ability(Q(Void)),
                ],
                &[
                    Ability(R(Max)),
                    Ability(E(Void)),
                    Attack,
                    Ability(W(Void)),
                    Attack,
                    Ability(W(_1)),
                    Ability(Q(Void)),
                ],
                &[
                    Ability(R(Max)),
                    Attack,
                    Ability(E(Void)),
                    Ability(W(Void)),
                    Attack,
                    Ability(W(_1)),
                    Ability(Q(Void)),
                ],
                &[
                    Ability(R(Max)),
                    Ability(Q(Void)),
                    Attack,
                    Ability(E(Void)),
                    Ability(E(Void)),
                    Ability(W(Void)),
                    Attack,
                ],
                &[
                    Ability(E(Void)),
                    Attack,
                    Ability(W(Void)),
                    Attack,
                    Ability(W(_1)),
                    Ability(Q(Void)),
                    Attack,
                ],
                &[
                    Ability(Q(Void)),
                    Attack,
                    Ability(E(Void)),
                    Ability(W(Void)),
                    Attack,
                ],
                &[
                    Ability(Q(Void)),
                    Attack,
                    Ability(W(Void)),
                    Ability(E(Void)),
                    Ability(E(Void)),
                ],
            ])?
            .end()
    }
}
