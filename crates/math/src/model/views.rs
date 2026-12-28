//! Rows of a [`DamageTable`] with what deals each damage, so callers find a
//! value by its [`AbilityId`], [`ItemId`], [`RuneId`] or [`ComboStep`] rather
//! than by its position
use super::*;
use crate::Monster;

/// A damage and the metadata of what deals it
#[derive(Clone, Copy, Debug, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize))]
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
pub struct Labeled<T, D> {
    pub metadata: TypeMetadata<T>,
    pub damage: D,
}

impl<T: Copy, D> Labeled<T, D> {
    /// The ability, item, rune or buff that deals the damage
    pub const fn kind(&self) -> T {
        self.metadata.kind
    }
}

/// One row of a [`DamageTable`] with its labels: each ability deals one value,
/// as each buff, and each item and rune a [`RangeDamage`]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct DamageView<'a> {
    pub damages: Damages<'a>,
    pub abilities_meta: &'a [TypeMetadata<AbilityId>],
    /// Items the player owns, labels of the first item pairs
    pub items_meta: &'a [TypeMetadata<ItemId>],
    /// The simulated purchase of this row, label of the last item pair
    pub purchase: Option<TypeMetadata<ItemId>>,
    pub runes_meta: &'a [TypeMetadata<RuneId>],
    pub buffs_meta: &'a [TypeMetadata<BuffId>],
}

impl<'a> DamageView<'a> {
    pub const fn attacks(&self) -> Attacks {
        self.damages.attacks
    }

    /// Context the row was evaluated with
    pub const fn ctx(&self) -> Ctx {
        self.damages.ctx
    }

    /// Sum of the on-hit range, abilities, items, runes and buffs, see [`Damages::sum`]
    pub const fn sum(&self) -> i32 {
        self.damages.sum()
    }

    /// Damage of each ability, in the champion's order
    pub fn abilities(&self) -> impl Iterator<Item = Labeled<AbilityId, i32>> + 'a {
        self.abilities_meta
            .iter()
            .zip(self.damages.abilities)
            .map(|(&metadata, &damage)| Labeled { metadata, damage })
    }

    pub fn ability(&self, ability_id: AbilityId) -> Option<i32> {
        self.abilities()
            .find(|ability| ability.kind() == ability_id)
            .map(|ability| ability.damage)
    }

    /// Damage of each owned item, then of the simulated purchase if any
    pub fn items(&self) -> impl Iterator<Item = Labeled<ItemId, RangeDamage>> + 'a {
        let labels = self.items_meta.iter().copied().chain(self.purchase);

        pairs(labels, self.damages.items)
    }

    /// Damage of `item_id`. When the purchase is an owned item, the owned one
    pub fn item(&self, item_id: ItemId) -> Option<RangeDamage> {
        self.items()
            .find(|item| item.kind() == item_id)
            .map(|item| item.damage)
    }

    pub fn runes(&self) -> impl Iterator<Item = Labeled<RuneId, RangeDamage>> + 'a {
        pairs(self.runes_meta.iter().copied(), self.damages.runes)
    }

    pub fn rune(&self, rune_id: RuneId) -> Option<RangeDamage> {
        self.runes()
            .find(|rune| rune.kind() == rune_id)
            .map(|rune| rune.damage)
    }

    /// Damage of each buff of dragons the player has
    pub fn buffs(&self) -> impl Iterator<Item = Labeled<BuffId, i32>> + 'a {
        self.buffs_meta
            .iter()
            .zip(self.damages.buffs)
            .map(|(&metadata, &damage)| Labeled { metadata, damage })
    }

    pub fn buff(&self, buff_id: BuffId) -> Option<i32> {
        self.buffs()
            .find(|buff| buff.kind() == buff_id)
            .map(|buff| buff.damage)
    }
}

/// Labels the `(minimum, maximum)` pairs of items and runes
fn pairs<'a, T: Copy + 'a>(
    labels: impl Iterator<Item = TypeMetadata<T>> + 'a,
    values: &'a [i32],
) -> impl Iterator<Item = Labeled<T, RangeDamage>> + 'a {
    labels
        .zip(values.chunks_exact(2))
        .map(|(metadata, pair)| Labeled {
            metadata,
            damage: RangeDamage {
                minimum_damage: pair[0],
                maximum_damage: pair[1],
            },
        })
}

/// The combo columns of a row, with the step each damage belongs to
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ComboView<'a> {
    pub row: ComboRow<'a>,
    /// The expanded steps, labels of [`ComboRow::steps`]
    pub combo: &'a [ComboStep],
}

impl<'a> ComboView<'a> {
    pub const fn total(&self) -> i32 {
        self.row.total
    }

    /// Health after the last step, negative after an overkill
    pub const fn final_health(&self) -> i32 {
        self.row.final_health
    }

    /// Damage of each step, in order
    pub fn steps(&self) -> impl Iterator<Item = (ComboStep, i32)> + 'a {
        self.combo
            .iter()
            .copied()
            .zip(self.row.steps.iter().copied())
    }

    /// The step that brings health to `0` or executes the target, and its position in the combo
    pub fn kill_step(&self) -> Option<(usize, ComboStep)> {
        let index = self.row.kill_step?;

        self.combo.get(index).map(|&step| (index, step))
    }
}

impl Realtime<'_> {
    /// Index of the enemy in [`Realtime::enemies`] with this Riot ID
    pub fn enemy_index(&self, riot_id: &str) -> Option<usize> {
        self.enemies
            .iter()
            .position(|enemy| enemy.riot_id == riot_id)
    }

    /// Index of the first enemy playing `champion_id`
    pub fn enemy_index_of(&self, champion_id: ChampionId) -> Option<usize> {
        self.enemies
            .iter()
            .position(|enemy| enemy.champion_id == champion_id)
    }

    fn view<'s>(&'s self, damages: Damages<'s>, purchase: Option<ItemId>) -> DamageView<'s> {
        DamageView {
            damages,
            abilities_meta: self.current_player.champion_id.data().metadata,
            items_meta: &self.items_meta,
            purchase: purchase.map(|item_id| item_id.data().metadata),
            runes_meta: &self.runes_meta,
            buffs_meta: &self.buffs_meta,
        }
    }

    /// Damages against enemy `e` with the player's own items
    pub fn enemy_view(&self, e: usize) -> Option<DamageView<'_>> {
        (e < self.enemies.len()).then(|| self.view(self.enemy_damages(e), None))
    }

    /// Damages against enemy `e` after buying `item_id`, one of
    /// [`Realtime::siml_items`]
    pub fn purchase_view(&self, e: usize, item_id: ItemId) -> Option<DamageView<'_>> {
        let i = self.siml_index(item_id)?;

        (e < self.enemies.len()).then(|| self.view(self.siml_damages(e, i), Some(item_id)))
    }

    /// The combo against enemy `e` with the player's own items. `None` without
    /// a combo
    pub fn enemy_combo(&self, e: usize) -> Option<ComboView<'_>> {
        (e < self.enemies.len())
            .then(|| self.damages.combo(e * self.rows_per_enemy()))
            .flatten()
            .map(|row| ComboView {
                row,
                combo: &self.combo,
            })
    }

    /// The combo against enemy `e` after buying `item_id`
    pub fn purchase_combo(&self, e: usize, item_id: ItemId) -> Option<ComboView<'_>> {
        let i = self.siml_index(item_id)?;

        (e < self.enemies.len())
            .then(|| self.siml_combo(e, i))
            .flatten()
            .map(|row| ComboView {
                row,
                combo: &self.combo,
            })
    }

    /// Simulated purchases against enemy `e`, the one whose combo deals the
    /// most damage first. Empty without a combo
    pub fn combo_ranking_items(&self, e: usize) -> impl Iterator<Item = ItemId> + '_ {
        self.combo_ranking(e)
            .iter()
            .map(|&i| self.siml_items[i as usize])
    }
}

impl OutputGame {
    fn view<'s>(&'s self, damages: Damages<'s>) -> DamageView<'s> {
        DamageView {
            damages,
            abilities_meta: self.current_player.champion_id.data().metadata,
            items_meta: &self.items_meta,
            purchase: None,
            runes_meta: &self.runes_meta,
            buffs_meta: &self.buffs_meta,
        }
    }

    /// Damages against enemy `e`
    pub fn enemy_view(&self, e: usize) -> Option<DamageView<'_>> {
        (e < self.enemies.len()).then(|| self.view(self.enemy_damages(e)))
    }

    /// Damages against `monster`. `None` if the monsters weren't asked for, see
    /// [`InputGame::monsters`]
    pub fn monster_view(&self, monster: Monster) -> Option<DamageView<'_>> {
        self.monster_damages(monster as usize)
            .map(|damages| self.view(damages))
    }

    /// The combo against enemy `e`. `None` without a combo
    pub fn enemy_combo(&self, e: usize) -> Option<ComboView<'_>> {
        (e < self.enemies.len())
            .then(|| self.damages.combo(e))
            .flatten()
            .map(|row| ComboView {
                row,
                combo: &self.combo,
            })
    }

    /// The combo against `monster`. `None` without a combo or without monsters
    pub fn monster_combo(&self, monster: Monster) -> Option<ComboView<'_>> {
        self.monster_row(monster as usize)
            .and_then(|r| self.damages.combo(r))
            .map(|row| ComboView {
                row,
                combo: &self.combo,
            })
    }

    /// Damage of one attack against a turret with `bulwark_stacks` stacks of
    /// its Bulwark, at most [`L_TWRD`] `- 1`
    pub fn tower_damage(&self, bulwark_stacks: usize) -> Option<i32> {
        self.tower_damages.get(bulwark_stacks).copied()
    }
}
