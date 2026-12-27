use super::*;

impl Generator for Nautilus {
    fn generate(&mut self) -> MayFail {
        // "Monster Bonus Damage" is the whole damage of the first hit, whose AP ratio it
        // repeats, so the bonus is the difference of their base damage
        let base = |label| -> MayFail<Formula> {
            self.value(label, Key::E)?
                .base_mut()
                .cloned()
                .ok_or_else(|| format!("[Nautilus] {label:?} has no base").into())
        };

        let first = base("Monster Bonus Damage")?;
        let regular = base("Magic Damage")?;
        let monsters = f![first - regular].against(Monsters, Formula::Const(0.0));

        self.take_nth("Innate", 0, P(Void))?
            .take("Magic Damage", Q(Void))?
            .take("Magic Damage per Instance", W(Min))?
            .take("Total Magic Damage", W(Max))?
            .take("Magic Damage", E(Min))?
            .take("Maximum Total Damage", E(Max))?
            .take("Magic Damage", R(Min))?
            .take("Increased Damage", R(Max))?
            .edit(E(Min), |e| f![e + monsters])
            .edit(E(Max), |e| f![e + monsters])
            // Once every few seconds against the same target
            .trigger(P(Void), Trigger::FirstHit)
            // While his shield holds
            .trigger(W(Max), Trigger::WhileActive)
            .combos([
                &[
                    Ability(Q(Void)),
                    Attack,
                    Ability(R(Max)),
                    Attack,
                    Ability(W(Max)),
                    Ability(E(Max)),
                    Attack,
                ],
                &[
                    Ability(R(Max)),
                    Ability(Q(Void)),
                    Attack,
                    Ability(E(Max)),
                    Ability(W(Max)),
                    Attack,
                ],
                &[
                    Ability(E(Max)),
                    Attack,
                    Ability(W(Max)),
                    Ability(R(Max)),
                    Attack,
                    Ability(Q(Void)),
                    Attack,
                ],
                &[
                    Ability(Q(Void)),
                    Ability(E(Max)),
                    Attack,
                    Ability(R(Max)),
                    Attack,
                    Ability(W(Max)),
                ],
                &[Attack, Ability(Q(Void)), Ability(E(Max))],
                &[
                    Ability(Q(Void)),
                    Attack,
                    Ability(W(Max)),
                    Ability(E(Max)),
                    Attack,
                ],
                &[
                    Attack,
                    Ability(E(Max)),
                    Ability(Q(Void)),
                    Attack,
                    Ability(W(Max)),
                ],
                &[
                    Ability(R(Max)),
                    Ability(Q(Void)),
                    Attack,
                    Ability(W(Max)),
                    Ability(E(Max)),
                    Attack,
                ],
            ])?
            .end()
    }
}
