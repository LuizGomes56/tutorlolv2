use super::*;

impl Generator for Qiyana {
    fn generate(&mut self) -> MayFail {
        let monsters = self.ratio_against(Key::Q, "monsters")?;
        let changed = |q| f![q * monsters];

        self.take_nth("Innate", 0, P(Void))?
            .take_in("Edge of Ixtal", "Physical Damage", Q(Min))?
            .take_in("Edge of Ixtal", "Reduced Damage", Q(_1))?
            .take("Increased Damage", Q(Max))?
            .take_in("Elemental Wrath", "Physical Damage", Q(_2))?
            .take("Subsequent Increased Damage", Q(_3))?
            .take("Bonus Magic Damage", W(Void))?
            .map_change(W(Void), "On-hit bonus AD ratio")?
            .map_change(W(Void), "On-hit AP ratio")?
            .take("Physical Damage", E(Void))?
            .take("Physical Damage", R(Void))?
            .damage_type(P(Void), Physical)
            .damage_type(E(Void), Physical)
            .damage_type(R(Void), Physical)
            .limit(R(Void), Limit::health(CapPart::HealthRatio))?
            .edit(Q(Min), changed)
            .edit(Q(Max), changed)
            .edit(Q(_1), changed)
            .edit(Q(_2), changed)
            .edit(Q(_3), changed)
            .combos([
                &[
                    Ability(R(Void)),
                    Ability(P(Void)),
                    Ability(Q(Min)),
                    Ability(W(Void)),
                    Ability(E(Void)),
                    Ability(P(Void)),
                    Ability(W(Void)),
                    Ability(Q(Min)),
                ],
                &[
                    Ability(E(Void)),
                    Ability(P(Void)),
                    Ability(Q(Min)),
                    Ability(W(Void)),
                    Ability(R(Void)),
                    Ability(P(Void)),
                    Ability(Q(Min)),
                ],
                &[
                    Ability(R(Void)),
                    Ability(P(Void)),
                    Ability(E(Void)),
                    Attack,
                    Ability(Q(Min)),
                    Ability(W(Void)),
                    Attack,
                    Ability(P(Void)),
                    Ability(W(Void)),
                    Ability(Q(Min)),
                ],
                &[
                    Ability(E(Void)),
                    Ability(P(Void)),
                    Ability(R(Void)),
                    Attack,
                    Ability(Q(Min)),
                    Ability(W(Void)),
                    Ability(P(Void)),
                    Ability(Q(Min)),
                ],
                &[
                    Ability(E(Void)),
                    Ability(P(Void)),
                    Ability(Q(Min)),
                    Ability(W(Void)),
                    Ability(P(Void)),
                    Ability(Q(Min)),
                ],
                &[
                    Ability(E(Void)),
                    Ability(P(Void)),
                    Ability(R(Void)),
                    Ability(Q(Min)),
                    Ability(W(Void)),
                    Ability(P(Void)),
                    Ability(Q(Min)),
                    Attack,
                ],
                &[
                    Ability(W(Void)),
                    Ability(P(Void)),
                    Ability(E(Void)),
                    Ability(W(Void)),
                    Ability(Q(Max)),
                    Attack,
                ],
                &[
                    Ability(Q(Min)),
                    Ability(P(Void)),
                    Ability(W(Void)),
                    Ability(P(Void)),
                    Ability(Q(Min)),
                ],
                &[
                    Ability(E(Void)),
                    Ability(P(Void)),
                    Ability(Q(Min)),
                    Ability(W(Void)),
                    Attack,
                    Ability(P(Void)),
                    Ability(W(Void)),
                    Ability(Q(Min)),
                ],
            ])?
            .end()
    }
}
