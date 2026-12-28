//! Steps of a combo and the columns its evaluation writes, see [`crate::combo`]
use super::*;

/// One step of a combo, as the client sends it. Steps are evaluated in order.
/// An empowered ability and its following attack share one combat event;
/// their damage still occupies separate columns. See [`crate::combo`]
#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
#[cfg_attr(feature = "bincode", derive(bincode::Encode, bincode::Decode))]
pub enum ComboStep {
    /// An ability's intrinsic damage, or the bonus part of an empowered attack.
    /// One of [`crate::ChampionId::buffs`] deals nothing, and raises the attack
    /// damage of the next steps. When it is already active, as it may be in a live
    /// game, the attack damage includes it: leave it out of the combo
    Ability(AbilityId),
    /// Basic attack. Owned every-hit items apply on it automatically
    Attack,
    /// Critical strike, a basic attack too
    Crit,
    /// Damage of one owned item, as Lich Bane's proc
    Item(ItemId),
    /// Damage of one owned rune
    Rune(RuneId),
    /// A basic attack with the owned every-hit effects
    OnhitMin,
    /// A basic attack with manually selected conditional on-hit effects.
    /// Every-hit and periodic effects are resolved automatically.
    OnhitMax,
    /// Ignite's damage, independent of attack and on-hit counters.
    Ignite,
}

/// Longest combo a request may send, before expansion
pub const MAX_COMBO_STEPS: usize = 64;

impl ComboStep {
    /// Whether the step may be listed in a combo. Every-hit items and runes apply
    /// on every attack by themselves, so listing them is rejected, see
    /// [`crate::combo::ComboError::EveryHitListed`]
    pub const fn is_listable(&self) -> bool {
        let attributes = match self {
            Self::Item(item_id) => item_id.metadata().attributes,
            Self::Rune(rune_id) => rune_id.metadata().attributes,
            _ => return true,
        };

        !matches!(
            attributes.trigger(),
            types::Trigger::EveryHit | types::Trigger::EveryCrit
        )
    }

    /// Whether the step is an ability the player casts, and not a passive
    #[cfg(feature = "engine")]
    pub(crate) const fn is_cast(&self) -> bool {
        matches!(
            self,
            Self::Ability(AbilityId::Q(_) | AbilityId::W(_) | AbilityId::E(_) | AbilityId::R(_))
        )
    }

    /// The steps of `steps` that may be listed, at most
    /// [`MAX_COMBO_STEPS`] of them: what the apps send of a stack
    pub fn listable(steps: impl IntoIterator<Item = Self>) -> ::alloc::vec::Vec<Self> {
        steps
            .into_iter()
            .filter(Self::is_listable)
            .take(MAX_COMBO_STEPS)
            .collect()
    }
}

impl From<types::ComboElement> for ComboStep {
    fn from(element: types::ComboElement) -> Self {
        match element {
            types::ComboElement::Ability(ability_id) => Self::Ability(ability_id),
            types::ComboElement::Attack => Self::Attack,
        }
    }
}

/// Combo columns of one row of a [`DamageTable`]: the damage of each expanded
/// step, then [`Self::SUMMARY`] values
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ComboRow<'a> {
    /// Damage of each step, in the order of `Realtime::combo`
    pub steps: &'a [i32],
    /// Sum of every step. It may exceed the starting health (overkill)
    pub total: i32,
    /// Health after the last step, negative after an overkill. An execute takes no
    /// health, so it may be positive though [`Self::kill_step`] killed the target
    pub final_health: i32,
    /// Index of the step that brings health to `0` or executes the target, if any. For an empowered
    /// attack, this is the associated Attack or Crit column.
    pub kill_step: Option<usize>,
}

impl<'a> ComboRow<'a> {
    /// Columns after the steps: total, final health and killing step
    pub const SUMMARY: usize = 3;

    /// Reads the combo columns written by [`crate::combo`], `None` if empty
    pub const fn new(columns: &'a [i32]) -> Option<Self> {
        let Some((steps, summary)) = columns.split_last_chunk::<3>() else {
            return None;
        };

        let [total, final_health, kill_step] = *summary;

        Some(Self {
            steps,
            total,
            final_health,
            kill_step: match kill_step {
                ..0 => None,
                step => Some(step as usize),
            },
        })
    }
}
