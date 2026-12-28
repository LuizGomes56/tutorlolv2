//! The dragons of each team, and the buffs they give that deal damage.
use super::*;
use types::Attrs;

/// The dragons of each team, the player's being `ally`, and the buff of the Elder Dragon
#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
#[cfg_attr(
    feature = "serde",
    derive(serde::Serialize, serde::Deserialize),
    serde(default)
)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
#[cfg_attr(feature = "bincode", derive(bincode::Encode, bincode::Decode))]
pub struct Dragons {
    pub ally: TeamDragons,
    pub enemy: TeamDragons,
    /// The player has the Aspect of the Dragon: the current game time in seconds, as the
    /// damage of its burn grows with it, even while the buff lasts. It isn't a buff of
    /// the team, as those who die lose it
    pub aspect: Option<u16>,
}

/// Holds the number of dragons of each type that a team killed, and its soul. The names
/// are those of Riot: `air` is the Cloud Drake, `earth` the Mountain, `fire` the Infernal
/// and `water` the Ocean
#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
#[cfg_attr(
    feature = "serde",
    derive(serde::Serialize, serde::Deserialize),
    serde(default)
)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
#[cfg_attr(feature = "bincode", derive(bincode::Encode, bincode::Decode))]
pub struct TeamDragons {
    /// Read, not used by the engine yet
    pub air: u16,
    /// Read, not used by the engine yet
    pub chemtech: u16,
    pub earth: u16,
    /// Read, not used by the engine yet, see [`Dragons::aspect`]
    pub elder: u16,
    pub fire: u16,
    /// Read, not used by the engine yet
    pub hextech: u16,
    /// Read, not used by the engine yet
    pub water: u16,
    pub soul: Option<DragonSoul>,
}

/// Dragon Soul, of the team that killed four elemental dragons. Only those of
/// [`BuffId::of_soul`] deal damage
#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
#[cfg_attr(feature = "bincode", derive(bincode::Encode, bincode::Decode))]
pub enum DragonSoul {
    Air,
    Chemtech,
    Earth,
    Fire,
    Hextech,
    Water,
}

/// Buffs that deal damage and belong to no champion, item or rune
#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
#[cfg_attr(feature = "bincode", derive(bincode::Encode, bincode::Decode))]
pub enum BuffId {
    InfernalSoul,
    HextechSoul,
    /// The whole burn. Its execute is part of combos, see [`crate::combo`]
    AspectOfTheDragon,
}

impl Dragons {
    pub const fn default() -> Self {
        Self {
            ally: TeamDragons::default(),
            enemy: TeamDragons::default(),
            aspect: None,
        }
    }

    /// Buffs of the player that deal damage
    #[cfg(feature = "engine")]
    pub(crate) fn buffs(&self) -> Box<[TypeMetadata<BuffId>]> {
        let aspect = self.aspect.map(|_| BuffId::AspectOfTheDragon);

        self.ally
            .soul
            .and_then(BuffId::of_soul)
            .into_iter()
            .chain(aspect)
            .map(BuffId::metadata)
            .collect()
    }

    /// Damage of `buff_id` before modifiers
    #[cfg(feature = "engine")]
    pub(crate) const fn buff_damage(&self, buff_id: BuffId, ctx: &Ctx) -> f32 {
        use crate::rules::{aspect_of_the_dragon as aspect, souls};

        match buff_id {
            BuffId::InfernalSoul => {
                souls::INFERNAL_DAMAGE
                    + souls::INFERNAL_BONUS_AD_RATIO * ctx.bonus_ad()
                    + souls::INFERNAL_AP_RATIO * ctx.ability_power
                    + souls::INFERNAL_BONUS_HEALTH_RATIO * ctx.bonus_health()
            }
            BuffId::HextechSoul => {
                let [min, max] = souls::HEXTECH_DAMAGE;
                let level = match NonZeroU8::new(ctx.level as u8) {
                    Some(level) => level,
                    None => NonZeroU8::MIN,
                };

                formulas::by_level(min, max, level)
            }
            BuffId::AspectOfTheDragon => {
                let [min, max] = aspect::DAMAGE;
                let [first, last] = aspect::MINUTES;
                const STEP: f32 = aspect::MINUTE_STEP;
                let minute = match self.aspect {
                    Some(seconds) => seconds as f32 / 60.0,
                    None => return 0.0,
                };

                // It changes halfway between the minutes of the wiki, as measured in game
                let step = crate::helpers::round((minute - first) / STEP) as f32;

                min + (max - min) * (step * STEP / (last - first)).clamp(0.0, 1.0)
            }
        }
    }
}

impl TeamDragons {
    pub const fn default() -> Self {
        Self {
            air: 0,
            chemtech: 0,
            earth: 0,
            elder: 0,
            fire: 0,
            hextech: 0,
            water: 0,
            soul: None,
        }
    }

    /// Counts a dragon by its [`RiotEventKind::DragonKill`](crate::riot::RiotEventKind)
    /// name. The fourth elemental one gives its soul
    #[cfg(feature = "engine")]
    pub(crate) fn add(&mut self, dragon_type: &str) {
        const SOUL_DRAGONS: u16 = 4;

        let (count, soul) = match dragon_type {
            "Air" => (&mut self.air, DragonSoul::Air),
            "Chemtech" => (&mut self.chemtech, DragonSoul::Chemtech),
            "Earth" => (&mut self.earth, DragonSoul::Earth),
            "Fire" => (&mut self.fire, DragonSoul::Fire),
            "Hextech" => (&mut self.hextech, DragonSoul::Hextech),
            "Water" => (&mut self.water, DragonSoul::Water),
            "Elder" => {
                self.elder += 1;
                return;
            }
            _ => return,
        };

        *count += 1;

        let elemental =
            self.air + self.chemtech + self.earth + self.fire + self.hextech + self.water;

        if elemental == SOUL_DRAGONS {
            self.soul = Some(soul);
        }
    }
}

impl BuffId {
    /// The damage of a soul. The others deal none
    pub const fn of_soul(soul: DragonSoul) -> Option<Self> {
        match soul {
            DragonSoul::Fire => Some(Self::InfernalSoul),
            DragonSoul::Hextech => Some(Self::HextechSoul),
            _ => None,
        }
    }

    pub const fn metadata(self) -> TypeMetadata<Self> {
        TypeMetadata {
            kind: self,
            damage_type: match self {
                Self::InfernalSoul => DamageType::Adaptive,
                Self::HextechSoul | Self::AspectOfTheDragon => DamageType::True,
            },
            attributes: Attrs::NONE,
        }
    }
}

impl Default for Dragons {
    fn default() -> Self {
        Self::default()
    }
}

impl Default for TeamDragons {
    fn default() -> Self {
        Self::default()
    }
}
