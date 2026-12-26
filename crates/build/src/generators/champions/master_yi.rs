use super::*;

impl Generator for MasterYi {
    fn generate(&mut self) -> MayFail {
        // Of the first hit, and the next ones deal a share of it, as of its damage
        let monsters = self
            .value("Primary Bonus Monster Damage", Key::Q)?
            .against(Monsters, Formula::Const(0.0));

        // Alpha Strike's primary detonation applies on-hit effects at a reduced
        // effectiveness, and each lesser mark on the same target at a share of it,
        // see `ChampionId::onhits`
        let [marks, onhit, lesser] = self.description(Key::Q, "Active")?.capture(regex!(
            r"(?s)up to (\d+) times.*reduced to (\d+)% effectiveness.*?deal (\d+)% damage"
        ))?;

        self.constant("Q_ONHIT_EFFECTIVENESS", onhit / 100.0)?
            .constant("Q_LESSER_DAMAGE", lesser / 100.0)?
            .constant("Q_LESSER_MARKS", marks)?
            .take("Innate", P(Void))?
            .damage_type(P(Void), Physical)
            .comment(P(Void), "Second strike")
            .trigger(P(Void), Trigger::NthOnhit(4))
            .take("Primary Physical Damage", Q(Min))?
            .take("Maximum Single-Target Damage", Q(Max))?
            .take("Reduced Damage per hit", Q(_1))?
            .role(Q(Min), AttackRole::AppliesOnhit)
            .role(Q(Max), AttackRole::AppliesOnhit)
            .role(Q(_1), AttackRole::AppliesOnhit)
            .take("Bonus True Damage", E(Void))?
            .trigger(E(Void), Trigger::WhileActive)
            .edit(Q(Min), |q| f![q + monsters])
            .edit(Q(_1), |q| f![q + lesser / 100 * monsters])
            .edit(Q(Max), |q| f![q + (1 + marks * lesser / 100) * monsters])
            .combos([
                &[
                    Ability(E(Void)),
                    Ability(Q(Max)),
                    Attack,
                    Attack,
                    Attack,
                    Ability(E(Void)),
                    Attack,
                    Attack,
                ],
                &[
                    Attack,
                    Ability(E(Void)),
                    Attack,
                    Attack,
                    Ability(Q(Max)),
                    Ability(E(Void)),
                    Attack,
                    Attack,
                ],
                &[
                    Ability(E(Void)),
                    Attack,
                    Attack,
                    Attack,
                    Ability(E(Void)),
                    Attack,
                    Ability(Q(Max)),
                    Attack,
                ],
                &[
                    Ability(E(Void)),
                    Attack,
                    Attack,
                    Attack,
                    Ability(Q(Max)),
                    Ability(E(Void)),
                    Attack,
                ],
            ])?
            .end()
    }
}
