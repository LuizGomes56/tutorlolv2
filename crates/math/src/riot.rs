//! This module only have structs related to Riot's port 2999 endpoint,
//! which can be used to deserialize the JSON data to this library's
//! own data types
use crate::{ChampionId, model::*};
use alloc::boxed::Box;
use core::num::NonZeroU8;

#[cfg(feature = "engine")]
use crate::realtime::RealtimeError;

/// One of `Q`, `W`, `E` and `R`. Fields other than `ability_level` are
/// localized texts and internal keys, as the game client sends them
#[derive(Clone, Copy, Debug, Default, Eq, Hash, Ord, PartialEq, PartialOrd)]
#[cfg_attr(
    feature = "serde",
    derive(serde::Deserialize, serde::Serialize),
    serde(rename_all = "camelCase", default)
)]
#[cfg_attr(feature = "bincode", derive(bincode::Encode, bincode::BorrowDecode))]
pub struct RiotAbility<'a> {
    pub ability_level: u8,
    #[cfg_attr(feature = "serde", serde(borrow))]
    pub display_name: &'a str,
    #[cfg_attr(feature = "serde", serde(borrow))]
    pub id: &'a str,
    #[cfg_attr(feature = "serde", serde(borrow))]
    pub raw_description: &'a str,
    #[cfg_attr(feature = "serde", serde(borrow))]
    pub raw_display_name: &'a str,
}

/// The passive, which has no level
#[derive(Clone, Copy, Debug, Default, Eq, Hash, Ord, PartialEq, PartialOrd)]
#[cfg_attr(
    feature = "serde",
    derive(serde::Deserialize, serde::Serialize),
    serde(rename_all = "camelCase", default)
)]
#[cfg_attr(feature = "bincode", derive(bincode::Encode, bincode::BorrowDecode))]
pub struct RiotPassive<'a> {
    #[cfg_attr(feature = "serde", serde(borrow))]
    pub display_name: &'a str,
    #[cfg_attr(feature = "serde", serde(borrow))]
    pub id: &'a str,
    #[cfg_attr(feature = "serde", serde(borrow))]
    pub raw_description: &'a str,
    #[cfg_attr(feature = "serde", serde(borrow))]
    pub raw_display_name: &'a str,
}

#[derive(Clone, Copy, Debug, Default, Eq, Hash, Ord, PartialEq, PartialOrd)]
#[cfg_attr(feature = "serde", derive(serde::Deserialize, serde::Serialize))]
#[cfg_attr(feature = "bincode", derive(bincode::Encode, bincode::BorrowDecode))]
pub struct RiotAbilities<'a> {
    #[cfg_attr(feature = "serde", serde(borrow, default, rename = "Passive"))]
    pub passive: RiotPassive<'a>,
    #[cfg_attr(feature = "serde", serde(borrow, rename = "Q"))]
    pub q: RiotAbility<'a>,
    #[cfg_attr(feature = "serde", serde(borrow, rename = "W"))]
    pub w: RiotAbility<'a>,
    #[cfg_attr(feature = "serde", serde(borrow, rename = "E"))]
    pub e: RiotAbility<'a>,
    #[cfg_attr(feature = "serde", serde(borrow, rename = "R"))]
    pub r: RiotAbility<'a>,
}

impl RiotAbilities<'_> {
    /// Returns a struct [`AbilityLevels`] which contains
    /// the levels of `Q`, `W`, `E` and `R` as bytes.
    /// Most champions have their ability levels variying from
    /// 0 to 5, while others may have 6 levels. Note that this
    /// library doesn't panic if the input level is invalid, it
    /// will keep with calculations while the input satisfies the
    /// bounds of type [`u8`]
    pub const fn ability_levels(&self) -> AbilityLevels {
        AbilityLevels {
            q: self.q.ability_level,
            w: self.w.ability_level,
            e: self.e.ability_level,
            r: self.r.ability_level,
        }
    }
}

/// A rune or rune tree. Field `id` is the rune identifier in Riot's API,
/// which has to be translated to enum [`crate::RuneId`],
/// using the function [`crate::RuneId::from_riot_id`]
#[derive(Clone, Copy, Debug, Default, Eq, Hash, Ord, PartialEq, PartialOrd)]
#[cfg_attr(
    feature = "serde",
    derive(serde::Deserialize, serde::Serialize),
    serde(rename_all = "camelCase", default)
)]
#[cfg_attr(feature = "bincode", derive(bincode::Encode, bincode::BorrowDecode))]
pub struct RiotRune<'a> {
    #[cfg_attr(feature = "serde", serde(borrow))]
    pub display_name: &'a str,
    pub id: u32,
    #[cfg_attr(feature = "serde", serde(borrow))]
    pub raw_description: &'a str,
    #[cfg_attr(feature = "serde", serde(borrow))]
    pub raw_display_name: &'a str,
}

/// A stat shard, such as attack speed
#[derive(Clone, Copy, Debug, Default, Eq, Hash, Ord, PartialEq, PartialOrd)]
#[cfg_attr(
    feature = "serde",
    derive(serde::Deserialize, serde::Serialize),
    serde(rename_all = "camelCase", default)
)]
#[cfg_attr(feature = "bincode", derive(bincode::Encode, bincode::BorrowDecode))]
pub struct RiotStatRune<'a> {
    pub id: u32,
    #[cfg_attr(feature = "serde", serde(borrow))]
    pub raw_description: &'a str,
}

/// The runes of the active player. Every field might be undefined
/// in gamemodes that doesn't allow champions to use runes, such
/// as Arena, defined at [`crate::GameMap::Arena`]
#[derive(Clone, Debug, Default, Eq, Hash, Ord, PartialEq, PartialOrd)]
#[cfg_attr(
    feature = "serde",
    derive(serde::Deserialize, serde::Serialize),
    serde(rename_all = "camelCase", default)
)]
#[cfg_attr(feature = "bincode", derive(bincode::Encode, bincode::BorrowDecode))]
pub struct RiotFullRunes<'a> {
    #[cfg_attr(feature = "serde", serde(borrow))]
    pub general_runes: Option<Box<[RiotRune<'a>]>>,
    #[cfg_attr(feature = "serde", serde(borrow))]
    pub keystone: Option<RiotRune<'a>>,
    #[cfg_attr(feature = "serde", serde(borrow))]
    pub primary_rune_tree: Option<RiotRune<'a>>,
    #[cfg_attr(feature = "serde", serde(borrow))]
    pub secondary_rune_tree: Option<RiotRune<'a>>,
    #[cfg_attr(feature = "serde", serde(borrow))]
    pub stat_runes: Option<Box<[RiotStatRune<'a>]>>,
}

/// The runes the game shows for every player
#[derive(Clone, Copy, Debug, Default, Eq, Hash, Ord, PartialEq, PartialOrd)]
#[cfg_attr(
    feature = "serde",
    derive(serde::Deserialize, serde::Serialize),
    serde(rename_all = "camelCase", default)
)]
#[cfg_attr(feature = "bincode", derive(bincode::Encode, bincode::BorrowDecode))]
pub struct RiotPlayerRunes<'a> {
    #[cfg_attr(feature = "serde", serde(borrow))]
    pub keystone: RiotRune<'a>,
    #[cfg_attr(feature = "serde", serde(borrow))]
    pub primary_rune_tree: RiotRune<'a>,
    #[cfg_attr(feature = "serde", serde(borrow))]
    pub secondary_rune_tree: RiotRune<'a>,
}

#[derive(Clone, Copy, Debug, Default, Eq, Hash, Ord, PartialEq, PartialOrd)]
#[cfg_attr(
    feature = "serde",
    derive(serde::Deserialize, serde::Serialize),
    serde(rename_all = "camelCase", default)
)]
#[cfg_attr(feature = "bincode", derive(bincode::Encode, bincode::BorrowDecode))]
pub struct RiotSummonerSpell<'a> {
    #[cfg_attr(feature = "serde", serde(borrow))]
    pub display_name: &'a str,
    #[cfg_attr(feature = "serde", serde(borrow))]
    pub raw_description: &'a str,
    #[cfg_attr(feature = "serde", serde(borrow))]
    pub raw_display_name: &'a str,
}

#[derive(Clone, Copy, Debug, Default, Eq, Hash, Ord, PartialEq, PartialOrd)]
#[cfg_attr(
    feature = "serde",
    derive(serde::Deserialize, serde::Serialize),
    serde(rename_all = "camelCase", default)
)]
#[cfg_attr(feature = "bincode", derive(bincode::Encode, bincode::BorrowDecode))]
pub struct RiotSummonerSpells<'a> {
    #[cfg_attr(feature = "serde", serde(borrow))]
    pub summoner_spell_one: RiotSummonerSpell<'a>,
    #[cfg_attr(feature = "serde", serde(borrow))]
    pub summoner_spell_two: RiotSummonerSpell<'a>,
}

/// The `championStats` of the game client, with its names: `physicalLethality`
/// is the flat armor penetration and `resourceMax`/`resourceValue` the mana.
/// Critical strike chance is in `0..1`, and percent penetration is the fraction
/// of resistances left. The engine reads [`PlayerStats`], see
/// [`RiotChampionStats::base100`]
#[derive(Clone, Copy, Debug, Default, PartialEq, PartialOrd)]
#[cfg_attr(
    feature = "serde",
    derive(serde::Deserialize, serde::Serialize),
    serde(rename_all = "camelCase", default)
)]
#[cfg_attr(feature = "bincode", derive(bincode::Encode, bincode::BorrowDecode))]
pub struct RiotChampionStats<'a> {
    pub ability_haste: f32,
    pub ability_power: f32,
    pub armor: f32,
    pub armor_penetration_flat: f32,
    pub armor_penetration_percent: f32,
    pub attack_damage: f32,
    pub attack_range: f32,
    pub attack_speed: f32,
    pub bonus_armor_penetration_percent: f32,
    pub bonus_magic_penetration_percent: f32,
    pub crit_chance: f32,
    pub crit_damage: f32,
    pub current_health: f32,
    pub heal_shield_power: f32,
    pub health_regen_rate: f32,
    pub life_steal: f32,
    pub magic_lethality: f32,
    pub magic_penetration_flat: f32,
    pub magic_penetration_percent: f32,
    pub magic_resist: f32,
    pub max_health: f32,
    /// Total movement speed, after the soft caps, as the game shows it
    pub move_speed: f32,
    pub omnivamp: f32,
    pub physical_lethality: f32,
    pub physical_vamp: f32,
    pub resource_max: f32,
    pub resource_regen_rate: f32,
    /// Such as `MANA`, `ENERGY` or `GNARFURY`
    #[cfg_attr(feature = "serde", serde(borrow))]
    pub resource_type: &'a str,
    pub resource_value: f32,
    pub spell_vamp: f32,
    pub tenacity: f32,
}

impl RiotChampionStats<'_> {
    /// The stats as the engine reads them: critical strike chance and percent
    /// penetration resolved and converted to the `0..100` range of this library
    pub const fn base100(&self) -> PlayerStats {
        PlayerStats {
            ability_power: self.ability_power,
            armor: self.armor,
            armor_penetration_flat: self.physical_lethality,
            armor_penetration_percent: (1.0 - self.armor_penetration_percent).clamp(0.0, 1.0)
                * 100.0,
            attack_damage: self.attack_damage,
            attack_speed: self.attack_speed,
            crit_chance: self.crit_chance * 100.0,
            crit_damage: self.crit_damage,
            current_health: self.current_health,
            magic_penetration_flat: self.magic_penetration_flat,
            magic_penetration_percent: (1.0 - self.magic_penetration_percent).clamp(0.0, 1.0)
                * 100.0,
            magic_resist: self.magic_resist,
            max_health: self.max_health,
            max_mana: self.resource_max,
            current_mana: self.resource_value,
            move_speed: self.move_speed,
        }
    }
}

/// The `activePlayer` object
#[derive(Clone, Debug, PartialEq, PartialOrd)]
#[cfg_attr(
    feature = "serde",
    derive(serde::Deserialize, serde::Serialize),
    serde(rename_all = "camelCase")
)]
#[cfg_attr(feature = "bincode", derive(bincode::Encode, bincode::BorrowDecode))]
pub struct RiotActivePlayer<'a> {
    #[cfg_attr(feature = "serde", serde(borrow))]
    pub abilities: RiotAbilities<'a>,
    #[cfg_attr(feature = "serde", serde(borrow))]
    pub champion_stats: RiotChampionStats<'a>,
    #[cfg_attr(feature = "serde", serde(default))]
    pub current_gold: f32,
    #[cfg_attr(feature = "serde", serde(borrow, default))]
    pub full_runes: RiotFullRunes<'a>,
    pub level: NonZeroU8,
    #[cfg_attr(feature = "serde", serde(borrow))]
    pub riot_id: &'a str,
    #[cfg_attr(feature = "serde", serde(borrow, default))]
    pub riot_id_game_name: &'a str,
    #[cfg_attr(feature = "serde", serde(borrow, default))]
    pub riot_id_tag_line: &'a str,
    #[cfg_attr(feature = "serde", serde(borrow, default))]
    pub summoner_name: &'a str,
    #[cfg_attr(feature = "serde", serde(default))]
    pub team_relative_colors: bool,
}

/// A champion's score. `kills` and `deaths` are of type [`u8`],
/// meaning that their maximum values are 255. Note that field
/// `assists` is of type [`u16`] since it is possible that in
/// ARAM mode ([`crate::GameMap::Aram`]), this many
/// assistences is achieved. However, having more than 255
/// assistences will truncate in the returned [`Scoreboard`] struct
#[derive(Clone, Copy, Debug, Default, PartialEq, PartialOrd)]
#[cfg_attr(
    feature = "serde",
    derive(serde::Deserialize, serde::Serialize),
    serde(rename_all = "camelCase", default)
)]
#[cfg_attr(feature = "bincode", derive(bincode::Encode, bincode::Decode))]
pub struct RiotScoreboard {
    pub kills: u8,
    pub deaths: u8,
    pub assists: u16,
    pub creep_score: u16,
    pub ward_score: f32,
}

/// An item of a player. Field `item_id` is converted to enum
/// [`crate::ItemId`] using function [`crate::ItemId::from_riot_id`]
#[derive(Clone, Copy, Debug, Default, Eq, Hash, Ord, PartialEq, PartialOrd)]
#[cfg_attr(
    feature = "serde",
    derive(serde::Deserialize, serde::Serialize),
    serde(rename_all = "camelCase", default)
)]
#[cfg_attr(feature = "bincode", derive(bincode::Encode, bincode::BorrowDecode))]
pub struct RiotItems<'a> {
    pub can_use: bool,
    pub consumable: bool,
    pub count: u32,
    #[cfg_attr(feature = "serde", serde(borrow))]
    pub display_name: &'a str,
    #[cfg_attr(feature = "serde", serde(rename = "itemID"))]
    pub item_id: u32,
    pub price: u32,
    #[cfg_attr(feature = "serde", serde(borrow))]
    pub raw_description: &'a str,
    #[cfg_attr(feature = "serde", serde(borrow))]
    pub raw_display_name: &'a str,
    pub slot: u8,
}

/// An entry of the `allPlayers` array.
/// Field `champion_name` can be coerced to enum [`crate::ChampionId`]
/// with [`crate::ChampionId::from_name`] or [`str::parse`],
/// which supports all languages. For example, `آتروكس` translates to
/// [`crate::ChampionId::Aatrox`]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
#[cfg_attr(
    feature = "serde",
    derive(serde::Deserialize, serde::Serialize),
    serde(rename_all = "camelCase")
)]
#[cfg_attr(feature = "bincode", derive(bincode::Encode, bincode::BorrowDecode))]
pub struct RiotAllPlayers<'a> {
    #[cfg_attr(feature = "serde", serde(borrow))]
    pub champion_name: &'a str,
    #[cfg_attr(feature = "serde", serde(default))]
    pub is_bot: bool,
    #[cfg_attr(feature = "serde", serde(default))]
    pub is_dead: bool,
    /// Empty when practice tool's Target Dummy reports an error map instead
    #[cfg_attr(
        feature = "serde",
        serde(borrow, default, deserialize_with = "or_default")
    )]
    pub items: Box<[RiotItems<'a>]>,
    pub level: NonZeroU8,
    #[cfg_attr(feature = "serde", serde(borrow))]
    pub position: &'a str,
    /// Not localized, but follows Neeko's disguise and Gnar's form, e.g.
    /// `game_character_displayname_GnarBig` for Mega Gnar
    #[cfg_attr(feature = "serde", serde(borrow, default))]
    pub raw_champion_name: &'a str,
    /// Keeps the real champion in every form and disguise, e.g.
    /// `game_character_skin_displayname_Neeko_22` while disguised
    #[cfg_attr(feature = "serde", serde(borrow, default))]
    pub raw_skin_name: &'a str,
    /// Seconds left until this player respawns
    #[cfg_attr(feature = "serde", serde(default))]
    pub respawn_timer: f32,
    #[cfg_attr(feature = "serde", serde(borrow))]
    pub riot_id: &'a str,
    #[cfg_attr(feature = "serde", serde(borrow, default))]
    pub riot_id_game_name: &'a str,
    #[cfg_attr(feature = "serde", serde(borrow, default))]
    pub riot_id_tag_line: &'a str,
    /// `None` in gamemodes without runes
    #[cfg_attr(feature = "serde", serde(borrow, default))]
    pub runes: Option<RiotPlayerRunes<'a>>,
    /// Zeroed when practice tool's Target Dummy reports an error map instead
    #[cfg_attr(feature = "serde", serde(default, deserialize_with = "or_default"))]
    pub scores: RiotScoreboard,
    /// Only reported to spectators
    #[cfg_attr(feature = "serde", serde(borrow, default))]
    pub screen_position_bottom: Option<&'a str>,
    /// Only reported to spectators
    #[cfg_attr(feature = "serde", serde(borrow, default))]
    pub screen_position_center: Option<&'a str>,
    #[cfg_attr(feature = "serde", serde(default, rename = "skinID"))]
    pub skin_id: u32,
    #[cfg_attr(feature = "serde", serde(borrow, default))]
    pub skin_name: &'a str,
    #[cfg_attr(feature = "serde", serde(borrow, default))]
    pub summoner_name: &'a str,
    #[cfg_attr(feature = "serde", serde(borrow, default))]
    pub summoner_spells: RiotSummonerSpells<'a>,
    #[cfg_attr(feature = "serde", serde(borrow))]
    pub team: &'a str,
}

impl Default for RiotActivePlayer<'_> {
    /// Every field empty or zeroed, at level 1
    fn default() -> Self {
        Self {
            abilities: Default::default(),
            champion_stats: Default::default(),
            current_gold: 0.0,
            full_runes: Default::default(),
            level: NonZeroU8::MIN,
            riot_id: "",
            riot_id_game_name: "",
            riot_id_tag_line: "",
            summoner_name: "",
            team_relative_colors: false,
        }
    }
}

impl Default for RiotAllPlayers<'_> {
    /// Every field empty or zeroed, at level 1
    fn default() -> Self {
        Self {
            champion_name: "",
            is_bot: false,
            is_dead: false,
            items: Default::default(),
            level: NonZeroU8::MIN,
            position: "",
            raw_champion_name: "",
            raw_skin_name: "",
            respawn_timer: 0.0,
            riot_id: "",
            riot_id_game_name: "",
            riot_id_tag_line: "",
            runes: None,
            scores: Default::default(),
            screen_position_bottom: None,
            screen_position_center: None,
            skin_id: 0,
            skin_name: "",
            summoner_name: "",
            summoner_spells: Default::default(),
            team: "",
        }
    }
}

/// Field `game_time` is in seconds, and field `map_number` can
/// be coerced to enum [`crate::GameMap`] using
/// function [`crate::GameMap::from_u8`]
#[derive(Clone, Copy, Debug, Default, PartialEq, PartialOrd)]
#[cfg_attr(
    feature = "serde",
    derive(serde::Deserialize, serde::Serialize),
    serde(rename_all = "camelCase", default)
)]
#[cfg_attr(feature = "bincode", derive(bincode::Encode, bincode::BorrowDecode))]
pub struct RiotRealtimeGameData<'a> {
    /// Such as `CLASSIC`, `ARAM` or `PRACTICETOOL`
    #[cfg_attr(feature = "serde", serde(borrow))]
    pub game_mode: &'a str,
    pub game_time: f32,
    #[cfg_attr(feature = "serde", serde(borrow))]
    pub map_name: &'a str,
    pub map_number: u8,
    #[cfg_attr(feature = "serde", serde(borrow))]
    pub map_terrain: &'a str,
}

/// Captures the fields that can be used to infer how many
/// dragons were killed in that game, by looking at the Events history.
/// Most events contains no meaningful data, we care only about the
/// objective kills such as dragons. Field `dragon_type` is used to
/// determine which dragon was killed, and field `killer_name` is used
/// to dettermine to which team its buffs should be assigned
#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
#[cfg_attr(
    feature = "serde",
    derive(serde::Deserialize, serde::Serialize),
    serde(rename_all = "PascalCase")
)]
#[cfg_attr(feature = "bincode", derive(bincode::Encode, bincode::BorrowDecode))]
pub struct RealtimeEvent<'a> {
    pub dragon_type: Option<&'a str>,
    pub killer_name: Option<&'a str>,
}

#[derive(Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
#[cfg_attr(
    feature = "serde",
    derive(serde::Deserialize, serde::Serialize),
    serde(rename_all = "PascalCase")
)]
#[cfg_attr(feature = "bincode", derive(bincode::Encode, bincode::BorrowDecode))]
pub struct RiotRealtimeEvents<'a> {
    #[cfg_attr(feature = "serde", serde(borrow))]
    pub events: Box<[RealtimeEvent<'a>]>,
}

/// Struct holding all the useful information provided in Riot's API
/// A realtime frame with the combo of the viewer, see
/// [`crate::realtime::realtime_with_combo`]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
#[cfg_attr(feature = "serde", derive(serde::Deserialize, serde::Serialize))]
#[cfg_attr(feature = "bincode", derive(bincode::Encode, bincode::BorrowDecode))]
pub struct RealtimeRequest<'a> {
    #[cfg_attr(feature = "serde", serde(borrow))]
    pub frame: RiotRealtime<'a>,
    /// Steps of the combo, before expansion. May be empty
    #[cfg_attr(feature = "serde", serde(default))]
    pub combo: Box<[ComboStep]>,
    /// F4: a simulated purchase consumes the owned items it builds from, see
    /// [`crate::ItemId::consume_components`]
    #[cfg_attr(feature = "serde", serde(default))]
    pub consume_components: bool,
}

#[derive(Clone, Debug, PartialEq, PartialOrd)]
#[cfg_attr(
    feature = "serde",
    derive(serde::Deserialize, serde::Serialize),
    serde(rename_all = "camelCase")
)]
#[cfg_attr(feature = "bincode", derive(bincode::Encode, bincode::BorrowDecode))]
pub struct RiotRealtime<'a> {
    #[cfg_attr(feature = "serde", serde(borrow))]
    pub active_player: RiotActivePlayer<'a>,
    #[cfg_attr(feature = "serde", serde(borrow))]
    pub all_players: Box<[RiotAllPlayers<'a>]>,
    #[cfg_attr(feature = "serde", serde(borrow))]
    pub events: RiotRealtimeEvents<'a>,
    #[cfg_attr(feature = "serde", serde(borrow))]
    pub game_data: RiotRealtimeGameData<'a>,
}

/// A derived replay chunk. Strings borrow from the decoded Bincode buffer.
#[cfg_attr(feature = "bincode", derive(bincode::Encode, bincode::BorrowDecode))]
pub struct FrameChunk<'a> {
    pub format: u16,
    pub frames: alloc::vec::Vec<(i64, RiotRealtime<'a>)>,
}

const SKIN_PREFIX: &str = "game_character_skin_displayname_";
const DISPLAY_PREFIX: &str = "game_character_displayname_";
const NEEKO_SKIN_KEY: &str = "Neeko";
const NEEKO_RAW_CHAMPION: &str = "game_character_displayname_Neeko";
const MEGA_GNAR_RAW_CHAMPION: &str = "game_character_displayname_GnarBig";

/// Internal champion key of `rawSkinName`: `game_character_skin_displayname_<Key>_<digits>`
/// or `game_character_displayname_<Key>`. Same rules as `protocol::champion_key`,
/// without lowercasing
fn raw_skin_key(raw_skin_name: &str) -> Option<&str> {
    if let Some(rest) = raw_skin_name.strip_prefix(SKIN_PREFIX) {
        let (key, skin) = rest.rsplit_once('_')?;

        (!key.is_empty() && !skin.is_empty() && skin.bytes().all(|b| b.is_ascii_digit()))
            .then_some(key)
    } else {
        raw_skin_name
            .strip_prefix(DISPLAY_PREFIX)
            .filter(|key| !key.is_empty())
    }
}

/// Practice tool's Target Dummy reports `{"error": "Unable to find player"}`
/// in place of some fields. Anything that is not a `T` becomes its default
#[cfg(feature = "serde")]
fn or_default<'de, D, T>(deserializer: D) -> Result<T, D::Error>
where
    D: serde::Deserializer<'de>,
    T: serde::Deserialize<'de> + Default,
{
    #[cfg_attr(feature = "serde", derive(serde::Deserialize), serde(untagged))]
    enum OrError<T> {
        Ok(T),
        Error(serde::de::IgnoredAny),
    }

    Ok(
        match <OrError<T> as serde::Deserialize>::deserialize(deserializer)? {
            OrError::Ok(value) => value,
            OrError::Error(_) => T::default(),
        },
    )
}

/// Parses an internal key, retrying in lowercase because the game's casing
/// is not consistent (`FiddleSticks`)
fn parse_key(key: &str) -> Option<ChampionId> {
    if let Ok(id) = key.parse() {
        return Some(id);
    }

    let mut buffer = [0u8; 32];
    let lower = buffer.get_mut(..key.len())?;

    lower.copy_from_slice(key.as_bytes());
    lower.make_ascii_lowercase();

    core::str::from_utf8(lower).ok()?.parse().ok()
}

impl RiotAllPlayers<'_> {
    /// The real champion. Extra work happens only for the champions that can
    /// transform: Neeko can wear another champion's name, which would parse
    /// successfully as the wrong champion, and names like `"Mega Gnar"` don't
    /// parse at all
    pub fn champion_id(&self) -> ChampionId {
        let skin_key = raw_skin_key(self.raw_skin_name);

        if skin_key == Some(NEEKO_SKIN_KEY) {
            core::hint::cold_path();
            return ChampionId::Neeko;
        }

        self.champion_name
            .parse()
            .ok()
            .or_else(|| skin_key.and_then(parse_key))
            // Unknown entity names used to mean a Neeko disguise
            .unwrap_or(ChampionId::Neeko)
    }

    /// Whether this entity is a champion. Practice tool's Target Dummy has
    /// no champion name and a skin of its own
    pub fn is_champion(&self) -> bool {
        !self.champion_name.is_empty()
            || raw_skin_key(self.raw_skin_name).is_some_and(|key| parse_key(key).is_some())
    }

    /// Whether this Gnar is in Mega form, in any client language
    pub fn is_mega_gnar(&self, id: ChampionId) -> bool {
        id == ChampionId::Gnar && self.raw_champion_name == MEGA_GNAR_RAW_CHAMPION
    }

    /// Whether this Neeko is disguised. Disguised as a non-champion, the API
    /// reports the disguise's level instead of hers
    pub fn is_disguised_neeko(&self, id: ChampionId) -> bool {
        id == ChampionId::Neeko && self.raw_champion_name != NEEKO_RAW_CHAMPION
    }
}

#[cfg(feature = "engine")]
impl RiotRealtime<'_> {
    pub fn eval(&self) -> Result<Realtime<'_>, RealtimeError<'_>> {
        crate::realtime::realtime(self)
    }
}
