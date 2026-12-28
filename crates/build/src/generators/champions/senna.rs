use super::*;

impl Generator for Senna {
    fn generate(&mut self) -> MayFail {
        // Attack damage for each stack, and critical strike chance for every few
        let [attack_damage, crit_stacks, crit_chance] =
            self.description(Key::P, "Mist")?.capture(regex!(
                r"gains ([\d.]+) bonus attack damage\. For every (\d+) stacks, .*? and ([\d.]+)% critical strike chance"
            ))?;

        self.constant("MIST_ATTACK_DAMAGE", attack_damage)?
            .constant("MIST_CRIT_STACKS", crit_stacks)?
            .constant("MIST_CRIT_CHANCE", crit_chance)?
            .take_nth("Innate - Relic Cannon", 0, P(_1))?
            .take("Innate - Weakened Soul", P(Void))?
            .edit(P(Void), Formula::stop_at_last_level)
            .take("Physical Damage", Q(Void))?
            .take("Physical Damage", W(Void))?
            .take("Physical Damage", R(Void))?
            .damage_type(P(Void), Physical)
            .damage_type(P(_1), Physical)
            .trigger(P(_1), Trigger::EveryHit)
            .damage_type(R(Void), Physical)
            .combos([
                &[
                    Ability(W(Void)),
                    Attack,
                    Ability(Q(Void)),
                    Ability(R(Void)),
                    Attack,
                ],
                &[Ability(R(Void)), Ability(Q(Void))],
                &[Ability(W(Void)), Ability(Q(Void)), Ability(R(Void))],
                &[Ability(Q(Void)), Attack],
                &[
                    Ability(Q(Void)),
                    Attack,
                    Ability(W(Void)),
                    Attack,
                    Ability(R(Void)),
                    Attack,
                ],
                &[Ability(W(Void)), Attack, Ability(Q(Void)), Attack],
            ])?
            .end()
    }
}
