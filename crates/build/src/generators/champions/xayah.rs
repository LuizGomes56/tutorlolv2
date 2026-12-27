use super::*;

impl Generator for Xayah {
    fn generate(&mut self) -> MayFail {
        let minions = self.ratio_against(Key::E, "minions")?;
        let [feather] = self.description(Key::W, "Active")?.capture(regex!(
            r"deals (\d+)% damage of the triggering attack's damage"
        ))?;

        self.take_nth("Innate", 0, P(Void))?
            .insert(
                W(Void),
                Damage {
                    name: "Deadly Plumage".into(),
                    damage_type: Physical,
                    attributes: Attrs::NONE,
                    comment: "Additional feather of each basic attack".into(),
                    formula: f![feather / 100 * AttackDamage],
                },
            )?
            .trigger(W(Void), Trigger::WhileActive)
            .damage_type(P(Void), Physical)
            .comment(P(Void), "Feather to each secondary target")
            .take("Physical Damage Per Hit", Q(Min))?
            .take("Reduced Damage per Hit", Q(_1Min))?
            .take("Total Physical Damage", Q(Max))?
            .take("Total Reduced Damage", Q(_1Max))?
            .take("Physical Damage Per Feather", E(Void))?
            .take("Physical Damage", R(Void))?
            .edit(E(Void), |e| f![e * minions])
            .combos([
                &[
                    Ability(R(Void)),
                    Ability(E(Void)),
                    Ability(W(Void)),
                    Attack,
                    Attack,
                ],
                &[Ability(Q(Max)), Attack, Ability(E(Void))],
                &[
                    Ability(R(Void)),
                    Ability(E(Void)),
                    Ability(W(Void)),
                    Attack,
                    Attack,
                    Attack,
                    Ability(Q(Max)),
                    Attack,
                ],
                &[
                    Ability(W(Void)),
                    Ability(Q(Max)),
                    Attack,
                    Ability(R(Void)),
                    Attack,
                    Ability(E(Void)),
                    Attack,
                ],
                &[
                    Ability(W(Void)),
                    Attack,
                    Ability(Q(Max)),
                    Attack,
                    Ability(E(Void)),
                ],
                &[Ability(R(Void)), Ability(E(Void))],
            ])?
            .end()
    }
}
