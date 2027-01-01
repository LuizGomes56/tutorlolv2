#[cfg(feature = "engine")]
use {
    crate::{
        items_code::item_const_eval,
        libgen::{Closure, DamageFns},
    },
    types::{AttackType, Ctx},
};

#[cfg(feature = "client-data")]
use crate::{bitset, bitset::*};

use {
    crate::ItemId,
    types::{DamageType, GameMap, MapMode, StatName, TypeMetadata},
};

impl ItemId {
    /// Whether the item may be a simulated purchase: a completed item that changes
    /// damage, see [`ChampionId::siml_items`](crate::ChampionId::siml_items)
    pub const fn is_siml(&self) -> bool {
        self.data().is_siml()
    }

    /// Gold value of the item's stats, priced by the wiki, see
    /// [`stat_gold_value`](crate::stat_gold_value). Passives are not counted
    pub const fn gold_value(&self) -> f32 {
        let stats = self.stats();
        let mut value = 0.0;
        let mut i = 0;

        while i < stats.len() {
            let (stat, amount) = stats[i];

            value += amount as f32 * crate::stat_gold_value(stat);
            i += 1;
        }

        value
    }

    /// How much the item is worth beyond its damage, from `0` to `100`: its stats and
    /// how well they scale into the late game (as penetration does). The formula is
    /// not designed yet, so every item scores `0`
    pub const fn item_score(&self) -> u8 {
        0
    }

    /// [`Self::gold_value`] over the price, `1.0` meaning the stats alone are worth
    /// the item
    pub const fn gold_efficiency(&self) -> f32 {
        match self.price() {
            0 => 0.0,
            price => self.gold_value() / price as f32,
        }
    }

    pub const fn damage_type(&self) -> DamageType {
        self.metadata().damage_type
    }

    pub const fn has_stat(&self, stat_name: StatName) -> bool {
        let stats = self.stats();
        let mut i = 0;

        while i < stats.len() {
            if stats[i].0 as u8 == stat_name as u8 {
                return true;
            }
            i += 1;
        }
        false
    }

    pub const fn riot_id(&self) -> u32 {
        self.data().riot_id
    }

    pub const fn deals_damage(&self) -> bool {
        Self::DAMAGING.contains_const(*self as u32)
    }

    pub const fn deals_max_damage(&self) -> bool {
        Self::MAX_DAMAGING.contains_const(*self as u32)
    }

    /// Its minimum and maximum damage
    #[cfg(feature = "engine")]
    pub const fn closures(&self, attack_type: AttackType) -> &'static [Closure; 2] {
        match self.data().damage {
            Some(damage) => damage.of(attack_type),
            None => &DamageFns::ZERO,
        }
    }

    pub const fn metadata(&self) -> TypeMetadata<Self> {
        self.data().metadata
    }

    #[cfg(feature = "engine")]
    pub const fn eval(&self, ctx: &Ctx, attack_type: AttackType) -> [f32; 2] {
        item_const_eval(*self, ctx, attack_type)
    }

    pub const fn stats(&self) -> &'static [(StatName, u16)] {
        self.data().stats
    }

    /// Stats of this item on `game_map`. Summoner's Rift changes none, and nearly
    /// every game is played there, so the search is cold
    #[inline(always)]
    pub const fn stats_on(&self, game_map: GameMap) -> &'static [(StatName, u16)] {
        let mode = game_map.mode();

        if mode as u8 == MapMode::Default as u8 {
            return self.stats();
        }

        self.find_map_stats(mode)
    }

    /// Search of [`Self::stats_on`], kept out of line so that the check of
    /// Summoner's Rift inlines into the loops over items
    #[cold]
    #[inline(never)]
    const fn find_map_stats(&self, mode: MapMode) -> &'static [(StatName, u16)] {
        let list = self.data().map_stats;
        let mut i = 0;

        while i < list.len() {
            if list[i].0 as u8 == mode as u8 {
                return list[i].1;
            }

            i += 1;
        }

        self.stats()
    }

    pub const fn price(&self) -> u16 {
        self.data().price
    }

    pub const fn tier(&self) -> u8 {
        self.data().tier
    }

    pub const fn purchasable(&self) -> bool {
        self.data().purchasable
    }

    pub const fn maps(&self) -> &'static [GameMap] {
        self.data().maps
    }

    #[cfg(any(feature = "engine", feature = "yew", feature = "formula-docs"))]
    pub const fn builds_from(&self) -> &'static [Self] {
        self.data().builds_from
    }

    /// The owned items that buying this one consumes, taken out of `owned`. Each
    /// component consumes one owned copy, or else its own components, recursively:
    /// with `[200, 210, 250]` owned, buying `300` built from `200 + 210` leaves
    /// `[250]` and returns `[200, 210]`
    #[cfg(feature = "engine")]
    pub fn consume_components(&self, owned: &mut alloc::vec::Vec<Self>) -> alloc::vec::Vec<Self> {
        let mut consumed = alloc::vec::Vec::new();

        self.consume_into(owned, &mut consumed);
        consumed
    }

    #[cfg(feature = "engine")]
    fn consume_into(
        &self,
        owned: &mut alloc::vec::Vec<Self>,
        consumed: &mut alloc::vec::Vec<Self>,
    ) {
        for component in self.builds_from() {
            match owned.iter().position(|item| item == component) {
                Some(i) => consumed.push(owned.remove(i)),
                None => component.consume_into(owned, consumed),
            }
        }
    }

    /// Immediate upgrades: the items whose [`Self::builds_from`] lists this one,
    /// in variant order, each once. Found from the recipes rather than stored,
    /// so it is always their exact reverse
    #[cfg(any(feature = "engine", feature = "yew", feature = "formula-docs"))]
    pub fn builds_into(&self) -> impl Iterator<Item = Self> + '_ {
        use strum::VariantArray;

        Self::VARIANTS
            .iter()
            .copied()
            .filter(move |item| item.builds_from().contains(self))
    }

    pub const fn has_map(&self, game_map: GameMap) -> bool {
        let maps = self.maps();
        let mut i = 0;

        while i < maps.len() {
            if maps[i] as u8 == game_map as u8 {
                return true;
            }
            i += 1;
        }

        false
    }

    /// Number of different stats that `items` give on `game_map`, flat and percent ones
    /// apart: the stacks of [`RuneId::JackOfAllTrades`](crate::RuneId::JackOfAllTrades),
    /// which doesn't count adaptive force
    #[cfg(feature = "engine")]
    pub const fn count_stats(items: &[Self], game_map: GameMap) -> u32 {
        let mut found = 0u32;
        let mut i = 0;

        while i < items.len() {
            let stats = items[i].stats_on(game_map);
            let mut j = 0;

            while j < stats.len() {
                found |= 1 << stats[j].0 as u32;
                j += 1;
            }

            i += 1;
        }

        (found & !(1 << StatName::AdaptiveForce as u32)).count_ones()
    }

    /// Items of the current player that need stacks, or a condition to be met, see
    /// [`ValueException`](crate::model::ValueException)
    #[cfg(feature = "client-data")]
    pub const ALLY_EXCEPTIONS: [Self; 19] = [
        Self::AbyssalMask,
        Self::Bloodsong,
        Self::GuinsoosRageblade,
        Self::HauntingGuise,
        Self::HorizonFocus,
        Self::ImmortalPath,
        Self::ImperialMandate,
        Self::LiandrysTorment,
        Self::Riftmaker,
        Self::SpearOfShojin,
        Self::Terminus,
        Self::DarkSeal,
        Self::Dragonheart,
        Self::DemonKingsCrown,
        Self::RiteOfRuin,
        Self::MejaisSoulstealer,
        Self::Hubris,
        Self::BloodlettersCurse,
        Self::BlackCleaver,
    ];

    #[cfg(feature = "client-data")]
    pub const ENEMY_EXCEPTIONS: [Self; 3] =
        [Self::Dragonheart, Self::DemonKingsCrown, Self::BlackCleaver];

    #[cfg(feature = "client-data")]
    pub const SIZE_OF_EXCEPTIONS: usize = max_usize(
        bitset_size(bitset!(ItemId::ALLY_EXCEPTIONS => [usize])),
        bitset_size(bitset!(ItemId::ENEMY_EXCEPTIONS => [usize])),
    );

    #[cfg(feature = "client-data")]
    pub const fn exceptions(ally: bool) -> BitSetExc {
        match ally {
            true => bitset!(ItemId::ALLY_EXCEPTIONS),
            false => bitset!(ItemId::ENEMY_EXCEPTIONS),
        }
    }

    #[cfg(feature = "identifiers")]
    pub const fn identifiers(&self) -> &'static [types::CtxVar] {
        self.data().identifiers
    }
}
