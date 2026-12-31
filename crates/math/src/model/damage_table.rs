//! Borrowed damage storage and the owned table's accessors.
use super::*;

/// Mutable view over caller-owned damage and context buffers.
///
/// Arrays can back this view during constant evaluation; at runtime the same
/// operations work on the slices owned by [`DamageTable`]. Contexts are shared
/// across rows: attacker `r % attackers.len()` and target `r / attackers.len()`.
#[doc(hidden)]
#[derive(Debug)]
pub struct DamageTableMut<'a> {
    layout: DamageLayout,
    values: &'a mut [i32],
    attackers: &'a mut [CtxAttacker],
    targets: &'a mut [CtxTarget],
    attacker_modifiers: &'a mut [AttackerModifiers],
    row_modifiers: &'a mut [RowModifiers],
}

impl<'a> DamageTableMut<'a> {
    /// Borrows initialized buffers with exactly one complete row per
    /// attacker/target pair. At least one attacker must be provided.
    ///
    /// # Panics
    /// Panics if there are no attackers, the dimensions overflow, or the values
    /// buffer does not match the layout and context buffers.
    pub const fn new(
        layout: DamageLayout,
        values: &'a mut [i32],
        attackers: &'a mut [CtxAttacker],
        targets: &'a mut [CtxTarget],
        attacker_modifiers: &'a mut [AttackerModifiers],
        row_modifiers: &'a mut [RowModifiers],
    ) -> Self {
        assert!(!attackers.is_empty(), "at least one attacker is required");

        let rows = targets
            .len()
            .checked_mul(attackers.len())
            .expect("damage row count overflow");

        let len = rows
            .checked_mul(layout.stride())
            .expect("damage values length overflow");

        assert!(values.len() == len, "damage values do not match the layout");
        assert!(
            attacker_modifiers.len() == attackers.len(),
            "one set of modifiers per attacker"
        );
        assert!(row_modifiers.len() == rows, "one set of modifiers per row");

        Self {
            layout,
            values,
            attackers,
            targets,
            attacker_modifiers,
            row_modifiers,
        }
    }

    pub const fn rows(&self) -> usize {
        self.targets.len() * self.attackers.len()
    }

    /// Indexes of the attacker state and the target of a row
    #[cfg(feature = "engine")]
    const fn parts(&self, r: usize) -> (usize, usize) {
        let attackers = self.attackers.len();
        (r % attackers, r / attackers)
    }

    /// Context the row was evaluated with
    pub const fn ctx(&self, r: usize) -> Ctx {
        Self::read_ctx(self.attackers, self.targets, self.row_modifiers, r)
    }

    const fn read_ctx(
        attackers: &[CtxAttacker],
        targets: &[CtxTarget],
        modifiers: &[RowModifiers],
        r: usize,
    ) -> Ctx {
        Ctx::new(
            &attackers[r % attackers.len()],
            &targets[r / attackers.len()],
        )
        .with_multipliers(modifiers[r].multipliers)
    }

    /// Modifiers the damages of a row were multiplied by, see [`DamageTable::modifiers`]
    pub const fn modifiers(&self, r: usize) -> Modifiers {
        Self::read_modifiers(self.attacker_modifiers, self.row_modifiers, r)
    }

    const fn read_modifiers(
        attackers: &[AttackerModifiers],
        rows: &[RowModifiers],
        r: usize,
    ) -> Modifiers {
        Modifiers::join(attackers[r % attackers.len()], rows[r])
    }

    /// Stores the parts of the context of a row and of its modifiers, whose
    /// multipliers the context must carry. Rows must be filled with the first
    /// target first, and each target with its first attacker state first: each
    /// part is written at its first row only
    #[cfg(feature = "engine")]
    pub(crate) const fn set_ctx(&mut self, r: usize, ctx: &Ctx, modifiers: Modifiers) {
        let (attacker, target) = self.parts(r);

        if target == 0 {
            self.attackers[attacker] = ctx.attacker();
            self.attacker_modifiers[attacker] = modifiers.attacker();
        }

        if attacker == 0 {
            self.targets[target] = ctx.target();
        }

        // They depend on both the attacker and the target, so each row has its own
        self.row_modifiers[r] = modifiers.row();
    }

    pub const fn layout(&self) -> DamageLayout {
        self.layout
    }

    pub const fn row(&self, r: usize) -> Damages<'_> {
        Self::read_row(self.layout, self.values, r, self.ctx(r))
    }

    const fn read_row(layout: DamageLayout, values: &[i32], r: usize, ctx: Ctx) -> Damages<'_> {
        let s = layout.stride();
        let (_, rest) = values.split_at(r * s);
        let (row, _) = rest.split_at(s);
        let (attacks, rest) = row.split_at(DamageLayout::ATTACKS);
        let (abilities, rest) = rest.split_at(layout.abilities as usize);
        let (items, rest) = rest.split_at(layout.items as usize);
        let (runes, rest) = rest.split_at(layout.runes as usize);
        let (buffs, _) = rest.split_at(layout.buffs as usize);

        Damages {
            attacks: Attacks {
                basic_attack: attacks[0],
                critical_strike: attacks[1],
                onhit_damage: RangeDamage {
                    minimum_damage: attacks[2],
                    maximum_damage: attacks[3],
                },
            },
            abilities,
            items,
            runes,
            buffs,
            ctx,
        }
    }

    #[doc(hidden)]
    pub const fn row_mut(&mut self, r: usize) -> DamagesMut<'_> {
        DamageTableMut {
            layout: self.layout,
            values: self.values,
            attackers: self.attackers,
            targets: self.targets,
            attacker_modifiers: self.attacker_modifiers,
            row_modifiers: self.row_modifiers,
        }
        .into_row_mut(r)
    }

    const fn into_row_mut(self, r: usize) -> DamagesMut<'a> {
        assert!(r < self.rows(), "damage row out of bounds");

        let s = self.layout.stride();
        let (_, rest) = self.values.split_at_mut(r * s);
        let (row, _) = rest.split_at_mut(s);
        let (attacks, rest) = row.split_at_mut(DamageLayout::ATTACKS);
        let (abilities, rest) = rest.split_at_mut(self.layout.abilities as usize);
        let (items, rest) = rest.split_at_mut(self.layout.items as usize);
        let (runes, rest) = rest.split_at_mut(self.layout.runes as usize);
        let (buffs, combo) = rest.split_at_mut(self.layout.buffs as usize);

        DamagesMut {
            // We're sure that the length is always 4 in this case
            attacks: attacks.first_chunk_mut::<4>().unwrap(),
            abilities,
            items,
            runes,
            buffs,
            combo,
        }
    }
}

impl DamageTable {
    /// Combo columns of row `r`, or `None` if the table has no combo
    pub fn combo(&self, r: usize) -> Option<ComboRow<'_>> {
        let columns = self.layout.combo_columns();
        let row = self.values(r);

        ComboRow::new(&row[row.len() - columns..])
    }

    /// Table with `rows_per_target` rows for each target, one per attacker state.
    /// `rows_per_target` must not be zero
    pub fn zeroed(layout: DamageLayout, targets: usize, rows_per_target: usize) -> Self {
        let rows = targets * rows_per_target;

        Self {
            layout,
            values: unsafe { Box::new_zeroed_slice(rows * layout.stride()).assume_init() },
            attackers: unsafe { Box::new_zeroed_slice(rows_per_target).assume_init() },
            targets: unsafe { Box::new_zeroed_slice(targets).assume_init() },
            attacker_modifiers:
                alloc::vec![const { Modifiers::default().attacker() }; rows_per_target]
                    .into_boxed_slice(),
            row_modifiers: alloc::vec![const { Modifiers::default().row() }; rows]
                .into_boxed_slice(),
        }
    }

    /// Borrows this table's buffers without allocating or copying them.
    pub const fn as_mut(&mut self) -> DamageTableMut<'_> {
        DamageTableMut {
            layout: self.layout,
            values: &mut self.values,
            attackers: &mut self.attackers,
            targets: &mut self.targets,
            attacker_modifiers: &mut self.attacker_modifiers,
            row_modifiers: &mut self.row_modifiers,
        }
    }

    pub const fn rows(&self) -> usize {
        self.targets.len() * self.attackers.len()
    }

    pub const fn layout(&self) -> DamageLayout {
        self.layout
    }

    /// Context the row was evaluated with.
    pub const fn ctx(&self, r: usize) -> Ctx {
        DamageTableMut::read_ctx(&self.attackers, &self.targets, &self.row_modifiers, r)
    }

    /// Modifiers the damages of row `r` were multiplied by. An ability deals
    /// `round(modifiers.damages.modifier(damage_type) * modifiers.abilities.modifier(ability) * formula)`
    /// and an item or rune `round(modifiers.damages.modifier(damage_type) * formula)`,
    /// each formula at [`DamageTable::ctx`]. `damages` holds the resists and
    /// every bonus of the attacker and the target, as Shadowflame's, and
    /// `abilities` those to one key, as Axiom Arcanist's to `R`
    pub const fn modifiers(&self, r: usize) -> Modifiers {
        DamageTableMut::read_modifiers(&self.attacker_modifiers, &self.row_modifiers, r)
    }

    /// Stores the parts shared by a row, checking that previously stored parts
    /// agree with the supplied context and modifiers in debug builds.
    #[cfg(feature = "engine")]
    pub(crate) fn set_ctx(&mut self, r: usize, ctx: &Ctx, modifiers: Modifiers) {
        self.as_mut().set_ctx(r, ctx, modifiers);

        debug_assert!(self.ctx(r) == *ctx, "row {r} would not keep its context");
        debug_assert!(
            self.modifiers(r) == modifiers,
            "row {r} would not keep its modifiers"
        );
    }

    pub const fn row(&self, r: usize) -> Damages<'_> {
        DamageTableMut::read_row(self.layout, &self.values, r, self.ctx(r))
    }

    #[doc(hidden)]
    pub const fn row_mut(&mut self, r: usize) -> DamagesMut<'_> {
        self.as_mut().into_row_mut(r)
    }

    /// Damage values of row `r`, without its context
    fn values(&self, r: usize) -> &[i32] {
        let stride = self.layout.stride();
        &self.values[r * stride..(r + 1) * stride]
    }

    /// The monster rows, those from `first_row` on, with the monsters whose damages
    /// are the same in every column merged into one group, in the order their first
    /// monster appears. In an [`OutputGame`] they come after its enemies, see
    /// [`OutputGame::monster_groups`]
    pub fn monster_groups(&self, first_row: usize) -> alloc::vec::Vec<MonsterGroup> {
        let mut groups = alloc::vec::Vec::<MonsterGroup>::new();

        for (r, &monster) in
            (first_row..self.rows()).zip(<crate::Monster as strum::VariantArray>::VARIANTS)
        {
            match groups
                .iter_mut()
                .find(|group| self.values(group.row) == self.values(r))
            {
                Some(group) => group.monsters.push(monster),
                None => groups.push(MonsterGroup {
                    row: r,
                    monsters: alloc::vec![monster],
                }),
            }
        }

        groups
    }
}

/// Monsters that take the same damage in every column, shown as one row
#[derive(Clone, Debug, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize))]
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
pub struct MonsterGroup {
    /// Row of the table holding the damages, the one of the first monster
    pub row: usize,
    pub monsters: alloc::vec::Vec<crate::Monster>,
}

#[cfg(all(test, feature = "engine"))]
mod tests {
    use super::*;

    // These assertions are evaluated by rustc, including set_ctx's writes.
    const _: () = {
        let layout = DamageLayout {
            abilities: 0,
            items: 0,
            runes: 0,
            buffs: 0,
            combo: 0,
        };
        let mut values = [0; 16];
        // All fields in the context parts are numeric and accept zero.
        let mut attackers: [CtxAttacker; 2] = unsafe { core::mem::zeroed() };
        let mut targets: [CtxTarget; 2] = unsafe { core::mem::zeroed() };
        let mut attacker_modifiers = [const { Modifiers::default().attacker() }; 2];
        let mut row_modifiers = [const { Modifiers::default().row() }; 4];
        let mut table = DamageTableMut::new(
            layout,
            &mut values,
            &mut attackers,
            &mut targets,
            &mut attacker_modifiers,
            &mut row_modifiers,
        );
        let mut ctx: Ctx = unsafe { core::mem::zeroed() };
        ctx.attack_damage = 100.0;
        ctx.enemy_armor = 30.0;
        table.set_ctx(0, &ctx, Modifiers::default());
        ctx.attack_damage = 200.0;
        table.set_ctx(1, &ctx, Modifiers::default());
        ctx.attack_damage = 100.0;
        ctx.enemy_armor = 60.0;
        table.set_ctx(2, &ctx, Modifiers::default());
        ctx.attack_damage = 200.0;
        table.set_ctx(3, &ctx, Modifiers::default());
        assert!(table.ctx(0).attack_damage == 100.0);
        assert!(table.ctx(1).attack_damage == 200.0);
        assert!(table.ctx(2).attack_damage == 100.0);
        assert!(table.ctx(3).attack_damage == 200.0);
        assert!(table.ctx(0).enemy_armor == 30.0);
        assert!(table.ctx(1).enemy_armor == 30.0);
        assert!(table.ctx(2).enemy_armor == 60.0);
        assert!(table.ctx(3).enemy_armor == 60.0);
    };
}
