use super::*;

impl Generator for Bard {
    fn generate(&mut self) -> MayFail {
        self.take_nth("Innate - Meeps", 0, P(Void))?
            .comment(
                P(Void),
                "Meeps bonus magic damage, Stacks = Chimes collected",
            )
            .take("Magic Damage", Q(Void))?
            .role(P(Void), AttackRole::EmpowersAttack)
            .combos([
                &[Ability(Q(Void)), Ability(P(Void)), Attack],
                &[Ability(P(Void)), Attack, Ability(Q(Void)), Attack],
            ])?
            .end()
    }
}
