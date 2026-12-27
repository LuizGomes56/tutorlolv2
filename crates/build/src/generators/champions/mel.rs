use super::*;

impl Generator for Mel {
    fn generate(&mut self) -> MayFail {
        let minions = self.ratio_against(Key::E, "minions")?;

        let [projectiles] = self
            .description(Key::P, "Innate - Searing Brilliance")?
            .capture(regex!(r"each generate (\d+) stacks"))?;

        // "{{pp|type=… 20px …|4;5;6;7|0 to 3}}" by Golden Eclipse's rank 0 to 3, by the
        // position of its numbers: the values of ranks 1 to 3 follow the icon's size and
        // rank 0's
        let (mode, numbers) = self.map_numbers(Key::P, "Overwhelm additional stack base damage")?;
        let [_, _, ref ranks @ .., _, _] = numbers[..] else {
            return Err("[Mel] P: no values by rank in its Overwhelm change".into());
        };

        let per_stack = Formula::ByRank {
            rank: RLevel,
            values: ranks.to_vec(),
        };

        self.take_nth("Innate - Searing Brilliance", 0, P(Min))?
            .take_nth("Innate - Searing Brilliance", 1, P(Max))?
            .derive(P(_1), P(Min), |p| p.times(projectiles))?
            // Her next attack fires them all
            .role(P(Min), AttackRole::EmpowersAttack)
            .role(P(_1), AttackRole::EmpowersAttack)
            .role(P(Max), AttackRole::EmpowersAttack)
            .comment(P(Min), "Searing Brilliance: each projectile")
            .comment(P(_1), "Searing Brilliance: projectiles of one ability cast")
            .comment(P(Max), "Searing Brilliance: the most projectiles")
            .take("Magic Damage per Subsequent Explosion", Q(_1))?
            .take("Maximum Magic Damage", Q(Max))?
            // The first explosion, written in the description
            .take_nth("Active", 0, Q(Min))?
            .comment(Q(Min), "Initial Explosion Magic Damage")
            // Rebuttal's reflected bolts: the first, and all of them
            .take("Initial Bolt Magic Damage", W(Min))?
            .take("Maximum Total Magic Damage", W(Max))?
            .take("Orb Magic Damage", E(Void))?
            .take_nth("Field Magic Damage per Second", 1, E(_1))?
            .take("Magic Damage", R(Void))?
            .map_ratio(R(Void), mode, &[Stacks], per_stack)?
            .comment(
                R(Void),
                "Magic damage, Stacks = Overwhelm stacks on the target",
            )
            .edit(E(Void), |e| f![e * minions])
            .edit(E(_1), |e| f![e * minions])
            .combos([
                &[
                    Ability(E(Void)),
                    Ability(P(_1)),
                    Attack,
                    Ability(Q(Min)),
                    Ability(P(_1)),
                    Attack,
                    Attack,
                    Attack,
                    Attack,
                    Ability(Q(Min)),
                    Ability(R(Void)),
                ],
                &[Ability(E(Void)), Ability(Q(Max)), Ability(R(Void))],
                &[
                    Ability(E(Void)),
                    Ability(P(_1)),
                    Attack,
                    Ability(Q(Min)),
                    Ability(P(_1)),
                    Attack,
                    Attack,
                    Attack,
                    Ability(Q(Min)),
                    Ability(R(Void)),
                ],
                &[
                    Ability(Q(Min)),
                    Ability(P(_1)),
                    Attack,
                    Attack,
                    Ability(E(Void)),
                    Ability(P(_1)),
                    Attack,
                    Attack,
                    Attack,
                    Ability(Q(Min)),
                    Ability(R(Void)),
                ],
            ])?
            .end()
    }
}
