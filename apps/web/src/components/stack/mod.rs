mod insert;
mod remover;
pub mod storage;
mod table;

use crate::utils::tray::{Tray, TrayAction, TrayEntry};
use bincode::{Decode, Encode};
use derive_more::{Deref, DerefMut};
use math::{AbilityId, ChampionId, ComboElement, ItemId, RuneId, TypeMetadata, model::ComboStep};
use std::{cell::RefCell, rc::Rc};
use yew::{
    Callback, Reducible, UseReducerHandle, UseStateHandle, hook, use_callback, use_effect_with,
    use_mut_ref,
};

/// The combo of a page's stack, read by the loop that calculates its results, see
/// [`Stack::combo`]. Results are calculated with the combo, so the totals of
/// [`StackTable`] come from the engine: on-hit counters, empowered attacks and toggles
pub type ComboHandle = Rc<RefCell<Vec<ComboStep>>>;

/// A [`ComboHandle`] for the loops of a page
#[hook]
pub fn use_combo() -> ComboHandle {
    use_mut_ref(Vec::new)
}

/// Keeps `handle` at the combo of `stack`, see [`Stack::combo`]
#[hook]
pub fn use_combo_sync(stack: &Stack, handle: &ComboHandle) {
    use_effect_with((stack.clone(), handle.clone()), |(stack, handle)| {
        *handle.borrow_mut() = stack.combo();
    });
}

pub use insert::StackInsert;
pub use remover::StackRemover;
pub use table::StackTable;

#[derive(Clone, Default, Deref, DerefMut, PartialEq)]
pub struct Stack {
    champion_id: ChampionId,

    #[deref]
    #[deref_mut]
    values: Tray<StackValue>,
}

impl Stack {
    /// The combo the results are calculated with: the steps that may be listed
    pub fn combo(&self) -> Vec<ComboStep> {
        ComboStep::listable(self.iter().map(|entry| entry.value.step()))
    }

    #[hook]
    pub fn use_push(stack: &UseReducerHandle<Stack>) -> Callback<StackValue> {
        let stack = stack.clone();

        use_callback((), move |value, _| {
            stack.dispatch(TrayAction::Insert(value))
        })
    }

    fn default_metadata_values<T: Copy>(
        metadata: &[TypeMetadata<T>],
        value: fn(usize, T) -> StackValue,
    ) -> impl Iterator<Item = StackValue> + '_ {
        // Item and rune damage arrays reserve a min/max pair per metadata
        // entry, including entries whose maximum column stays zero.
        metadata
            .iter()
            .enumerate()
            .map(move |(i, m)| value(i * 2, m.kind))
            .filter(|value| value.is_listable())
    }

    pub fn new(
        combo_index: &UseStateHandle<usize>,
        champion_id: ChampionId,
        items_meta: &[TypeMetadata<ItemId>],
        runes_meta: &[TypeMetadata<RuneId>],
    ) -> Self {
        let combos = champion_id.combos();
        let i = **combo_index % combos.len().max(1);

        combo_index.set(i);

        Stack {
            champion_id,
            values: Tray::new(
                combos
                    .get(i)
                    .into_iter()
                    .flat_map(|list| list.iter())
                    .map(|&element| StackValue::from_element(champion_id, element))
                    .map(TrayEntry::new)
                    .chain(
                        Self::default_metadata_values(items_meta, StackValue::Item)
                            .map(TrayEntry::new),
                    )
                    .chain(
                        Self::default_metadata_values(runes_meta, StackValue::Rune)
                            .map(TrayEntry::new),
                    ),
            ),
        }
    }

    pub fn reconcile(
        &self,
        champion_id: ChampionId,
        items_meta: &[TypeMetadata<ItemId>],
        runes_meta: &[TypeMetadata<RuneId>],
    ) -> Self {
        let valid = |entry: &TrayEntry<StackValue>| {
            entry.value.is_listable()
                && match entry.value {
                    StackValue::Item(slot, item_id) => {
                        items_meta.get(slot / 2).is_some_and(|m| m.kind == item_id)
                            && (slot % 2 == 0 || item_id.deals_max_damage())
                    }
                    StackValue::Rune(slot, rune_id) => {
                        runes_meta.get(slot / 2).is_some_and(|m| m.kind == rune_id)
                            && (slot % 2 == 0 || rune_id.deals_max_damage())
                    }
                    StackValue::Ability { slot, ability_id } => {
                        champion_id == self.champion_id
                            && champion_id.index_of_ability(ability_id) == Some(slot)
                    }
                    StackValue::Buff(ability_id) => {
                        champion_id == self.champion_id && champion_id.buffs().contains(&ability_id)
                    }
                    _ => true,
                }
        };

        if champion_id == self.champion_id && self.iter().all(|entry| valid(&entry)) {
            return self.clone();
        }

        let values = self.iter().filter(valid).collect();

        Self {
            champion_id,
            values,
        }
    }
}

impl Reducible for Stack {
    type Action = TrayAction<Self, StackValue>;

    fn reduce(self: Rc<Self>, action: Self::Action) -> Rc<Self> {
        let mut new = self;
        let new_mut = Rc::make_mut(&mut new);

        action.apply(new_mut);
        new
    }
}

#[derive(Clone, Copy, Debug, Decode, Encode, PartialEq)]
pub enum StackValue {
    Ability {
        slot: usize,
        ability_id: AbilityId,
    },
    Item(usize, ItemId),
    Rune(usize, RuneId),
    BasicAttack,
    CritStrike,
    OnhitMin,
    OnhitMax,
    Ignite,
    /// An ability that deals no damage but increases that of the steps after it, see
    /// [`ChampionId::buffs`]. Last, as saved stacks hold the position of each variant
    Buff(AbilityId),
}

impl StackValue {
    /// The value of a step of a champion's combo: an ability is a column of the damage
    /// table, or else one of [`ChampionId::buffs`], which have none
    fn from_element(champion_id: ChampionId, element: ComboElement) -> Self {
        match element {
            ComboElement::Ability(ability_id) => match champion_id.index_of_ability(ability_id) {
                Some(slot) => Self::Ability { slot, ability_id },
                None => Self::Buff(ability_id),
            },
            ComboElement::Attack => Self::BasicAttack,
        }
    }

    /// Whether the value may be in the stack. Every-hit items and runes apply on
    /// each attack by themselves, so the stack doesn't offer them, see
    /// [`ComboStep::is_listable`]
    pub fn is_listable(self) -> bool {
        self.step().is_listable()
    }

    /// The combo step of this source. An item's or rune's max damage is the same
    /// step: the engine evaluates the strongest proc
    pub fn step(self) -> ComboStep {
        match self {
            Self::Ability { ability_id, .. } | Self::Buff(ability_id) => {
                ComboStep::Ability(ability_id)
            }
            Self::Item(_, item) => ComboStep::Item(item),
            Self::Rune(_, rune) => ComboStep::Rune(rune),
            Self::BasicAttack => ComboStep::Attack,
            Self::CritStrike => ComboStep::Crit,
            Self::OnhitMin => ComboStep::OnhitMin,
            Self::OnhitMax => ComboStep::OnhitMax,
            Self::Ignite => ComboStep::Ignite,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use strum::VariantArray;

    #[test]
    fn unchanged_reconciliation_shares_values_and_changed_metadata_removes_stale_entries() {
        let champion_id = ChampionId::default();
        let stack = Stack {
            champion_id,
            values: Tray::new([
                TrayEntry {
                    id: 10,
                    value: StackValue::BasicAttack,
                },
                TrayEntry {
                    id: 20,
                    value: StackValue::Item(0, ItemId::NashorsTooth),
                },
            ]),
        };
        let metadata = [ItemId::NashorsTooth.data().metadata];
        let same = stack.reconcile(champion_id, &metadata, &[]);
        assert_eq!(same.values().as_ptr(), stack.values().as_ptr());
        let changed = same.reconcile(champion_id, &[], &[]);
        assert_eq!(changed.values(), &[StackValue::BasicAttack]);
        assert_eq!(changed.iter().next().unwrap().id, 10);
        assert_eq!(stack.len(), 2);
    }

    /// Buffs, as Riven's Blade of the Exile, have no damage column but are steps too
    #[test]
    fn every_step_of_a_default_combo_is_kept() {
        let mut buffs = 0;

        for &champion_id in ChampionId::VARIANTS {
            for combo in champion_id.combos() {
                let values = combo
                    .iter()
                    .map(|&element| StackValue::from_element(champion_id, element))
                    .collect::<Vec<_>>();
                let steps = combo
                    .iter()
                    .map(|&element| ComboStep::from(element))
                    .collect::<Vec<_>>();

                let stack = Stack {
                    champion_id,
                    values: values.iter().collect(),
                };
                let kept = stack.reconcile(champion_id, &[], &[]);

                assert_eq!(kept.values(), values, "{champion_id:?}");
                assert_eq!(kept.combo(), steps, "{champion_id:?}");
                buffs += values
                    .iter()
                    .filter(|value| matches!(value, StackValue::Buff(_)))
                    .count();
            }
        }

        assert!(buffs > 0);
    }

    #[test]
    fn buffs_of_another_champion_are_removed() {
        let buff = StackValue::Buff(ChampionId::Riven.buffs()[0]);
        let stack = Stack {
            champion_id: ChampionId::Riven,
            values: [buff, StackValue::BasicAttack].iter().collect(),
        };

        assert_eq!(
            stack.reconcile(ChampionId::Vayne, &[], &[]).values(),
            [StackValue::BasicAttack]
        );

        let invalid = Stack {
            champion_id: ChampionId::Garen,
            values: [buff].iter().collect(),
        };

        assert_eq!(invalid.reconcile(ChampionId::Garen, &[], &[]).len(), 0);
    }
}
