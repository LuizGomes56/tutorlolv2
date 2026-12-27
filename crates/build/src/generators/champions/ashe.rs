use super::*;

impl Generator for Ashe {
    fn generate(&mut self) -> MayFail {
        // Her attacks deal a share of their damage again, by critical strike chance,
        // instead of critically striking for more
        let share = self.value("Innate", Key::P)?;
        let increase = f![1 + share];
        let attack = increase.clone();
        let increased = |q| f![q * increase];

        self.basic_attack(f![AttackDamage * (attack) * PhysicalMultiplier])
            .take("Physical Damage Per Arrow", Q(Min))?
            .take("Total Damage Per Flurry", Q(Max))?
            .edit(Q(Min), increased)
            .edit(Q(Max), increased)
            // The flurry replaces the attack, and applies on-hit effects once
            .role(Q(Max), AttackRole::IsAttack)
            .take("Physical Damage", W(Void))?
            .map_change(W(Void), "Base damage")?;

        // Arena's Volley scales with total AD instead of bonus AD
        let (mode, ad) = self.map_value(Key::W, "AD ratio")?;
        let mut volley = self.damage(W(Void))?.on(mode);
        let base = volley.base_mut().cloned().ok_or("[Ashe] W has no base")?;
        let arena = f![base + ad * AttackDamage];

        self.edit(W(Void), |w| {
            w.on(MapMode::Default).with_map(mode, arena.clone())
        })
        .take("Magic Damage", R(Void))?
        .combos([
            &[
                Attack,
                Ability(Q(Max)),
                Ability(R(Void)),
                Attack,
                Ability(W(Void)),
                Attack,
            ],
            &[Ability(W(Void)), Attack],
            &[Ability(R(Void)), Attack],
            &[Attack, Attack, Attack, Attack, Ability(Q(Max))],
            &[
                Ability(R(Void)),
                Attack,
                Ability(W(Void)),
                Attack,
                Attack,
                Attack,
                Ability(Q(Max)),
                Attack,
            ],
            &[Attack, Ability(W(Void)), Attack],
        ])?
        .end()
    }
}
