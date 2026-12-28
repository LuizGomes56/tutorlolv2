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
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
#[cfg_attr(feature = "bincode", derive(bincode::Encode, bincode::BorrowDecode))]
#[non_exhaustive]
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
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
#[cfg_attr(feature = "bincode", derive(bincode::Encode, bincode::BorrowDecode))]
#[non_exhaustive]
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
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
#[cfg_attr(feature = "bincode", derive(bincode::Encode, bincode::BorrowDecode))]
#[non_exhaustive]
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
    /// Abilities with only their levels, and no texts
    pub fn from_levels(levels: AbilityLevels) -> Self {
        let ability = |ability_level| RiotAbility {
            ability_level,
            ..Default::default()
        };

        Self {
            passive: Default::default(),
            q: ability(levels.q),
            w: ability(levels.w),
            e: ability(levels.e),
            r: ability(levels.r),
        }
    }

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
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
#[cfg_attr(feature = "bincode", derive(bincode::Encode, bincode::BorrowDecode))]
#[non_exhaustive]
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
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
#[cfg_attr(feature = "bincode", derive(bincode::Encode, bincode::BorrowDecode))]
#[non_exhaustive]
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
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
#[cfg_attr(feature = "bincode", derive(bincode::Encode, bincode::BorrowDecode))]
#[non_exhaustive]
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
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
#[cfg_attr(feature = "bincode", derive(bincode::Encode, bincode::BorrowDecode))]
#[non_exhaustive]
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
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
#[cfg_attr(feature = "bincode", derive(bincode::Encode, bincode::BorrowDecode))]
#[non_exhaustive]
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
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
#[cfg_attr(feature = "bincode", derive(bincode::Encode, bincode::BorrowDecode))]
#[non_exhaustive]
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
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
#[cfg_attr(feature = "bincode", derive(bincode::Encode, bincode::BorrowDecode))]
#[non_exhaustive]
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
            life_steal: self.life_steal * 100.0,
            omnivamp: self.omnivamp * 100.0,
            heal_shield_power: self.heal_shield_power * 100.0,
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
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
#[cfg_attr(feature = "bincode", derive(bincode::Encode, bincode::BorrowDecode))]
#[non_exhaustive]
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
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
#[cfg_attr(feature = "bincode", derive(bincode::Encode, bincode::Decode))]
#[non_exhaustive]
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
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
#[cfg_attr(feature = "bincode", derive(bincode::Encode, bincode::BorrowDecode))]
#[non_exhaustive]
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
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
#[cfg_attr(feature = "bincode", derive(bincode::Encode, bincode::BorrowDecode))]
#[non_exhaustive]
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
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
#[cfg_attr(feature = "bincode", derive(bincode::Encode, bincode::BorrowDecode))]
#[non_exhaustive]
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

/// A kill of an epic monster. `stolen` is when the killer's team didn't
/// damage it the most
#[derive(Clone, Debug, Default, Eq, Hash, Ord, PartialEq, PartialOrd)]
#[cfg_attr(feature = "serde", derive(serde::Serialize))]
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
#[cfg_attr(feature = "bincode", derive(bincode::Encode, bincode::BorrowDecode))]
#[non_exhaustive]
pub struct RiotMonsterKill<'a> {
    pub killer_name: &'a str,
    pub assisters: Box<[&'a str]>,
    pub stolen: bool,
}

/// What happened in a [`RealtimeEvent`], with the fields of each `EventName`.
/// Players are named by their Riot ID without its tag, see
/// [`RiotAllPlayers::is_named`], and structures and minions by internal names
#[derive(Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
#[cfg_attr(feature = "serde", derive(serde::Serialize))]
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
#[cfg_attr(feature = "bincode", derive(bincode::Encode, bincode::BorrowDecode))]
#[non_exhaustive]
pub enum RiotEventKind<'a> {
    GameStart,
    MinionsSpawning,
    FirstBlood {
        recipient: &'a str,
    },
    ChampionKill {
        killer_name: &'a str,
        victim_name: &'a str,
        assisters: Box<[&'a str]>,
    },
    Multikill {
        killer_name: &'a str,
        kill_streak: u8,
    },
    Ace {
        acer: &'a str,
        acing_team: &'a str,
    },
    FirstBrick {
        killer_name: &'a str,
    },
    TurretKilled {
        killer_name: &'a str,
        turret_killed: &'a str,
        assisters: Box<[&'a str]>,
    },
    InhibKilled {
        killer_name: &'a str,
        inhib_killed: &'a str,
        assisters: Box<[&'a str]>,
    },
    InhibRespawningSoon {
        inhib_respawning_soon: &'a str,
    },
    InhibRespawned {
        inhib_respawned: &'a str,
    },
    /// `dragon_type` is such as `Fire`, `Earth`, `Chemtech` or `Elder`
    DragonKill {
        dragon_type: &'a str,
        kill: RiotMonsterKill<'a>,
    },
    HeraldKill(RiotMonsterKill<'a>),
    BaronKill(RiotMonsterKill<'a>),
    /// Void Grubs
    HordeKill(RiotMonsterKill<'a>),
    /// `result` is `Win` or `Lose`
    GameEnd {
        result: &'a str,
    },
    /// An event this library doesn't model yet. Its other fields are dropped
    Other {
        event_name: &'a str,
    },
}

/// An entry of the `Events` array: when it happened, in seconds of game time,
/// and what happened
#[derive(Clone, Debug, PartialEq, PartialOrd)]
#[cfg_attr(feature = "bincode", derive(bincode::Encode, bincode::BorrowDecode))]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(as = "RawEvent<'a>"))]
#[non_exhaustive]
pub struct RealtimeEvent<'a> {
    pub event_id: u32,
    pub event_time: f32,
    pub kind: RiotEventKind<'a>,
}

/// Riot's flat shape of an event, where each `EventName` fills some fields
#[cfg(feature = "serde")]
#[derive(Default, serde::Deserialize, serde::Serialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(rename = "RealtimeEvent"))]
#[serde(rename_all = "PascalCase", default)]
struct RawEvent<'a> {
    #[serde(rename = "EventID")]
    event_id: u32,
    #[serde(borrow)]
    event_name: &'a str,
    event_time: f32,
    #[serde(borrow, skip_serializing_if = "Option::is_none")]
    acer: Option<&'a str>,
    #[serde(borrow, skip_serializing_if = "Option::is_none")]
    acing_team: Option<&'a str>,
    #[serde(borrow, skip_serializing_if = "Option::is_none")]
    assisters: Option<Box<[&'a str]>>,
    #[serde(borrow, skip_serializing_if = "Option::is_none")]
    dragon_type: Option<&'a str>,
    #[serde(borrow, skip_serializing_if = "Option::is_none")]
    inhib_killed: Option<&'a str>,
    #[serde(borrow, skip_serializing_if = "Option::is_none")]
    inhib_respawned: Option<&'a str>,
    #[serde(borrow, skip_serializing_if = "Option::is_none")]
    inhib_respawning_soon: Option<&'a str>,
    #[serde(borrow, skip_serializing_if = "Option::is_none")]
    killer_name: Option<&'a str>,
    #[serde(skip_serializing_if = "Option::is_none")]
    kill_streak: Option<u8>,
    #[serde(borrow, skip_serializing_if = "Option::is_none")]
    recipient: Option<&'a str>,
    #[serde(borrow, skip_serializing_if = "Option::is_none")]
    result: Option<&'a str>,
    /// `"True"` or `"False"`
    #[serde(borrow, skip_serializing_if = "Option::is_none")]
    stolen: Option<&'a str>,
    #[serde(borrow, skip_serializing_if = "Option::is_none")]
    turret_killed: Option<&'a str>,
    #[serde(borrow, skip_serializing_if = "Option::is_none")]
    victim_name: Option<&'a str>,
}

#[cfg(feature = "serde")]
impl<'a> From<RawEvent<'a>> for RealtimeEvent<'a> {
    fn from(raw: RawEvent<'a>) -> Self {
        let killer_name = raw.killer_name.unwrap_or_default();
        let assisters = raw.assisters.unwrap_or_default();
        let monster = || RiotMonsterKill {
            killer_name,
            assisters: assisters.clone(),
            stolen: raw.stolen == Some("True"),
        };

        let kind = match raw.event_name {
            "GameStart" => RiotEventKind::GameStart,
            "MinionsSpawning" => RiotEventKind::MinionsSpawning,
            "FirstBlood" => RiotEventKind::FirstBlood {
                recipient: raw.recipient.unwrap_or_default(),
            },
            "ChampionKill" => RiotEventKind::ChampionKill {
                killer_name,
                victim_name: raw.victim_name.unwrap_or_default(),
                assisters: assisters.clone(),
            },
            "Multikill" => RiotEventKind::Multikill {
                killer_name,
                kill_streak: raw.kill_streak.unwrap_or_default(),
            },
            "Ace" => RiotEventKind::Ace {
                acer: raw.acer.unwrap_or_default(),
                acing_team: raw.acing_team.unwrap_or_default(),
            },
            "FirstBrick" => RiotEventKind::FirstBrick { killer_name },
            "TurretKilled" => RiotEventKind::TurretKilled {
                killer_name,
                turret_killed: raw.turret_killed.unwrap_or_default(),
                assisters: assisters.clone(),
            },
            "InhibKilled" => RiotEventKind::InhibKilled {
                killer_name,
                inhib_killed: raw.inhib_killed.unwrap_or_default(),
                assisters: assisters.clone(),
            },
            "InhibRespawningSoon" => RiotEventKind::InhibRespawningSoon {
                inhib_respawning_soon: raw.inhib_respawning_soon.unwrap_or_default(),
            },
            "InhibRespawned" => RiotEventKind::InhibRespawned {
                inhib_respawned: raw.inhib_respawned.unwrap_or_default(),
            },
            "DragonKill" => RiotEventKind::DragonKill {
                dragon_type: raw.dragon_type.unwrap_or_default(),
                kill: monster(),
            },
            "HeraldKill" => RiotEventKind::HeraldKill(monster()),
            "BaronKill" => RiotEventKind::BaronKill(monster()),
            "HordeKill" => RiotEventKind::HordeKill(monster()),
            "GameEnd" => RiotEventKind::GameEnd {
                result: raw.result.unwrap_or_default(),
            },
            event_name => RiotEventKind::Other { event_name },
        };

        Self {
            event_id: raw.event_id,
            event_time: raw.event_time,
            kind,
        }
    }
}

#[cfg(feature = "serde")]
impl<'a> From<&RealtimeEvent<'a>> for RawEvent<'a> {
    fn from(event: &RealtimeEvent<'a>) -> Self {
        let mut raw = RawEvent {
            event_id: event.event_id,
            event_name: event.kind.name(),
            event_time: event.event_time,
            ..Default::default()
        };

        let monster = |kill: &RiotMonsterKill<'a>, raw: &mut RawEvent<'a>| {
            raw.killer_name = Some(kill.killer_name);
            raw.assisters = Some(kill.assisters.clone());
            raw.stolen = Some(if kill.stolen { "True" } else { "False" });
        };

        match &event.kind {
            RiotEventKind::GameStart
            | RiotEventKind::MinionsSpawning
            | RiotEventKind::Other { .. } => {}
            RiotEventKind::FirstBlood { recipient } => raw.recipient = Some(recipient),
            RiotEventKind::ChampionKill {
                killer_name,
                victim_name,
                assisters,
            } => {
                raw.killer_name = Some(killer_name);
                raw.victim_name = Some(victim_name);
                raw.assisters = Some(assisters.clone());
            }
            RiotEventKind::Multikill {
                killer_name,
                kill_streak,
            } => {
                raw.killer_name = Some(killer_name);
                raw.kill_streak = Some(*kill_streak);
            }
            RiotEventKind::Ace { acer, acing_team } => {
                raw.acer = Some(acer);
                raw.acing_team = Some(acing_team);
            }
            RiotEventKind::FirstBrick { killer_name } => raw.killer_name = Some(killer_name),
            RiotEventKind::TurretKilled {
                killer_name,
                turret_killed,
                assisters,
            } => {
                raw.killer_name = Some(killer_name);
                raw.turret_killed = Some(turret_killed);
                raw.assisters = Some(assisters.clone());
            }
            RiotEventKind::InhibKilled {
                killer_name,
                inhib_killed,
                assisters,
            } => {
                raw.killer_name = Some(killer_name);
                raw.inhib_killed = Some(inhib_killed);
                raw.assisters = Some(assisters.clone());
            }
            RiotEventKind::InhibRespawningSoon {
                inhib_respawning_soon,
            } => raw.inhib_respawning_soon = Some(inhib_respawning_soon),
            RiotEventKind::InhibRespawned { inhib_respawned } => {
                raw.inhib_respawned = Some(inhib_respawned)
            }
            RiotEventKind::DragonKill { dragon_type, kill } => {
                raw.dragon_type = Some(dragon_type);
                monster(kill, &mut raw);
            }
            RiotEventKind::HeraldKill(kill)
            | RiotEventKind::BaronKill(kill)
            | RiotEventKind::HordeKill(kill) => monster(kill, &mut raw),
            RiotEventKind::GameEnd { result } => raw.result = Some(result),
        }

        raw
    }
}

#[cfg(feature = "serde")]
impl<'de: 'a, 'a> serde::Deserialize<'de> for RealtimeEvent<'a> {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        RawEvent::deserialize(deserializer).map(Self::from)
    }
}

#[cfg(feature = "serde")]
impl serde::Serialize for RealtimeEvent<'_> {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        RawEvent::from(self).serialize(serializer)
    }
}

impl<'a> RiotEventKind<'a> {
    /// The `EventName` in Riot's API
    pub const fn name(&self) -> &'a str {
        match *self {
            Self::GameStart => "GameStart",
            Self::MinionsSpawning => "MinionsSpawning",
            Self::FirstBlood { .. } => "FirstBlood",
            Self::ChampionKill { .. } => "ChampionKill",
            Self::Multikill { .. } => "Multikill",
            Self::Ace { .. } => "Ace",
            Self::FirstBrick { .. } => "FirstBrick",
            Self::TurretKilled { .. } => "TurretKilled",
            Self::InhibKilled { .. } => "InhibKilled",
            Self::InhibRespawningSoon { .. } => "InhibRespawningSoon",
            Self::InhibRespawned { .. } => "InhibRespawned",
            Self::DragonKill { .. } => "DragonKill",
            Self::HeraldKill(_) => "HeraldKill",
            Self::BaronKill(_) => "BaronKill",
            Self::HordeKill(_) => "HordeKill",
            Self::GameEnd { .. } => "GameEnd",
            Self::Other { event_name } => event_name,
        }
    }
}

#[derive(Clone, Debug, Default, PartialEq, PartialOrd)]
#[cfg_attr(
    feature = "serde",
    derive(serde::Deserialize, serde::Serialize),
    serde(rename_all = "PascalCase")
)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
#[cfg_attr(feature = "bincode", derive(bincode::Encode, bincode::BorrowDecode))]
#[non_exhaustive]
pub struct RiotRealtimeEvents<'a> {
    #[cfg_attr(feature = "serde", serde(borrow))]
    pub events: Box<[RealtimeEvent<'a>]>,
}

/// A realtime frame with the combo of the viewer and what to evaluate, see
/// [`crate::realtime::RealtimeBuilder`]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
#[cfg_attr(feature = "serde", derive(serde::Deserialize, serde::Serialize))]
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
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
    /// Simulates the items commonly built by the player's champion, see
    /// [`crate::realtime::RealtimeBuilder::with_purchases`]
    #[cfg_attr(feature = "serde", serde(default))]
    pub purchases: bool,
    /// What the frame doesn't say, see [`crate::realtime::RealtimeBuilder::with_known`]
    #[cfg_attr(feature = "serde", serde(default))]
    pub known: KnownGame,
}

#[derive(Clone, Debug, PartialEq, PartialOrd)]
#[cfg_attr(
    feature = "serde",
    derive(serde::Deserialize, serde::Serialize),
    serde(rename_all = "camelCase")
)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
#[cfg_attr(feature = "bincode", derive(bincode::Encode, bincode::BorrowDecode))]
#[non_exhaustive]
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

    /// Whether `name` is this player's. Events name players without the tag of
    /// their Riot ID, `Player` rather than `Player#TAG`. Both are accepted
    pub fn is_named(&self, name: &str) -> bool {
        let game_name = self
            .riot_id
            .rsplit_once('#')
            .map_or(self.riot_id, |(game_name, _)| game_name);

        !name.is_empty() && (game_name == name || self.riot_id == name)
    }

    /// Whether this Gnar is in Mega form, in any client language
    pub fn is_mega_gnar(&self, id: ChampionId) -> bool {
        id == ChampionId::Gnar && self.raw_champion_name == MEGA_GNAR_RAW_CHAMPION
    }

    /// Permanent stacks of this player, which the API never reports. The scoreboard
    /// tells the least that [`ChampionId::Sion`] and [`ChampionId::Swain`] have, and
    /// the others are the usual at `game_time`, see [`ChampionId::avg_stacks`]
    #[cfg(feature = "engine")]
    pub const fn estimated_stacks(&self, id: ChampionId, game_time: f32) -> u32 {
        let takedowns = self.scores.kills as u32 + self.scores.assists as u32;

        match id {
            // Bonus health, more for champions than for minions. Large minions count
            // as the others, since the score doesn't tell them apart
            ChampionId::Sion => {
                use crate::libgen::champions::sion::*;

                SOUL_FURNACE_HEALTH_PER_KILL as u32 * self.scores.creep_score as u32
                    + SOUL_FURNACE_HEALTH_PER_LARGE_KILL as u32 * takedowns
            }
            ChampionId::Swain => takedowns,
            _ => id.avg_stacks(game_time) as u32,
        }
    }

    /// Whether this Neeko is disguised. Disguised as a non-champion, the API
    /// reports the disguise's level instead of hers
    pub fn is_disguised_neeko(&self, id: ChampionId) -> bool {
        id == ChampionId::Neeko && self.raw_champion_name != NEEKO_RAW_CHAMPION
    }
}

impl<'a> RiotActivePlayer<'a> {
    /// The active player, without runes and with every other field empty
    pub fn new(
        riot_id: &'a str,
        level: NonZeroU8,
        abilities: RiotAbilities<'a>,
        champion_stats: RiotChampionStats<'a>,
    ) -> Self {
        Self {
            riot_id,
            level,
            abilities,
            champion_stats,
            ..Default::default()
        }
    }
}

impl<'a> RiotAllPlayers<'a> {
    /// A player with no items, at score zero, and every other field empty
    pub fn new(champion_name: &'a str, riot_id: &'a str, team: &'a str, level: NonZeroU8) -> Self {
        Self {
            champion_name,
            riot_id,
            team,
            level,
            ..Default::default()
        }
    }
}

impl RiotRune<'_> {
    /// A rune with no texts
    pub fn new(id: u32) -> Self {
        Self {
            id,
            ..Default::default()
        }
    }
}

impl RiotScoreboard {
    pub const fn new(kills: u8, deaths: u8, assists: u16, creep_score: u16) -> Self {
        Self {
            kills,
            deaths,
            assists,
            creep_score,
            ward_score: 0.0,
        }
    }
}

impl RiotItems<'_> {
    /// One unit of the item, with no texts
    pub fn new(item_id: u32) -> Self {
        Self {
            item_id,
            count: 1,
            ..Default::default()
        }
    }
}

impl RiotRealtimeGameData<'_> {
    pub fn new(game_time: f32, map_number: u8) -> Self {
        Self {
            game_time,
            map_number,
            ..Default::default()
        }
    }
}

impl<'a> RiotMonsterKill<'a> {
    pub fn new(killer_name: &'a str, assisters: Box<[&'a str]>, stolen: bool) -> Self {
        Self {
            killer_name,
            assisters,
            stolen,
        }
    }
}

impl<'a> RealtimeEvent<'a> {
    pub const fn new(event_id: u32, event_time: f32, kind: RiotEventKind<'a>) -> Self {
        Self {
            event_id,
            event_time,
            kind,
        }
    }
}

impl<'a> RiotRealtimeEvents<'a> {
    pub fn new(events: Box<[RealtimeEvent<'a>]>) -> Self {
        Self { events }
    }
}

impl<'a> RiotRealtime<'a> {
    /// A frame with no events
    pub fn new(
        active_player: RiotActivePlayer<'a>,
        all_players: Box<[RiotAllPlayers<'a>]>,
        game_data: RiotRealtimeGameData<'a>,
    ) -> Self {
        Self {
            active_player,
            all_players,
            events: Default::default(),
            game_data,
        }
    }
}

#[cfg(feature = "engine")]
impl RiotRealtime<'_> {
    pub fn eval(&self) -> Result<Realtime<'_>, RealtimeError<'_>> {
        crate::realtime::realtime(self)
    }

    /// The options of [`Self::eval`], such as a combo
    pub const fn builder(&self) -> crate::realtime::RealtimeBuilder<'_, '_> {
        crate::realtime::RealtimeBuilder::new(self)
    }
}
