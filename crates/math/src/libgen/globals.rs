use {
    crate::{ChampionId, ItemId, RuneId, impls::traits::CastId},
    core::fmt::Debug,
    types::{
        AbilityId, AdaptiveType, AttackType, GameMap, MapMode, Position, StatName, TypeMetadata,
    },
};

#[cfg(feature = "identifiers")]
use types::CtxVar;
#[cfg(feature = "client-data")]
use types::MergeData;

#[cfg(feature = "combos")]
use types::ComboElement;

#[derive(Copy, Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub enum EntityId {
    Champion(ChampionId),
    Item(ItemId),
    Rune(RuneId),
}

impl<T: CastId> From<T> for EntityId {
    fn from(value: T) -> Self {
        value.entity()
    }
}

impl EntityId {
    pub const fn is_champion(&self) -> bool {
        matches!(self, EntityId::Champion(_))
    }

    pub const fn is_item(&self) -> bool {
        matches!(self, EntityId::Item(_))
    }

    pub(crate) const fn is_rune(&self) -> bool {
        matches!(self, EntityId::Rune(_))
    }
}

#[cfg(feature = "engine")]
pub type Closure = fn(&types::Ctx) -> f32;

#[cfg(feature = "engine")]
pub(crate) type AbilityBatch =
    fn(&types::Ctx, crate::model::Modifiers, &mut crate::model::RangeDamage, &mut [i32]);

#[derive(Clone, Copy, Debug)]
pub struct Champion {
    pub name: &'static str,
    pub adaptive_type: AdaptiveType,
    pub attack_type: AttackType,
    pub positions: &'static [Position],
    pub stats: WikiStats,
    pub modifiers: WikiModifiers,
    /// Stats that game modes change, see [`ChampionId::map_stats`]
    pub map_stats: &'static [MapStats],
    pub metadata: &'static [TypeMetadata<AbilityId>],

    #[cfg(feature = "combos")]
    pub combos: &'static [&'static [ComboElement]],

    #[cfg(feature = "client-data")]
    pub merge_data: &'static [MergeData],

    #[cfg(feature = "identifiers")]
    pub identifiers: &'static [&'static [CtxVar]],

    #[cfg(feature = "engine")]
    pub closures: &'static [Closure],

    /// Damage of a basic attack after the per-type multipliers of [`types::Ctx`],
    /// but not the global one. [`crate::libgen::basic_attack`] unless the champion
    /// declares its own, as Corki's bonus true damage
    #[cfg(feature = "engine")]
    pub basic_attack: Closure,

    /// See [`ChampionId::buffs`]
    pub buffs: &'static [AbilityId],

    /// Attack damage that each of [`Self::buffs`] grants
    #[cfg(feature = "engine")]
    pub buff_closures: &'static [Closure],

    #[cfg(feature = "engine")]
    pub ability_batch: AbilityBatch,
}

#[derive(Clone, Copy, Debug)]
#[cfg_attr(feature = "serde", derive(serde::Serialize))]
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
pub struct WikiStats {
    pub health: Stat,
    pub mana: Stat,
    pub armor: Stat,
    pub magic_resist: Stat,
    pub attack_damage: Stat,
    pub attack_speed: Stat,
    pub attack_speed_ratio: f32,
    pub crit_modifier: f32,
    pub crit_base: f32,
    pub move_speed: f32,
}

#[derive(Clone, Copy, Debug)]
#[cfg_attr(feature = "serde", derive(serde::Serialize))]
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
pub struct Stat {
    pub base: f32,
    pub per_level: f32,
}

#[derive(Clone, Copy, Debug)]
pub struct Modifier {
    pub damage_dealt: f32,
    pub damage_taken: f32,
}

/// Stats of a champion that the game modes in `maps` change
#[derive(Clone, Copy, Debug)]
#[cfg_attr(feature = "serde", derive(serde::Serialize))]
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
pub struct MapStats {
    pub maps: &'static [GameMap],
    /// Multiplier of the total attack speed
    pub total_attack_speed: f32,
    /// Every stat on these maps, with the ones the mode changes replaced
    pub stats: WikiStats,
    /// Additive stat progressions, independent of ordinary champion growth.
    pub level_bonuses: &'static [MapStatBonus],
}

#[derive(Clone, Copy, Debug)]
#[cfg_attr(feature = "serde", derive(serde::Serialize))]
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
pub struct MapStatBonus {
    pub stat: StatName,
    /// Parsed level/value samples, in ascending level order.
    pub values: &'static [(u8, f32)],
}

impl MapStatBonus {
    /// Preserve the parsed progression, including its lower and upper bounds.
    pub const fn value(&self, level: u8) -> f32 {
        if self.values.is_empty() {
            return 0.0;
        }

        let mut index = 0;

        while index + 1 < self.values.len() && self.values[index + 1].0 <= level {
            index += 1;
        }

        self.values[index].1
    }
}

#[derive(Clone, Copy, Debug)]
pub struct WikiModifiers {
    pub ofa: Modifier,
    pub usb: Modifier,
    pub aram: Modifier,
    pub ar: Modifier,
    pub nb: Modifier,
    pub swift: Modifier,
    pub urf: Modifier,
}

/// Minimum and maximum damage of an item or a rune, for each attack type
#[cfg(feature = "engine")]
#[derive(Clone, Copy, Debug)]
pub struct DamageFns {
    pub melee: [Closure; 2],
    pub ranged: [Closure; 2],
}

#[cfg(feature = "engine")]
impl DamageFns {
    /// Functions of an entity that deals no damage
    pub const ZERO: [Closure; 2] = [crate::libgen::zero; 2];

    pub const fn of(&self, attack_type: AttackType) -> &[Closure; 2] {
        match attack_type {
            AttackType::Melee => &self.melee,
            AttackType::Ranged => &self.ranged,
        }
    }
}

#[derive(Clone, Copy, Debug)]
pub struct Item {
    pub name: &'static str,
    pub tier: u8,
    pub price: u16,
    pub stats: &'static [(StatName, u16)],
    /// Stats on the modes that change them, see [`ItemId::stats_on`]
    pub map_stats: &'static [(MapMode, &'static [(StatName, u16)])],
    pub maps: &'static [GameMap],
    pub metadata: TypeMetadata<ItemId>,
    pub purchasable: bool,
    pub riot_id: u32,
    pub custom: bool,

    /// None if it deals no damage, as most of them
    #[cfg(feature = "engine")]
    pub damage: Option<&'static DamageFns>,

    #[cfg(feature = "identifiers")]
    pub identifiers: &'static [CtxVar],

    #[cfg(any(feature = "engine", feature = "yew", feature = "formula-docs"))]
    /// Immediate recipe components, preserving quantities as repeated entries.
    /// The engine reads it to consume components, see [`ItemId::consume_components`]
    pub builds_from: &'static [ItemId],
}

#[derive(Clone, Copy, Debug)]
pub struct Rune {
    pub name: &'static str,
    pub metadata: TypeMetadata<RuneId>,
    pub riot_id: u32,
    pub custom: bool,

    /// None if it deals no damage, as most of them
    #[cfg(feature = "engine")]
    pub damage: Option<&'static DamageFns>,

    #[cfg(feature = "identifiers")]
    pub identifiers: &'static [CtxVar],
}

impl Stat {
    /// Constant growth formula used to calculate base-stats and other scaling
    /// related fields
    pub const fn growth(level: u8) -> f32 {
        let factor = level as f32 - 1.0;
        factor * (0.7025 + 0.0175 * factor)
    }

    #[cfg(feature = "engine")]
    pub const fn base_stat(&self, level: u8) -> f32 {
        let growth_factor = Self::growth(level);
        Self::stat_growth(self.base, self.per_level, growth_factor)
    }

    /// Given the base stats and growth factors, return a number after applying the formula
    #[cfg(feature = "engine")]
    pub const fn stat_growth(base: f32, per_level: f32, growth_factor: f32) -> f32 {
        base + per_level * growth_factor
    }
}

impl Item {
    pub const fn is_siml(&self) -> bool {
        let Self {
            purchasable,
            tier,
            price,
            metadata: TypeMetadata { kind, .. },
            ..
        } = *self;

        let check = [
            StatName::AbilityPower,
            StatName::AttackDamage,
            StatName::AdaptiveForce,
            StatName::Lethality,
            StatName::ArmorPenetration,
            StatName::MagicPenetration,
        ];

        let mut allow = false;
        let mut i = 0;

        while i < check.len() {
            if kind.has_stat(check[i]) {
                allow = true;
            }

            i += 1;
        }

        tier >= 3 && price > 0 && purchasable && allow && kind.has_map(GameMap::SummonersRift)
    }
}
