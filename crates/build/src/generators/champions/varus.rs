use super::*;

impl Generator for Varus {
    fn generate(&mut self) -> MayFail {
        // The most Blight stacks a target holds, which his abilities detonate
        let [blight_stacks] = self
            .description(Key::W, "Passive")?
            .capture(regex!(r"stacking up to (\d+) times"))?;

        self.constant("BLIGHT_MAX_STACKS", blight_stacks)?
            .take("Minimum Physical Damage", Q(Min))?
            .take("Minimum Reduced Damage", Q(_1Min))?
            .take("Maximum Physical Damage", Q(Max))?
            .take("Maximum Reduced Damage", Q(_1Max))?
            .take("Active Minimum Magic Damage", W(Min))?
            .take("Active Maximum Magic Damage", W(Max))?
            // Blighted Quiver's on-hit damage
            .take("Bonus Magic Damage", W(Void))?
            .trigger(W(Void), Trigger::EveryHit)
            // Blight's detonation, by one stack and by every stack, and by every
            // stack with a fully charged Piercing Arrow
            .take("Bonus Magic Damage per Stack", W(_1Min))?
            .take("Bonus Magic Damage at Max Stacks", W(_1Max))?
            .take("[[File:Varus Piercing Arrow.png|20px|border|link=]] Maximum Bonus Magic Damage at Max Stacks", W(_2))?
            .comment(W(_2), "Maximum Bonus Magic Damage at Max Stacks with Piercing Arrow")
            .take("Physical Damage", E(Void))?
            .take("Magic Damage", R(Void))?
            // Blighted Quiver's active, and Blight's detonation by stack
            .limit(W(Min), Limit::damage(CapPart::Damage))?
            .limit(W(Max), Limit::damage(CapPart::Damage))?
            .limit(W(_1Min), Limit::damage(CapPart::PerStack))?
            .limit(W(_1Max), Limit::damage(CapPart::PerStack).times(blight_stacks))?
            .limit(W(_2), Limit::damage(CapPart::PerStack).times(blight_stacks))?
            .combos([
            &[
                Ability(R(Void)),
                Attack,
                Ability(E(Void)),
                Attack,
                Attack,
                Attack,
                Attack,
                Ability(W(Max)),
                Ability(Q(Max)),
            ],
            &[
                Ability(R(Void)),
                Ability(Q(Max)),
                Attack,
                Ability(E(Void)),
                Attack,
            ],
            &[Ability(E(Void)), Ability(R(Void)), Ability(Q(Max))],
            &[Attack, Attack, Attack, Ability(E(Void)), Attack],
            &[Attack, Ability(E(Void)), Attack, Attack, Ability(Q(Max))],
        ])?
            .end()
    }
}
