use super::*;

impl Generator for Samira {
    fn generate(&mut self) -> MayFail {
        let minions = self.ratio_against(Key::R, "minions")?;

        let [bolts] = self
            .description(Key::P, "Innate")?
            .capture(regex!(r"fire (\w+) bolts"))?;

        let [shots] = self
            .description(Key::R, "Active")?
            .capture(regex!(r"up to (\d+) times per enemy"))?;

        self.take_nth("Innate", 0, P(Min))?
            // Increased by the target's missing health, up to twice the damage
            .take_nth("Innate", 2, P(Max))?
            .damage_type(P(Min), Magic)
            .damage_type(P(Max), Magic)
            // Each of the bolts against an immobilized target
            .take_nth("Innate", 3, P(_1Min))?
            .derive(P(_1Max), P(_1Min), |bolt| f![bolts * bolt])?
            .damage_type(P(_1Min), Physical)
            .damage_type(P(_1Max), Physical)
            .take("Physical Damage", Q(Void))?
            .take("Physical Damage per Hit", W(Min))?
            .take("Total Physical Damage", W(Max))?
            .take("Magic Damage", E(Void))?
            .take("Physical Damage Per Shot", R(Min))?
            .map_change(R(Min), "Base damage per tick")?
            .take("Total Physical Damage", R(Max))?
            .comment(P(_1Min), "Passive against immobilized targets");

        let shot = self.damage(R(Min))?;

        // Up to a number of shots per enemy
        self.set(R(Max), f![shots * shot])
            .edit(R(Min), |r| f![r * minions])
            .edit(R(Max), |r| f![r * minions])
            // While she is close enough to use her blade
            .trigger(P(Min), Trigger::WhileActive)
            .combos([
                &[
                    Attack,
                    Ability(W(Max)),
                    Ability(E(Void)),
                    Ability(P(Min)),
                    Ability(Q(Void)),
                    Attack,
                    Ability(R(Max)),
                ],
                &[
                    Attack,
                    Ability(Q(Void)),
                    Ability(E(Void)),
                    Ability(P(Min)),
                    Attack,
                    Ability(W(Max)),
                    Attack,
                    Ability(R(Max)),
                    Attack,
                    Ability(Q(Void)),
                    Attack,
                ],
                &[
                    Attack,
                    Ability(W(Max)),
                    Ability(E(Void)),
                    Ability(P(Min)),
                    Attack,
                    Ability(Q(Void)),
                    Attack,
                    Ability(R(Max)),
                ],
                &[
                    Attack,
                    Ability(Q(Void)),
                    Attack,
                    Ability(E(Void)),
                    Ability(P(Min)),
                    Ability(W(Max)),
                    Attack,
                    Attack,
                    Ability(Q(Void)),
                    Attack,
                ],
                &[
                    Ability(E(Void)),
                    Ability(P(Min)),
                    Ability(Q(Void)),
                    Ability(W(Max)),
                    Attack,
                ],
            ])?
            .end()
    }
}
