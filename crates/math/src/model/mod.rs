//! Declaration of structs, constants, enums and methods that are
//! used in all other modules of this library.
//!
//! ### Features
//! - `bincode` - implements `Encode` `Decode` or `BorrowDecode` traits
//!   to all eligible structs and enums
//! - `serde` - implements `Serialize` `Deserialize` traits to all eligible
//!   structs and enums. Structs that have `'static` lifetimes do not implement
//!   `Deserialize`

use {
    crate::{
        ChampionId, ItemId, RuneId,
        bitset::{BitSetArray, sizeof_bitset},
        libgen::L_TWRD,
    },
    alloc::boxed::Box,
    core::{num::NonZeroU8, str::FromStr},
    strum::EnumCount,
    types::{
        AbilityId, AbilityName, AdaptiveType, AttackSpeedRatio, Attrs, Ctx, CtxAttacker, CtxTarget,
        DamageMultipliers, DamageType, GameMap, Position, TargetKind, TypeMetadata,
    },
};

#[cfg(feature = "engine")]
use crate::libgen::items;

#[cfg(feature = "engine")]
use crate::libgen::Closure;

pub mod formulas;

mod combo;
mod damage_table;
mod dragons;
mod known_game;
mod monsters;
mod owned_input;
mod views;

pub use combo::*;
pub use damage_table::{DamageTableMut, MonsterGroup};
pub use dragons::*;
pub use known_game::*;
pub use monsters::*;
pub use owned_input::*;
pub use types::AbilityLevels;
/// Holds the real resistence that a enemy has, after applying the appropriate
/// armor or magic penetrations that the current player has, and other buffs or
/// penalties applied. Field `modifier` is a value between `0.0` and `1.0` that
/// represents the number that will be multiplied by the raw damage to obtain
/// the precise final damage
pub use types::ResistValue;
pub use views::*;

/// Holds the compile-time known metadata and closures of the current champion,
/// obtained from the static variable [`CHAMPION_CACHE`]. Note that
/// the current champion is only known at runtime, but since the application knowns
/// all the possible champion's data at compile-time, the length of both metadata
/// and closures is known and lives forever, unlike the ones in variant [`DamageKind`]
#[doc(hidden)]
#[cfg(feature = "engine")]
#[derive(Clone, Copy, Debug, PartialEq, PartialOrd)]
pub struct StaticDamageKind<T: 'static> {
    pub metadata: &'static [TypeMetadata<T>],
    pub closures: &'static [Closure],
}

/// Runtime-known values that depend on how many damaging items or runes the
/// current player has. Holds the metadata and closures of the given `T` parameter.
/// See [`TypeMetadata`] and [`Closure`] for more details
#[doc(hidden)]
#[cfg(feature = "engine")]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct DamageKind<T> {
    /// Vector of the [`TypeMetadata`] of either [`ItemId`] or [`RuneId`]
    /// Order is not guaranteed and none of these values are knonwn at compile time
    /// since they depend on how many damaging items the current player has
    pub metadata: Box<[TypeMetadata<T>]>,
    /// Vector of closures of some [`ItemId`] or [`RuneId`], defined by the generic
    /// parameter `T`. See [`Closure`] to learn more of how to evaluate these
    /// functions, and what they return
    pub closures: Box<[Closure]>,
}

/// Contains all the results from function [`crate::realtime::realtime`] that could be extracted
/// from the input game data. It includes all the information about items, runes,
/// and abilities damage against each champion in the enemy team, inferring their
/// stats and applying the appropriate damage modifiers. This struct is not
/// organized in a very convenient way in order to reduce memory usage. Note that
/// the size of this struct is often larger than `70 KB`, and it is created every
/// second, while part of its fields live in the caller function, which is why it
/// has lifetime annotations.
#[derive(Clone, Debug, PartialEq, PartialOrd)]
#[cfg_attr(feature = "serde", derive(serde::Serialize))]
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
#[cfg_attr(feature = "bincode", derive(bincode::Encode, bincode::BorrowDecode))]
pub struct Realtime<'a> {
    /// Contains the information about the current player
    pub current_player: CurrentPlayer<'a>,

    /// Holds the recovered information about each enemy in the opposing team. including
    /// how much damage they will take for each item, rune, or ability of the current player
    pub enemies: Box<[Enemy<'a>]>,

    /// Holds a contiguous table with all the damages that have been calculated,
    /// for each enemy, including the simulated purchases and evaluation context
    pub damages: DamageTable,

    /// Steps of the combo after [`crate::combo::ComboSource::expand`], labels of
    /// the columns of [`DamageTable::combo`]. Empty without a combo
    pub combo: Box<[ComboStep]>,

    /// Simulated purchases, each with a row after every enemy's own: the items
    /// commonly built by the player's champion, see [`ChampionId::siml_items`].
    /// Its length varies by champion, see [`Realtime::rows_per_enemy`]
    pub siml_items: Box<[ItemId]>,

    /// F3: for each enemy, indexes of [`Realtime::siml_items`], from the candidate
    /// whose combo deals the most damage to the least. Empty without a combo, see
    /// [`Realtime::combo_ranking`]
    pub combo_ranking: Box<[u16]>,

    /// The game's scoreboard. Contains meaningful information about each champion
    /// in both teams, including the current player. This data is not guaranteed
    /// to be ordered based on team. Sorting this vector has to be done by the caller
    pub scoreboard: Box<[Scoreboard<'a>]>,

    /// Metadata for owned damaging items, in the order of every enemy's base item pairs.
    /// Every simulated purchase appends one pair without extending this slice;
    /// use `siml_items[i].data().metadata` for that final pair.
    pub items_meta: Box<[TypeMetadata<ItemId>]>,

    /// Vector of the [`TypeMetadata<RuneId>`] of all damaging runes the player had
    pub runes_meta: Box<[TypeMetadata<RuneId>]>,

    /// Buffs of dragons that deal damage, in the order of [`Damages::buffs`]
    pub buffs_meta: Box<[TypeMetadata<BuffId>]>,

    /// Game time in seconds
    pub game_time: u32,

    /// Level of each ability of the current player
    pub ability_levels: AbilityLevels,

    /// The dragons each team killed, their souls, and whether the player has the
    /// Aspect of the Dragon
    pub dragons: Dragons,
}

impl Realtime<'_> {
    /// Rows of each enemy: its own, then one per simulated purchase
    pub fn rows_per_enemy(&self) -> usize {
        1 + self.siml_items.len()
    }

    pub fn enemy_damages(&self, e: usize) -> Damages<'_> {
        self.damages.row(e * self.rows_per_enemy())
    }

    /// Damages against enemy `e` after buying `siml_items[i]`
    pub fn siml_damages(&self, e: usize, i: usize) -> Damages<'_> {
        self.damages.row(e * self.rows_per_enemy() + 1 + i)
    }

    /// Index of `item_id` in [`Realtime::siml_items`]
    pub fn siml_index(&self, item_id: ItemId) -> Option<usize> {
        self.siml_items.iter().position(|&id| id == item_id)
    }

    /// Candidates against enemy `e`, best first: indexes of [`Realtime::siml_items`].
    /// Their combo results are in [`Realtime::siml_combo`]. Empty without a combo
    pub fn combo_ranking(&self, e: usize) -> &[u16] {
        let n = self.siml_items.len();

        self.combo_ranking
            .get(e * n..(e + 1) * n)
            .unwrap_or_default()
    }

    /// Combo results of candidate `i` against enemy `e`, see [`ComboRow`]
    pub fn siml_combo(&self, e: usize, i: usize) -> Option<ComboRow<'_>> {
        self.damages.combo(e * self.rows_per_enemy() + 1 + i)
    }

    /// Candidates against enemy `e`, by the damage they add, most first: the index
    /// in [`Realtime::siml_items`], the damage and the item's score, see
    /// [`ItemId::item_score`]. The damage is the combo's when there is a combo, else
    /// the sum of the row
    pub fn item_ranking(&self, e: usize) -> ::alloc::vec::Vec<ItemRank> {
        let base = match self.combo.is_empty() {
            true => self.enemy_damages(e).sum(),
            false => self
                .damages
                .combo(e * self.rows_per_enemy())
                .map_or(0, |combo| combo.total),
        };

        let mut ranking = (0..self.siml_items.len())
            .map(|i| {
                let damage = match self.siml_combo(e, i) {
                    Some(combo) => combo.total,
                    None => self.siml_damages(e, i).sum(),
                };

                ItemRank {
                    index: i,
                    item_id: self.siml_items[i],
                    damage: damage.saturating_sub(base).max(0),
                    score: self.siml_items[i].item_score(),
                }
            })
            .collect::<::alloc::vec::Vec<_>>();

        // Stable, so ties keep the order of `siml_items`
        ranking.sort_by_key(|rank| core::cmp::Reverse((rank.damage, rank.score)));
        ranking
    }
}

/// A simulated purchase in [`Realtime::item_ranking`]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize))]
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
pub struct ItemRank {
    /// Index in [`Realtime::siml_items`]
    pub index: usize,
    /// The simulated purchase, `siml_items[index]`
    pub item_id: ItemId,
    /// Damage the purchase adds against the enemy
    pub damage: i32,
    /// How much the item is worth beyond its damage, see [`ItemId::item_score`]
    pub score: u8,
}

#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
#[cfg_attr(feature = "bincode", derive(bincode::Encode, bincode::BorrowDecode))]
pub struct Scoreboard<'a> {
    #[cfg_attr(feature = "serde", serde(borrow))]
    pub riot_id: &'a str,
    pub assists: u8,
    pub creep_score: u16,
    pub deaths: u8,
    pub kills: u8,
    pub champion_id: ChampionId,
    pub position: Position,
    pub team: Team,
}

#[derive(Clone, Debug, PartialEq, PartialOrd)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
#[cfg_attr(feature = "bincode", derive(bincode::Encode, bincode::BorrowDecode))]
pub struct CurrentPlayer<'a> {
    #[cfg_attr(feature = "serde", serde(borrow))]
    pub riot_id: &'a str,
    pub base_stats: BasicStats,
    pub bonus_stats: BasicStats,
    pub current_stats: PlayerStats,
    pub level: NonZeroU8,
    pub team: Team,
    pub adaptive_type: AdaptiveType,
    pub position: Position,
    pub champion_id: ChampionId,
    pub game_map: GameMap,
    // pub _padding: u16,
}

#[derive(Clone, Copy, Debug, PartialEq, PartialOrd)]
#[cfg_attr(feature = "serde", derive(serde::Serialize))]
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
#[cfg_attr(feature = "bincode", derive(bincode::Encode))]
pub struct EnemyState<'a> {
    pub current_stats: Option<EnemyStats>,
    pub base_stats: SimpleStats,
    pub items: &'a [ItemId],
    pub stacks: u32,
    pub champion_id: ChampionId,
    pub earth_dragons: u16,
    pub level: NonZeroU8,
    pub item_exceptions: &'a [ValueException],
    pub game_map: GameMap,
    /// What it is, [`TargetKind::Champion`] by default
    pub target_kind: TargetKind,
}

/// Defines the state of the current player, that will be used
/// to calculate the final necessary evaluation data of the enemy
/// player. This struct should be the same used for all champions
#[doc(hidden)]
#[derive(Clone, Copy, Debug, PartialEq, PartialOrd)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
#[cfg_attr(feature = "bincode", derive(bincode::Encode, bincode::Decode))]
pub struct SelfState {
    /// Total bonus attack speed as a ratio, including growth and temporary effects.
    /// When reconstructed from observed attacks/sec, this cannot recover bonuses
    /// hidden by an attack speed cap in the live API.
    #[cfg_attr(feature = "serde", serde(default))]
    pub bonus_attack_speed_ratio: AttackSpeedRatio,
    pub stacks: f32,
    /// Movement speed above the champion's base, before the soft caps
    #[cfg_attr(feature = "serde", serde(default))]
    pub bonus_move_speed: f32,
    pub ability_levels: AbilityLevels,
    pub current_stats: PlayerStats,
    /// Bonus stats are the difference to `current_stats`, see [`Ctx`]
    pub base_stats: BasicStats,
    pub level: NonZeroU8,
    pub adaptive_type: AdaptiveType,
    /// Owns Infinity Edge, which some abilities' critical strikes read, see
    /// [`types::Ctx::infinity_edge`]
    #[cfg_attr(feature = "serde", serde(default))]
    pub infinity_edge: bool,
}

/// Holds the intermediary data of some enemy champion, including fields
/// necessary to have a more precise calculation of the damage against this
/// target. Each enemy champion should have their own instance of this struct
#[doc(hidden)]
#[derive(Clone, Copy, Debug, PartialEq, PartialOrd)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
#[cfg_attr(feature = "bincode", derive(bincode::Encode, bincode::Decode))]
pub struct EnemyFullState {
    pub current_stats: EnemyStats,
    pub bonus_stats: SimpleStats,
    pub modifiers: DamageModifiers,
    pub armor_values: ResistValue,
    pub magic_values: ResistValue,
    pub steelcaps: bool,
    pub rocksolid: bool,
    pub randuin: bool,
    pub target_kind: TargetKind,
}

#[doc(hidden)]
#[cfg(feature = "engine")]
#[derive(Clone, Debug)]
pub struct DamageEvalData {
    pub abilities: StaticDamageKind<AbilityId>,
    pub items: DamageKind<ItemId>,
    pub runes: DamageKind<RuneId>,
    pub rune_stacks: RuneStacks,
    /// The dragons of the game, and their buffs that deal damage
    pub dragons: Dragons,
    pub buffs: Box<[TypeMetadata<BuffId>]>,
    /// The champion's basic attack, see [`crate::libgen::Champion::basic_attack`]
    pub basic_attack: Closure,
}

/// Stacks of each rune in [`RuneId::STACKED_IDS`]. Their formulas read
/// `ctx.stacks`, which is replaced by these values while they are evaluated, so
/// they never see the champion's stacks. Unknown stacks, as in a live game, are `0`
#[derive(Clone, Copy, Debug, Default, PartialEq, PartialOrd)]
pub struct RuneStacks(pub [f32; RuneId::L_STACKED]);

impl RuneStacks {
    pub const NONE: Self = Self([0.0; RuneId::L_STACKED]);

    /// Stacks given by the user, as rune exceptions
    #[cfg(feature = "engine")]
    pub(crate) const fn from_exceptions(exceptions: &[ValueException]) -> Self {
        let mut result = Self::NONE;
        let mut i = 0;

        while i < exceptions.len() {
            if let Some(rune_id) = exceptions[i].get_rune_id()
                && let Some(index) = rune_id.stacked_index()
            {
                result.0[index] = exceptions[i].stacks() as f32;
            }

            i += 1;
        }

        result
    }

    /// Stacks of `rune_id`, or `None` if its formula does not read them
    pub const fn get(&self, rune_id: RuneId) -> Option<f32> {
        match rune_id.stacked_index() {
            Some(index) => Some(self.0[index]),
            None => None,
        }
    }
}

#[derive(Clone, Debug, PartialEq, PartialOrd)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
#[cfg_attr(feature = "bincode", derive(bincode::Encode, bincode::BorrowDecode))]
pub struct Enemy<'a> {
    #[cfg_attr(feature = "serde", serde(borrow))]
    pub riot_id: &'a str,
    pub base_stats: SimpleStats,
    pub bonus_stats: SimpleStats,
    pub current_stats: EnemyStats,
    pub real_armor: i32,
    pub real_magic_resist: i32,
    pub level: NonZeroU8,
    pub champion_id: ChampionId,
    pub team: Team,
    pub position: Position,
}

/// Enum that defines the team of some player.
/// - `CHAOS` is converted to [`Team::Red`],
/// - `ORDER` and any other variant matches [`Team::Blue`]
#[derive(Clone, Copy, Debug, Default, Eq, Hash, Ord, PartialEq, PartialOrd)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
#[cfg_attr(feature = "bincode", derive(bincode::Encode, bincode::Decode))]
pub enum Team {
    #[default]
    Blue,
    Red,
}

impl FromStr for Team {
    type Err = &'static str;
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s {
            "ORDER" => Ok(Team::Blue),
            "CHAOS" => Ok(Team::Red),
            _ => Err("No matches when calling Team::from_str"),
        }
    }
}

#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
#[cfg_attr(feature = "bincode", derive(bincode::Encode, bincode::Decode))]
pub struct RangeDamage {
    pub minimum_damage: i32,
    pub maximum_damage: i32,
}

impl RangeDamage {
    /// Adds `damage` to the on-hit columns its attributes count in: an every-hit
    /// effect to both, any other basic attack trigger to the maximum only. See
    /// [`Attrs::onhit_min`] and [`Attrs::onhit_max`]
    pub const fn inc_attr(&mut self, attr: Attrs, damage: i32) {
        // Saturates like `helpers::round`, which rounds the damages it adds
        if attr.onhit_min() {
            self.minimum_damage = self.minimum_damage.saturating_add(damage);
        }

        if attr.onhit_max() {
            self.maximum_damage = self.maximum_damage.saturating_add(damage);
        }
    }
}

/// Holds the damage of the basic attack, critical strike damage, and onhits
#[derive(Copy, Clone, Debug, Default, Eq, Ord, PartialEq, PartialOrd)]
#[cfg_attr(feature = "serde", derive(serde::Deserialize, serde::Serialize))]
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
#[cfg_attr(feature = "bincode", derive(bincode::Decode, bincode::Encode))]
pub struct Attacks {
    /// Damage of the basic attack hit
    pub basic_attack: i32,
    /// Damage of the critical strike. For most champions, it represents a
    /// multipler of 1.75x the damage of the basic attack.
    pub critical_strike: i32,
    /// The onhit damage variant, containing the necessary information to
    /// display it as a range `{min} - {max}`
    pub onhit_damage: RangeDamage,
}

/// One column of a damage table. The user hides columns by what they are, not
/// by position, since positions shift with the champion, items and runes
#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
#[cfg_attr(feature = "bincode", derive(bincode::Encode, bincode::Decode))]
pub enum Column {
    BasicAttack,
    CriticalStrike,
    Onhit,
    /// A merged cell is the column of its first ability, see `merge_data`
    Ability(AbilityId),
    Item(ItemId),
    Rune(RuneId),
}

impl Column {
    const ATTACKS: u32 = 3;
    const NAMES: u32 = <AbilityName as strum::VariantNames>::VARIANTS.len() as u32;
    const ITEMS: u32 = Self::ATTACKS + 5 * Self::NAMES;
    const RUNES: u32 = Self::ITEMS + ItemId::COUNT as u32;

    /// Number of columns, see [`Self::index`]
    pub const COUNT: usize = Self::RUNES as usize + RuneId::COUNT;

    /// Position of this column in a [`ColumnSet`]. Positions are not stable
    /// between patches, as a new item shifts the others: never save them
    pub const fn index(self) -> u32 {
        match self {
            Self::BasicAttack => 0,
            Self::CriticalStrike => 1,
            Self::Onhit => 2,
            Self::Ability(ability_id) => {
                let (key, name) = match ability_id {
                    AbilityId::P(name) => (0, name),
                    AbilityId::Q(name) => (1, name),
                    AbilityId::W(name) => (2, name),
                    AbilityId::E(name) => (3, name),
                    AbilityId::R(name) => (4, name),
                };

                Self::ATTACKS + key * Self::NAMES + name as u32
            }
            Self::Item(item_id) => Self::ITEMS + item_id as u32,
            Self::Rune(rune_id) => Self::RUNES + rune_id as u32,
        }
    }

    /// The column at `index`, see [`Self::index`]
    pub const fn from_index(index: u32) -> Option<Self> {
        Some(match index {
            0 => Self::BasicAttack,
            1 => Self::CriticalStrike,
            2 => Self::Onhit,
            _ if index < Self::ITEMS => {
                let offset = index - Self::ATTACKS;
                let Some(name) = AbilityName::from_repr((offset % Self::NAMES) as u8) else {
                    return None;
                };

                Self::Ability(match offset / Self::NAMES {
                    0 => AbilityId::P(name),
                    1 => AbilityId::Q(name),
                    2 => AbilityId::W(name),
                    3 => AbilityId::E(name),
                    _ => AbilityId::R(name),
                })
            }
            _ if index < Self::RUNES => match ItemId::from_repr((index - Self::ITEMS) as u16) {
                Some(item_id) => Self::Item(item_id),
                None => return None,
            },
            _ if index as usize >= Self::COUNT => return None,
            _ => match RuneId::from_repr((index - Self::RUNES) as u8) {
                Some(rune_id) => Self::Rune(rune_id),
                None => return None,
            },
        })
    }
}

/// A set of [`Column`]s that does not allocate. It is saved as its columns, as a
/// `BTreeSet<Column>` would be, so a new patch reorders nothing that was saved
#[derive(Clone, Copy, Debug, Default, Eq, Hash, PartialEq)]
pub struct ColumnSet(BitSetArray<{ sizeof_bitset(Column::COUNT) }>);

impl ColumnSet {
    pub const EMPTY: Self = Self(BitSetArray::EMPTY);

    /// Whether `column` was not in the set already
    pub const fn insert(&mut self, column: Column) -> bool {
        self.0.insert_const(column.index())
    }

    pub const fn contains(&self, column: Column) -> bool {
        self.0.contains_const(column.index())
    }

    pub const fn len(&self) -> usize {
        self.0.count_const() as usize
    }

    pub const fn is_empty(&self) -> bool {
        self.0.is_empty_const()
    }

    /// The columns of the set, in the order of [`Column`]
    pub fn iter(&self) -> impl Iterator<Item = Column> + '_ {
        self.0.iter_const().filter_map(Column::from_index)
    }
}

impl FromIterator<Column> for ColumnSet {
    fn from_iter<I: IntoIterator<Item = Column>>(iter: I) -> Self {
        let mut set = Self::EMPTY;

        iter.into_iter().for_each(|column| {
            set.insert(column);
        });

        set
    }
}

#[cfg(feature = "bincode")]
impl bincode::Encode for ColumnSet {
    fn encode<E: bincode::enc::Encoder>(
        &self,
        encoder: &mut E,
    ) -> Result<(), bincode::error::EncodeError> {
        (self.len() as u64).encode(encoder)?;

        self.iter().try_for_each(|column| column.encode(encoder))
    }
}

#[cfg(feature = "bincode")]
impl<Context> bincode::Decode<Context> for ColumnSet {
    fn decode<D: bincode::de::Decoder<Context = Context>>(
        decoder: &mut D,
    ) -> Result<Self, bincode::error::DecodeError> {
        let len = u64::decode(decoder)?;
        let mut set = Self::EMPTY;

        for _ in 0..len {
            set.insert(Column::decode(decoder)?);
        }

        Ok(set)
    }
}

#[cfg(feature = "bincode")]
bincode::impl_borrow_decode!(ColumnSet);

/// Which columns of a damage table are shown: the ones the user hid are not,
/// and neither are the ones that can't happen. A critical strike can't happen
/// at `0%` crit chance, a regular basic attack can't at (nearly) `100%`, and an
/// ability can't at level `0`
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct ColumnFilter {
    /// Critical strike chance in `0..100`, see `RiotChampionStats::base100`. `None`
    /// when it is not known, which shows both attacks
    pub crit_chance: Option<f32>,
    /// `None` when they are not known, which shows every ability
    pub ability_levels: Option<AbilityLevels>,
    /// Columns the user hid
    pub hidden: ColumnSet,
}

impl ColumnFilter {
    /// From this chance on, a regular basic attack is treated as impossible
    pub const CERTAIN_CRIT_CHANCE: f32 = 99.0;

    pub const fn new(crit_chance: f32, ability_levels: AbilityLevels) -> Self {
        Self {
            crit_chance: Some(crit_chance),
            ability_levels: Some(ability_levels),
            hidden: ColumnSet::EMPTY,
        }
    }

    pub const fn with_hidden(mut self, hidden: ColumnSet) -> Self {
        self.hidden = hidden;
        self
    }

    /// Whether `column` can happen, regardless of what the user hid
    pub(crate) const fn can_happen(&self, column: Column) -> bool {
        match (column, self.crit_chance, self.ability_levels) {
            (Column::BasicAttack, Some(crit_chance), _) => crit_chance < Self::CERTAIN_CRIT_CHANCE,
            (Column::CriticalStrike, Some(crit_chance), _) => crit_chance > 0.0,
            (Column::Ability(ability_id), _, Some(levels)) => match ability_id {
                AbilityId::P(_) => true,
                AbilityId::Q(_) => levels.q > 0,
                AbilityId::W(_) => levels.w > 0,
                AbilityId::E(_) => levels.e > 0,
                AbilityId::R(_) => levels.r > 0,
            },
            _ => true,
        }
    }

    pub const fn shows(&self, column: Column) -> bool {
        self.can_happen(column) && !self.hidden.contains(column)
    }
}

/// Struct that holds the values that can reduce the enemie's armor or
/// magic resistence benefits
#[derive(Copy, Clone, Debug, Default, PartialEq, PartialOrd)]
#[cfg_attr(feature = "serde", derive(serde::Deserialize, serde::Serialize))]
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
#[cfg_attr(feature = "bincode", derive(bincode::Decode, bincode::Encode))]
pub struct ResistShred {
    pub armor_penetration_flat: f32,
    pub armor_penetration_percent: f32,
    pub magic_penetration_flat: f32,
    pub magic_penetration_percent: f32,
}

impl ResistShred {
    /// Creates a [`ResistShred`] struct from the current player stats. This API
    /// uses percent penetration as a value in range `[0.0, 100.0]`. Values over
    /// `100.0` will be clamped
    pub const fn new(stats: &PlayerStats) -> Self {
        let PlayerStats {
            armor_penetration_flat,
            armor_penetration_percent,
            magic_penetration_flat,
            magic_penetration_percent,
            ..
        } = *stats;

        Self {
            armor_penetration_flat,
            armor_penetration_percent: armor_penetration_percent.clamp(0.0, 100.0),
            magic_penetration_flat,
            magic_penetration_percent: magic_penetration_percent.clamp(0.0, 100.0),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, PartialOrd, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
#[cfg_attr(feature = "bincode", derive(bincode::Encode, bincode::Decode))]
pub struct DamageLayout {
    pub abilities: u16,
    pub items: u16,
    pub runes: u16,
    /// Buffs of dragons, see [`BuffId`]
    pub buffs: u16,
    /// Steps of the expanded combo, see [`ComboRow`]. Rows have no combo columns
    /// when it is `0`
    pub combo: u16,
}

impl DamageLayout {
    /// Basic attack, crit damage, onhit minimum and maximum variants
    pub const ATTACKS: usize = 4;

    /// `extra_pair` reserves the simulated purchase pair (old siml_item rows)
    #[cfg(feature = "engine")]
    pub const fn new(data: &DamageEvalData, extra_pair: bool) -> Self {
        Self {
            abilities: data.abilities.closures.len() as _,
            items: (data.items.closures.len() + if extra_pair { 2 } else { 0 }) as _,
            runes: data.runes.closures.len() as _,
            buffs: data.buffs.len() as _,
            combo: 0,
        }
    }

    /// Same layout with `steps` combo steps
    pub const fn with_combo(self, steps: usize) -> Self {
        Self {
            combo: steps as _,
            ..self
        }
    }

    /// Columns of the combo: one per step, then the total, the final health and
    /// the killing step. None without a combo
    pub(crate) const fn combo_columns(&self) -> usize {
        match self.combo {
            0 => 0,
            steps => steps as usize + ComboRow::SUMMARY,
        }
    }

    pub const fn stride(&self) -> usize {
        Self::ATTACKS
            + self.abilities as usize
            + self.items as usize
            + self.runes as usize
            + self.buffs as usize
            + self.combo_columns()
    }
}

#[derive(Clone, Debug, PartialEq, PartialOrd)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
#[cfg_attr(feature = "bincode", derive(bincode::Encode, bincode::Decode))]
pub struct DamageTable {
    pub(crate) layout: DamageLayout,

    /// Size is rows * stride, row-major ordered
    pub(crate) values: Box<[i32]>,

    /// Each target has one row per attacker state, so row `r` is evaluated by
    /// `attackers[r % attackers.len()]` against `targets[r / attackers.len()]`.
    /// A purchase only changes the attacker's part of the [`Ctx`], so storing
    /// each part once keeps every value that differs between rows
    pub(crate) attackers: Box<[CtxAttacker]>,
    pub(crate) targets: Box<[CtxTarget]>,
    /// The modifiers are split the same way: those of each attacker state, and
    /// those of each row, which depend on both parts. See [`DamageTable::modifiers`]
    pub(crate) attacker_modifiers: Box<[AttackerModifiers]>,
    pub(crate) row_modifiers: Box<[RowModifiers]>,
}

/// View type over the `damages` each holds. One single allocation
/// and what consumers used to get from `&Damages`
#[derive(Clone, Copy, Debug, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize))]
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
pub struct Damages<'a> {
    pub attacks: Attacks,
    pub abilities: &'a [i32],
    pub items: &'a [i32],
    pub runes: &'a [i32],
    /// One value for each buff of dragons, see [`BuffId`]
    pub buffs: &'a [i32],
    pub ctx: Ctx,
}

/// Write view used while filling a row
#[doc(hidden)]
pub struct DamagesMut<'a> {
    pub attacks: &'a mut [i32; 4],
    pub abilities: &'a mut [i32],
    pub items: &'a mut [i32],
    pub runes: &'a mut [i32],
    pub buffs: &'a mut [i32],
    /// Combo columns, see [`ComboRow`]. Empty without a combo
    pub combo: &'a mut [i32],
}

impl DamagesMut<'_> {
    /// Same semantics as `RangeDamage::inc_attr`, applied to the stored onhit pair
    #[cfg(feature = "engine")]
    pub(crate) const fn inc_onhit(&mut self, attr: Attrs, damage: i32) {
        // Indexes 2 and 3 are constants reserved for onhit damage
        let mut onhit = RangeDamage {
            minimum_damage: self.attacks[2],
            maximum_damage: self.attacks[3],
        };

        onhit.inc_attr(attr, damage);

        self.attacks[2] = onhit.minimum_damage;
        self.attacks[3] = onhit.maximum_damage;
    }
}

impl Damages<'_> {
    pub const fn sum(&self) -> i32 {
        const fn sum_slice(slice: &[i32]) -> i32 {
            let mut count = 0;
            let mut i = 0;

            while i < slice.len() {
                count += slice[i];
                i += 1;
            }

            count
        }

        self.attacks.onhit_damage.minimum_damage
            + self.attacks.onhit_damage.maximum_damage
            + sum_slice(self.abilities)
            + sum_slice(self.items)
            + sum_slice(self.runes)
            + sum_slice(self.buffs)
    }
}

/// Wrapper around the type [`u32`], whose first [`Self::DISC_BITS`] are used to
/// identify the enum type of the current value, which is either [`ItemId`] or [`RuneId`],
/// and the remaining [`Self::VAL_BITS`] are used to store the actual number of stacks held.
///
/// Some items increase damage by stacks that the calculator can't know, so they count as
/// none until given:
///
/// | Exception | Each stack |
/// |---|---|
/// | [`ItemId::GuinsoosRageblade`] | 8% attack speed if the stats are inferred, up to 4 stacks. A combo adds its own |
/// | [`ItemId::Riftmaker`] | A second in combat: 2% more damage, up to 8% |
/// | [`ItemId::SpearOfShojin`] | 3% more ability damage, up to 12%. A combo adds its own |
///
/// Effects that depend on a condition read the stacks as a boolean: any value but zero
/// means that it is active, since the start of the combo if there is one.
///
/// | Exception | While active |
/// |---|---|
/// | [`ItemId::AbyssalMask`] | 12% more magic damage to champions |
/// | [`ItemId::Bloodsong`] | 8% more damage to champions, 5% if ranged |
/// | [`ItemId::HauntingGuise`] | 6% more damage |
/// | [`ItemId::HorizonFocus`] | 10% more damage to champions |
/// | [`ItemId::ImmortalPath`] | 4% more damage |
/// | [`ItemId::ImperialMandate`] | 7% more damage to champions |
/// | [`ItemId::LiandrysTorment`] | 6% more damage |
/// | [`ItemId::Terminus`] | 30% penetration, only if the stats are inferred |
/// | [`RuneId::PressTheAttack`] | 8% more damage to champions |
#[derive(Copy, Clone, Debug, Default, Eq, Ord, PartialEq, PartialOrd)]
#[cfg_attr(feature = "serde", derive(serde::Deserialize, serde::Serialize))]
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
#[cfg_attr(feature = "bincode", derive(bincode::Decode, bincode::Encode))]
#[repr(transparent)]
pub struct ValueException(u32);

impl ValueException {
    pub const DISC_BITS: u32 = Self::find_disc_bits(ItemId::COUNT as u32, RuneId::COUNT as u32);
    pub const VAL_BITS: u32 = 32 - Self::DISC_BITS;
    pub const VAL_MASK: u32 = (1u32 << Self::VAL_BITS) - 1;
    pub const DISC_MASK: u32 = !Self::VAL_MASK;
    pub const DISC_LOW_MASK: u32 = (1u32 << Self::DISC_BITS) - 1;

    /// Returns a u32 with the number of leading zeros of the maximum between `a` and `b`
    const fn find_disc_bits(a: u32, b: u32) -> u32 {
        u32::BITS - if a > b { a } else { b }.leading_zeros()
    }

    /// Returns how many stacks are stored. Note that it returns an [`u32`] but whose
    /// maximum value is [`Self::VAL_MASK`]
    pub const fn stacks(&self) -> u32 {
        self.0 & Self::VAL_MASK
    }

    /// Returns an [`u16`], which is large enough to represent both [`ItemId`] and [`RuneId`]
    /// enums. This value is taken from the first [`Self::DISC_BITS`] bits
    const fn enum_id(&self) -> u16 {
        ((self.0 >> Self::VAL_BITS) & ((1u32 << Self::DISC_BITS) - 1)) as u16
    }

    /// Returns if the current value is a [`RuneId`]
    pub const fn get_rune_id(&self) -> Option<RuneId> {
        RuneId::from_repr(self.enum_id() as _)
    }

    /// Returns if the current value is an [`ItemId`]
    pub const fn get_item_id(&self) -> Option<ItemId> {
        ItemId::from_repr(self.enum_id() as _)
    }

    /// Stacks that `exceptions` hold for `item_id`, zero if it isn't there
    #[cfg(feature = "engine")]
    pub(crate) const fn stacks_of(exceptions: &[Self], item_id: ItemId) -> u32 {
        let mut i = 0;

        while i < exceptions.len() {
            let exception = exceptions[i];

            if exception.enum_id() == item_id as u16 {
                return exception.stacks();
            }

            i += 1;
        }

        0
    }

    /// Multiplier of the total stats from [`ItemId::Dragonheart`] and
    /// [`ItemId::DemonKingsCrown`], applied once every other stat is added
    #[cfg(feature = "engine")]
    pub(crate) const fn total_stats_modifier(exceptions: &[Self]) -> f32 {
        let mut modifier = 1.0;
        let mut i = 0;

        while i < exceptions.len() {
            let stacks = exceptions[i].stacks() as f32;

            match exceptions[i].get_item_id() {
                // Unbounded, although the game caps it at 7 souls
                Some(ItemId::Dragonheart) => {
                    core::hint::cold_path();

                    modifier *= 1.0 + items::dragonheart::INNER_FLAME_STATS_PER_SOUL * stacks
                }
                // Its bonus depends on the rounds won and lost, so the stacks
                // are the percentage itself
                Some(ItemId::DemonKingsCrown) => {
                    core::hint::cold_path();

                    modifier *= 1.0 + 0.01 * stacks
                }
                _ => {}
            }

            i += 1;
        }

        modifier
    }

    /// If the value to be stored is greater than [`Self::VAL_MASK`],
    /// the value is truncated
    const fn truncate_value(v: u32) -> u32 {
        v & Self::VAL_MASK
    }

    /// Creates a new instance of [`Self`] from a [`RuneId`] and a number of stacks
    pub const fn pack_rune_id(r: RuneId, v: u32) -> Self {
        let disc = (r as u32) & Self::DISC_LOW_MASK;
        Self((disc << Self::VAL_BITS) | Self::truncate_value(v))
    }

    /// Creates a new instance of [`Self`] from an [`ItemId`] and a number of stacks
    pub const fn pack_item_id(i: ItemId, v: u32) -> Self {
        let disc = (i as u32) & Self::DISC_LOW_MASK;
        Self((disc << Self::VAL_BITS) | Self::truncate_value(v))
    }

    pub const fn pack_runes<const N: usize>(runes: &[(RuneId, u32); N]) -> [Self; N] {
        let mut result: [Self; N] = unsafe { core::mem::zeroed() };
        let mut i = 0;

        while i < N {
            let (rune_id, v) = runes[i];
            result[i] = Self::pack_rune_id(rune_id, v);
            i += 1;
        }

        result
    }
}

#[derive(Copy, Clone, Debug, Default, PartialEq, PartialOrd)]
#[cfg_attr(feature = "serde", derive(serde::Serialize))]
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
#[cfg_attr(feature = "bincode", derive(bincode::Encode))]
pub struct InputGame<'a> {
    pub active_player: InputActivePlayer<'a>,
    pub enemy_players: &'a [InputMinData<'a, EnemyStats>],
    pub dragons: Dragons,
    /// Selects the damage modifiers and the stats granted by the map.
    /// [`GameMap::Unknown`] behaves as [`GameMap::SummonersRift`]
    pub game_map: GameMap,
    /// Steps of the combo evaluated on every row, before expansion. May be empty.
    /// [`crate::calculator::calculator`] drops a combo it rejects, see
    /// [`crate::calculator::calculator_with_combo`]
    pub combo: &'a [ComboStep],
    /// Evaluates every [`crate::Monster`] too, in rows after those of the enemies
    pub monsters: bool,
}

#[derive(Copy, Clone, Debug, Default, PartialEq, PartialOrd)]
#[cfg_attr(feature = "serde", derive(serde::Serialize))]
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
#[cfg_attr(feature = "bincode", derive(bincode::Encode))]
pub struct InputActivePlayer<'a> {
    pub runes: &'a [RuneId],
    pub rune_exceptions: &'a [ValueException],
    pub abilities: AbilityLevels,
    pub data: InputMinData<'a, PlayerStats>,
    /// Current health used when the stats are inferred, clamped to the inferred
    /// maximum health. Zero or less means full health. Supplied stats carry
    /// their own current health
    pub current_health: f32,
    /// The player has the Hand of Baron: the game time in seconds at which Baron Nashor
    /// was killed, by which its stats grow. Only read when the stats are inferred, as
    /// supplied ones already have it
    pub hand_of_baron: Option<u16>,
    /// Void Grubs the player's team killed. They burn turrets, see
    /// [`OutputGame::tower_burn`]
    pub void_grubs: u8,
}

#[derive(Copy, Clone, Debug, PartialEq, PartialOrd)]
#[cfg_attr(feature = "serde", derive(serde::Serialize))]
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
#[cfg_attr(feature = "bincode", derive(bincode::Encode))]
pub struct InputMinData<'a, T> {
    pub stats: Option<T>,
    pub items: &'a [ItemId],
    pub item_exceptions: &'a [ValueException],
    pub stacks: u32,
    pub level: NonZeroU8,
    pub champion_id: ChampionId,
    pub is_mega_gnar: bool,
}

/// Returned data by the function [`crate::calculator::calculator`]
#[derive(Copy, Clone, Debug, PartialEq, PartialOrd)]
#[cfg_attr(feature = "serde", derive(serde::Deserialize, serde::Serialize))]
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
#[cfg_attr(feature = "bincode", derive(bincode::Decode, bincode::Encode))]
pub struct OutputEnemy {
    pub base_stats: SimpleStats,
    pub bonus_stats: SimpleStats,
    pub current_stats: EnemyStats,
    pub real_armor: i32,
    pub real_magic_resist: i32,
    pub champion_id: ChampionId,
    pub level: NonZeroU8,
}

/// Holds values that will be multiplied by all damages, depending on their
/// damage types, defined by the metadata [`crate::DamageType`]. Note
/// that the value `1.0` means no modifiers, and `global_mod` is applied regardless
/// of the damage type provided
#[derive(Copy, Clone, Debug, PartialEq, PartialOrd)]
#[cfg_attr(feature = "serde", derive(serde::Deserialize, serde::Serialize))]
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
#[cfg_attr(feature = "bincode", derive(bincode::Decode, bincode::Encode))]
pub struct DamageModifiers {
    pub adaptive_type: AdaptiveType,
    pub physical_mod: f32,
    pub magic_mod: f32,
    pub true_mod: f32,
    pub global_mod: f32,
}

impl DamageModifiers {
    /// Per-type multipliers that [`Ctx`] carries, see [`DamageMultipliers`]
    pub const fn multipliers(&self) -> DamageMultipliers {
        DamageMultipliers {
            physical: self.physical_mod,
            magic: self.magic_mod,
            true_damage: self.true_mod,
        }
    }

    pub const fn modifier(&self, damage_type: DamageType) -> f32 {
        self.global_mod
            * match damage_type {
                DamageType::Physical => self.physical_mod,
                DamageType::Magic => self.magic_mod,
                DamageType::True => self.true_mod,
                DamageType::Adaptive => match self.adaptive_type {
                    AdaptiveType::Physical => self.physical_mod,
                    AdaptiveType::Magic => self.magic_mod,
                },
                _ => 1.0,
            }
    }
}

#[derive(Copy, Clone, Debug, PartialEq, PartialOrd)]
#[cfg_attr(feature = "serde", derive(serde::Deserialize, serde::Serialize))]
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
#[cfg_attr(feature = "bincode", derive(bincode::Decode, bincode::Encode))]
pub struct Modifiers {
    pub damages: DamageModifiers,
    pub abilities: AbilityModifiers,
}

impl Modifiers {
    pub const fn new(ctx: &Ctx, adaptive_type: AdaptiveType) -> Self {
        Self {
            damages: DamageModifiers {
                adaptive_type,
                physical_mod: ctx.physical_resist(),
                magic_mod: ctx.magic_resist(),
                true_mod: 1.0,
                global_mod: 1.0,
            },
            ..Self::default()
        }
    }

    /// Joins what [`Self::attacker`] and [`Self::row`] took apart
    pub(crate) const fn join(attacker: AttackerModifiers, row: RowModifiers) -> Self {
        let AttackerModifiers {
            adaptive_type,
            abilities,
        } = attacker;
        let RowModifiers {
            multipliers,
            global_mod,
        } = row;

        Self {
            damages: DamageModifiers {
                adaptive_type,
                physical_mod: multipliers.physical,
                magic_mod: multipliers.magic,
                true_mod: multipliers.true_damage,
                global_mod,
            },
            abilities,
        }
    }

    /// The part that is the same against every target
    pub const fn attacker(&self) -> AttackerModifiers {
        AttackerModifiers {
            adaptive_type: self.damages.adaptive_type,
            abilities: self.abilities,
        }
    }

    /// The part that changes with the target
    pub const fn row(&self) -> RowModifiers {
        RowModifiers {
            multipliers: self.damages.multipliers(),
            global_mod: self.damages.global_mod,
        }
    }
}

/// The part of [`Modifiers`] that is the same against every target, which a
/// [`DamageTable`] stores once per attacker state
#[derive(Copy, Clone, Debug, PartialEq, PartialOrd)]
#[cfg_attr(feature = "serde", derive(serde::Deserialize, serde::Serialize))]
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
#[cfg_attr(feature = "bincode", derive(bincode::Decode, bincode::Encode))]
pub struct AttackerModifiers {
    pub adaptive_type: AdaptiveType,
    pub abilities: AbilityModifiers,
}

/// The part of [`Modifiers`] that changes with the target, which a [`DamageTable`]
/// stores for each row
#[derive(Copy, Clone, Debug, PartialEq, PartialOrd)]
#[cfg_attr(feature = "serde", derive(serde::Deserialize, serde::Serialize))]
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
#[cfg_attr(feature = "bincode", derive(bincode::Decode, bincode::Encode))]
pub struct RowModifiers {
    pub multipliers: DamageMultipliers,
    pub global_mod: f32,
}

/// Holds float values that will be multiplied by the damages of each ability
/// depending on their letters, which can be obtained through the method
/// [`AbilityId::as_char`] with simple branching. Values of `1.0` mean no modifiers.
/// Also, [`Key`] can also be used to identify it
#[derive(Copy, Clone, Debug, PartialEq, PartialOrd)]
#[cfg_attr(feature = "serde", derive(serde::Deserialize, serde::Serialize))]
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
#[cfg_attr(feature = "bincode", derive(bincode::Decode, bincode::Encode))]
pub struct AbilityModifiers {
    pub q: f32,
    pub w: f32,
    pub e: f32,
    pub r: f32,
}

impl AbilityModifiers {
    /// Increases the damage of every ability, by a ratio such as `1.12`
    pub(crate) const fn amplify(&mut self, ratio: f32) {
        self.q *= ratio;
        self.w *= ratio;
        self.e *= ratio;
        self.r *= ratio;
    }

    pub const fn modifier(&self, ability_id: AbilityId) -> f32 {
        match ability_id {
            AbilityId::Q(_) => self.q,
            AbilityId::W(_) => self.w,
            AbilityId::E(_) => self.e,
            AbilityId::R(_) => self.r,
            _ => 1.0,
        }
    }
}

#[derive(Copy, Clone, Debug, PartialEq, PartialOrd)]
#[cfg_attr(feature = "serde", derive(serde::Deserialize, serde::Serialize))]
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
#[cfg_attr(feature = "bincode", derive(bincode::Decode, bincode::Encode))]
pub struct OutputCurrentPlayer {
    pub current_stats: PlayerStats,
    pub base_stats: BasicStats,
    pub bonus_stats: BasicStats,
    pub adaptive_type: AdaptiveType,
    pub champion_id: ChampionId,
    pub level: NonZeroU8,
}

impl OutputCurrentPlayer {
    /// Damage type of this player's basic attacks against turrets, see
    /// [`formulas::tower_damage_type`]
    pub const fn tower_damage_type(&self) -> AdaptiveType {
        formulas::tower_damage_type(
            self.bonus_stats.attack_damage,
            self.current_stats.ability_power,
            self.adaptive_type,
        )
    }
}

#[derive(Clone, Debug, PartialEq, PartialOrd)]
#[cfg_attr(feature = "serde", derive(serde::Deserialize, serde::Serialize))]
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
#[cfg_attr(feature = "bincode", derive(bincode::Decode, bincode::Encode))]
pub struct OutputGame {
    /// A row per enemy, then a row per monster if [`InputGame::monsters`]. With a
    /// combo, each row also holds its results, see [`DamageTable::combo`]
    pub damages: DamageTable,
    pub current_player: OutputCurrentPlayer,
    pub enemies: Box<[OutputEnemy]>,
    pub tower_damages: [i32; L_TWRD],
    /// True damage of the whole burn that the Touch of the Void adds to an attack
    /// against a turret. Attacks refresh it, so those of a sequence don't add up
    pub tower_burn: i32,
    pub items_meta: Box<[TypeMetadata<ItemId>]>,
    pub runes_meta: Box<[TypeMetadata<RuneId>]>,
    /// Buffs of dragons that deal damage, in the order of [`Damages::buffs`]
    pub buffs_meta: Box<[TypeMetadata<BuffId>]>,
    /// Steps of the combo after [`crate::combo::ComboSource::expand`], labels of
    /// the columns of [`DamageTable::combo`]. Empty without a combo
    pub combo: Box<[ComboStep]>,
}

impl OutputGame {
    /// Level of every monster, from the levels of all champions as the calculator uses
    pub fn monster_level(&self) -> u8 {
        crate::Monster::level(
            core::iter::once(self.current_player.level.get())
                .chain(self.enemies.iter().map(|enemy| enemy.level.get())),
        )
    }

    /// Row of the monster `m` in [`Self::damages`]. `None` past the last monster, or
    /// if they weren't asked for, see [`InputGame::monsters`]
    fn monster_row(&self, m: usize) -> Option<usize> {
        let r = self.enemies.len() + m;
        (r < self.damages.rows()).then_some(r)
    }

    /// Rows of the monsters, none if they weren't asked for
    pub fn monster_rows(&self) -> impl Iterator<Item = Damages<'_>> + '_ {
        (self.enemies.len()..self.damages.rows()).map(|r| self.damages.row(r))
    }

    /// The monsters whose damages are all the same, see [`DamageTable::monster_groups`].
    /// Empty if they weren't asked for
    pub fn monster_groups(&self) -> ::alloc::vec::Vec<MonsterGroup> {
        self.damages.monster_groups(self.enemies.len())
    }

    pub fn enemy_rows(&self) -> impl Iterator<Item = Damages<'_>> + '_ {
        (0..self.enemies.len()).map(|e| self.damages.row(e))
    }

    /// Damages against the monster `m`, a [`crate::Monster`] as its number. `None` if
    /// the monsters weren't asked for, see [`InputGame::monsters`]
    pub fn monster_damages(&self, m: usize) -> Option<Damages<'_>> {
        self.monster_row(m).map(|r| self.damages.row(r))
    }

    pub fn enemy_damages(&self, e: usize) -> Damages<'_> {
        self.damages.row(e)
    }
}

#[derive(Copy, Clone, Debug, Default, PartialEq, PartialOrd)]
#[cfg_attr(feature = "serde", derive(serde::Deserialize, serde::Serialize))]
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
#[cfg_attr(feature = "bincode", derive(bincode::Decode, bincode::Encode))]
pub struct EnemyStats {
    pub armor: f32,
    pub current_health: f32,
    pub magic_resist: f32,
    pub max_health: f32,
}

#[derive(Copy, Clone, Debug, PartialEq, PartialOrd)]
#[cfg_attr(feature = "serde", derive(serde::Deserialize, serde::Serialize))]
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
#[cfg_attr(feature = "bincode", derive(bincode::Decode, bincode::Encode))]
pub struct SimpleStats {
    pub armor: f32,
    pub max_health: f32,
    pub magic_resist: f32,
}

#[derive(Copy, Clone, Debug, PartialEq, PartialOrd)]
#[cfg_attr(feature = "serde", derive(serde::Deserialize, serde::Serialize))]
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
#[cfg_attr(feature = "bincode", derive(bincode::Decode, bincode::Encode))]
pub struct BasicStats {
    pub armor: f32,
    pub attack_damage: f32,
    pub attack_speed: f32,
    pub magic_resist: f32,
    pub max_health: f32,
    pub max_mana: f32,
}

/// The stats of a player as the engine reads them: critical strike chance and
/// percent penetration in `0..100`. The game client reports them as
/// [`crate::riot::RiotChampionStats`]
#[derive(Copy, Clone, Debug, PartialEq, PartialOrd)]
#[cfg_attr(feature = "serde", derive(serde::Deserialize, serde::Serialize))]
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
#[cfg_attr(feature = "bincode", derive(bincode::Decode, bincode::Encode))]
pub struct PlayerStats {
    pub ability_power: f32,
    pub armor: f32,
    pub armor_penetration_flat: f32,
    pub armor_penetration_percent: f32,
    pub attack_damage: f32,
    pub attack_speed: f32,
    pub crit_chance: f32,
    pub crit_damage: f32,
    pub current_health: f32,
    pub magic_penetration_flat: f32,
    pub magic_penetration_percent: f32,
    pub magic_resist: f32,
    pub max_health: f32,
    pub max_mana: f32,
    pub current_mana: f32,
    /// Total movement speed, after the soft caps, as the game shows it
    pub move_speed: f32,
    /// In `0..100`. Read, not used by the engine yet
    #[cfg_attr(feature = "serde", serde(default))]
    pub life_steal: f32,
    /// In `0..100`. Read, not used by the engine yet
    #[cfg_attr(feature = "serde", serde(default))]
    pub omnivamp: f32,
    /// In `0..100`. Read, not used by the engine yet
    #[cfg_attr(feature = "serde", serde(default))]
    pub heal_shield_power: f32,
}

macro_rules! impl_default {
    ($ty:ty, $init:literal, $typedef:ty) => {
        impl $ty {
            pub const fn default() -> Self {
                const {
                    unsafe {
                        core::mem::transmute(
                            [$init as $typedef; size_of::<$ty>() / size_of::<$typedef>()],
                        )
                    }
                }
            }
        }

        impl Default for $ty {
            fn default() -> Self {
                const { <$ty>::default() }
            }
        }
    };
}

impl_default!(PlayerStats, 0, f32);
impl_default!(BasicStats, 0, f32);
impl_default!(SimpleStats, 0, f32);
impl_default!(DamageModifiers, 1, f32);
impl_default!(AbilityModifiers, 1, f32);
impl_default!(Modifiers, 1, f32);
impl_default!(RangeDamage, 0, i32);

impl<T> Default for InputMinData<'_, T> {
    fn default() -> Self {
        const {
            Self {
                stats: None,
                items: &[],
                item_exceptions: &[],
                stacks: 0,
                level: NonZeroU8::MIN,
                champion_id: ChampionId::default(),
                is_mega_gnar: false,
            }
        }
    }
}

impl Default for EnemyState<'_> {
    fn default() -> Self {
        const {
            Self {
                current_stats: None,
                base_stats: SimpleStats::default(),
                items: &[],
                stacks: 0,
                champion_id: ChampionId::default(),
                earth_dragons: 0,
                level: NonZeroU8::MIN,
                item_exceptions: &[],
                game_map: GameMap::Unknown,
                target_kind: TargetKind::Champion,
            }
        }
    }
}
