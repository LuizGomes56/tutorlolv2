use super::*;

impl Generator for Chogath {
    fn generate(&mut self) -> MayFail {
        let attacks = self.empowered_attacks(Key::E, "Active")?;

        // The damages that others take instead of the one of champions
        let monsters = self.value("Monster Damage", Key::E)?;
        let monsters_total = self.value("Total Monster Damage", Key::E)?;
        let non_champions = self.value("Non-Champion True Damage", Key::R)?;

        let feast_health = self
            .value("Bonus Health Per Stack", Key::R)?
            .default_values()
            .ok_or("[Chogath] Bonus Health Per Stack has no values")?;

        self.constant("FEAST_HEALTH_PER_STACK", feast_health)?
            .take("Magic damage", Q(Void))?
            .take("Magic damage", W(Void))?
            .take("Magic Damage", E(Min))?
            .take("Total Magic Damage", E(Max))?
            .take("Champion True Damage", R(Void))?
            .edit(E(Min), |e| monsters.clone().against(Monsters, e))
            .edit(E(Max), |e| monsters_total.clone().against(Monsters, e))
            .edit(R(Void), |r| non_champions.clone().against(NonChampions, r))
            .trigger(E(Min), Trigger::NextAttacks(attacks))
            .combos([
                &[
                    Ability(W(Void)),
                    Ability(Q(Void)),
                    Ability(E(Min)),
                    Attack,
                    Ability(R(Void)),
                ],
                &[Ability(Q(Void)), Ability(W(Void)), Ability(R(Void))],
                &[
                    Ability(Q(Void)),
                    Ability(E(Min)),
                    Attack,
                    Ability(W(Void)),
                    Attack,
                    Ability(R(Void)),
                ],
                &[
                    Ability(W(Void)),
                    Ability(Q(Void)),
                    Attack,
                    Ability(E(Min)),
                    Attack,
                    Ability(R(Void)),
                ],
                &[
                    Ability(W(Void)),
                    Attack,
                    Ability(E(Min)),
                    Ability(Q(Void)),
                    Attack,
                    Attack,
                ],
                &[
                    Ability(Q(Void)),
                    Attack,
                    Ability(E(Min)),
                    Ability(W(Void)),
                    Attack,
                    Attack,
                ],
            ])?
            .end()
    }
}
