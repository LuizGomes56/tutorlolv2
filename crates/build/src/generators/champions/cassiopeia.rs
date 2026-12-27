use super::*;

impl Generator for Cassiopeia {
    fn generate(&mut self) -> MayFail {
        self.take("Magic Damage Per Tick", Q(Min))?
            // Its base damage, which the labels only give added to the poisoned bonus
            .take("Active", E(Void))?
            .comment(E(Void), "Magic Damage, target not poisoned")
            .take("Total Magic Damage", Q(Max))?
            .take("Magic Damage Per Second", W(Min))?
            .take("Total Magic Damage", W(Max))?
            .take("Bonus Magic Damage", E(Min))?
            .map_change(E(Min), "Poisoned damage AP ratio")?
            .take("Total Enhanced Damage", E(Max))?;

        // Twin Fang's own AP ratio, and its poisoned bonus
        let [own] = self
            .description(Key::E, "Active")?
            .capture(regex!(r"deal [^(]*\(\+ ([\d.]+)% AP\) magic damage"))?;

        let (mode, poisoned) = self.map_value(Key::E, "Poisoned damage AP ratio")?;
        let Formula::Const(poisoned) = poisoned else {
            return Err("[Cassiopeia] E: poisoned AP ratio by rank".into());
        };

        self.map_ratio(E(Max), mode, &[AbilityPower], own / 100.0 + poisoned)?
            .take("Magic Damage", R(Void))?
            .combos([
                &[
                    Ability(R(Void)),
                    Ability(W(Max)),
                    Ability(E(Max)),
                    Ability(E(Max)),
                    Ability(Q(Max)),
                    Ability(E(Max)),
                    Ability(E(Max)),
                ],
                &[
                    Ability(Q(Max)),
                    Ability(E(Max)),
                    Ability(E(Max)),
                    Ability(W(Max)),
                    Ability(E(Max)),
                    Ability(R(Void)),
                    Ability(E(Max)),
                    Ability(Q(Max)),
                    Ability(E(Max)),
                ],
                &[
                    Ability(R(Void)),
                    Ability(W(Max)),
                    Ability(E(Max)),
                    Ability(E(Max)),
                    Ability(Q(Max)),
                    Ability(E(Max)),
                    Ability(E(Max)),
                    Ability(E(Max)),
                ],
                &[
                    Ability(Q(Max)),
                    Ability(E(Max)),
                    Ability(E(Max)),
                    Ability(W(Max)),
                    Ability(E(Max)),
                    Ability(E(Max)),
                    Ability(Q(Max)),
                    Ability(E(Max)),
                ],
                &[
                    Ability(Q(Max)),
                    Ability(E(Max)),
                    Ability(E(Max)),
                    Ability(E(Max)),
                    Ability(E(Max)),
                    Ability(Q(Max)),
                ],
            ])?
            .end()
    }
}
