use super::*;

impl Generator for Nocturne {
    fn generate(&mut self) -> MayFail {
        let [reduced] = self.description(Key::P, "Innate")?.capture(regex!(
            r"Against minions, [^.]*secondary targets and healing are reduced by (\d+)%"
        ))?;

        let minions = Formula::Const(1.0 - reduced / 100.0).against(Minions, Formula::Const(1.0));

        self.take_nth("Innate", 0, P(Void))?
            .damage_type(P(Void), Physical)
            .comment(P(Void), "Empowered basic attack")
            .derive(P(_1), P(Void), |p| f![p * minions])?
            .comment(P(_1), "Empowered basic attack, each secondary target")
            .take("Physical damage", Q(Void))?
            .take("Magic Damage per Tick", E(Min))?
            .take("Total Magic Damage", E(Max))?
            .take("Physical Damage", R(Void))?
            .role(P(Void), AttackRole::IsAttack)
            .combos([
                &[
                    Ability(R(Void)),
                    Ability(R(Void)),
                    Ability(Q(Void)),
                    Ability(E(Max)),
                    Ability(P(Void)),
                    Attack,
                    Attack,
                ],
                &[
                    Ability(Q(Void)),
                    Ability(E(Max)),
                    Ability(P(Void)),
                    Attack,
                    Attack,
                ],
                &[
                    Ability(Q(Void)),
                    Ability(E(Max)),
                    Ability(P(Void)),
                    Attack,
                    Attack,
                    Attack,
                    Attack,
                ],
                &[
                    Ability(R(Void)),
                    Ability(Q(Void)),
                    Ability(R(Void)),
                    Ability(E(Max)),
                    Ability(P(Void)),
                    Attack,
                    Attack,
                ],
                &[
                    Ability(Q(Void)),
                    Ability(R(Void)),
                    Ability(P(Void)),
                    Ability(R(Void)),
                    Attack,
                ],
                &[
                    Ability(Q(Void)),
                    Ability(E(Max)),
                    Ability(P(Void)),
                    Ability(R(Void)),
                    Attack,
                    Ability(R(Void)),
                    Attack,
                    Attack,
                    Attack,
                ],
                &[
                    Ability(E(Max)),
                    Ability(P(Void)),
                    Ability(Q(Void)),
                    Attack,
                    Attack,
                    Attack,
                ],
                &[
                    Ability(R(Void)),
                    Ability(R(Void)),
                    Ability(E(Max)),
                    Ability(P(Void)),
                    Attack,
                    Attack,
                    Ability(Q(Void)),
                    Attack,
                    Attack,
                    Attack,
                ],
            ])?
            .end()
    }
}
