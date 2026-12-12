use super::*;

impl Generator for Renekton {
    fn generate(&mut self) -> MayFail {
        // Each strike applies on-hit effects, see `ChampionId::onhits`
        let [strikes] = self
            .description(Key::W, "Active")?
            .capture(regex!(r"strike the target (\w+),"))?;

        let [empowered_strikes] = self
            .description(Key::W, "Reign of Anger Bonus")?
            .capture(regex!(r"instead strikes (\d+) times"))?;

        self.constant("W_STRIKES", strikes)?
            .constant("W_EMPOWERED_STRIKES", empowered_strikes)?
            .take("Physical Damage", Q(Min))?
            .take("Enhanced Damage", Q(Max))?
            .take("Physical Damage Per Hit", W(Min))?
            .take_nth("Total Physical Damage", 0, W(Void))?
            .take_nth("Total Physical Damage", 1, W(Max))?
            .comment(W(Max), "Total Physical Damage with Reign of Anger")
            // The strikes replace the empowered attack
            .role(W(Void), AttackRole::IsAttack)
            .role(W(Min), AttackRole::IsAttack)
            .role(W(Max), AttackRole::IsAttack)
            .take("Physical Damage", E(Min))?
            .take("Enhanced Physical Damage", E(_1Min))?
            .take("Total Physical Damage", E(Max))?
            .take("Total Enhanced Damage", E(_1Max))?
            .take("Magic Damage Per Tick", R(Min))?
            .take("Total Magic Damage", R(Max))?
            .combos([
                &[
                    Ability(W(Max)),
                    Ability(E(Min)),
                    Attack,
                    Ability(R(Max)),
                    Ability(E(Min)),
                    Attack,
                    Ability(Q(Max)),
                    Attack,
                    Ability(E(Min)),
                ],
                &[
                    Ability(W(Max)),
                    Ability(E(Min)),
                    Attack,
                    Ability(R(Max)),
                    Ability(E(Min)),
                    Ability(Q(Max)),
                    Attack,
                    Attack,
                    Ability(E(Min)),
                ],
                &[
                    Ability(E(Min)),
                    Ability(E(Min)),
                    Ability(Q(Max)),
                    Ability(W(Max)),
                    Ability(E(Min)),
                    Attack,
                    Attack,
                ],
                &[
                    Ability(E(Min)),
                    Attack,
                    Ability(W(Max)),
                    Ability(Q(Max)),
                    Attack,
                    Ability(E(Min)),
                ],
                &[
                    Ability(E(Min)),
                    Attack,
                    Ability(W(Max)),
                    Attack,
                    Ability(Q(Max)),
                    Attack,
                    Ability(E(Min)),
                ],
                &[
                    Ability(E(Min)),
                    Ability(W(Max)),
                    Ability(E(Min)),
                    Attack,
                    Attack,
                    Ability(Q(Max)),
                    Attack,
                    Ability(E(Min)),
                    Attack,
                ],
                &[Attack, Ability(W(Max)), Attack],
                &[Ability(E(Min)), Attack, Ability(Q(Max)), Ability(E(Min))],
            ])?
            .end()
    }
}
