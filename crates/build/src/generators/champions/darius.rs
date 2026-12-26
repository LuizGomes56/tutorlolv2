use super::*;

impl Generator for Darius {
    fn generate(&mut self) -> MayFail {
        let monsters = self.ratio_against(Key::P, "monsters")?;

        let apprehend_armor_penetration = self
            .value("Armor Penetration", Key::E)?
            .default_values()
            .ok_or("[Darius] Armor Penetration has no values")?;

        self.constant("APPREHEND_ARMOR_PENETRATION", apprehend_armor_penetration)?;

        // Total per stack, then per tick, the total at 5 stacks and its tick
        self.take_nth("Hemorrhage", 0, P(Min))?
            .comment(P(Min), "Hemorrhage total damage per stack")
            .take_nth("Hemorrhage", 2, P(Max))?
            .comment(P(Max), "Hemorrhage total damage at 5 stacks")
            .take("Physical Damage (Blade)", Q(Max))?
            .take("Reduced Damage (Handle)", Q(Min))?
            .take("Bonus Physical Damage", W(Void))?
            .role(W(Void), AttackRole::EmpowersAttack)
            .take("True Damage", R(Min))?
            .take("Maximum True Damage", R(Max))?
            .edit(P(Min), |p| f![p * monsters])
            .edit(P(Max), |p| f![p * monsters])
            .combos([
                &[
                    Attack,
                    Ability(W(Void)),
                    Ability(Q(Max)),
                    Attack,
                    Attack,
                    Ability(R(Min)),
                    Attack,
                    Ability(R(Min)),
                ],
                &[Ability(Q(Max)), Attack, Ability(W(Void)), Ability(R(Max))],
                &[Attack, Ability(W(Void)), Ability(Q(Max))],
                &[
                    Attack,
                    Ability(W(Void)),
                    Ability(Q(Max)),
                    Attack,
                    Attack,
                    Ability(R(Max)),
                ],
                &[Ability(W(Void)), Attack, Ability(Q(Max))],
                &[Ability(Q(Max)), Attack, Ability(W(Void))],
            ])?
            .end()
    }
}
