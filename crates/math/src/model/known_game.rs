//! What the user knows about a live game that Riot never sends.
use super::*;

/// What is known about a live game beyond its frame, see
/// [`crate::realtime::RealtimeBuilder::with_known`]. All of it is optional: the default
/// knows nothing, and what isn't given is estimated, or counts as not active
#[derive(Clone, Debug, Default, PartialEq, PartialOrd)]
#[cfg_attr(
    feature = "serde",
    derive(serde::Serialize, serde::Deserialize),
    serde(default)
)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(optional_fields))]
#[cfg_attr(feature = "bincode", derive(bincode::Encode, bincode::Decode))]
#[non_exhaustive]
pub struct KnownGame {
    /// Stacks of the player's champion, instead of [`ChampionId::avg_stacks`]
    pub stacks: Option<u32>,
    /// Stacks and conditions of the player's items, see [`ValueException`]. Each counts
    /// on the rows that have its item. Riot's stats already include the stats they give
    #[cfg_attr(feature = "ts", ts(optional, as = "Option<Box<[ValueException]>>"))]
    pub item_exceptions: Box<[ValueException]>,
    /// Stacks and conditions of the player's runes. Those of other runes don't count
    #[cfg_attr(feature = "ts", ts(optional, as = "Option<Box<[ValueException]>>"))]
    pub rune_exceptions: Box<[ValueException]>,
    #[cfg_attr(feature = "ts", ts(optional, as = "Option<Box<[KnownEnemy]>>"))]
    pub enemies: Box<[KnownEnemy]>,
}

/// What is known about the enemy with a Riot ID, see [`KnownGame`]
#[derive(Clone, Debug, Default, PartialEq, PartialOrd)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(optional_fields))]
#[cfg_attr(feature = "bincode", derive(bincode::Encode, bincode::Decode))]
#[non_exhaustive]
pub struct KnownEnemy {
    /// As the frame writes it, see [`Enemy::riot_id`]. Ignored if no enemy has it
    pub riot_id: Box<str>,
    /// Current health as a share of the maximum, from 0 to 1, as a health bar shows it.
    /// Full health if it isn't known, as Riot doesn't send the health of enemies
    #[cfg_attr(feature = "serde", serde(default))]
    pub health_ratio: Option<f32>,
    /// Stacks of the champion, instead of
    /// [`RiotAllPlayers::estimated_stacks`](crate::riot::RiotAllPlayers::estimated_stacks)
    #[cfg_attr(feature = "serde", serde(default))]
    pub stacks: Option<u32>,
    /// Stacks of the enemy's items that raise their stats, see [`ValueException`]
    #[cfg_attr(feature = "serde", serde(default))]
    #[cfg_attr(feature = "ts", ts(optional, as = "Option<Box<[ValueException]>>"))]
    pub item_exceptions: Box<[ValueException]>,
}

impl KnownGame {
    /// See [`Self::stacks`]
    pub const fn with_stacks(mut self, stacks: u32) -> Self {
        self.stacks = Some(stacks);
        self
    }

    /// See [`Self::item_exceptions`]
    pub fn with_item_exceptions(mut self, exceptions: impl Into<Box<[ValueException]>>) -> Self {
        self.item_exceptions = exceptions.into();
        self
    }

    /// See [`Self::rune_exceptions`]
    pub fn with_rune_exceptions(mut self, exceptions: impl Into<Box<[ValueException]>>) -> Self {
        self.rune_exceptions = exceptions.into();
        self
    }

    /// Adds an enemy
    pub fn with_enemy(mut self, enemy: KnownEnemy) -> Self {
        let mut enemies = core::mem::take(&mut self.enemies).into_vec();
        enemies.push(enemy);
        self.enemies = enemies.into_boxed_slice();
        self
    }

    /// What is known about the enemy with `riot_id`
    pub fn enemy(&self, riot_id: &str) -> Option<&KnownEnemy> {
        self.enemies.iter().find(|enemy| *enemy.riot_id == *riot_id)
    }
}

impl KnownEnemy {
    /// The enemy with `riot_id`, of whom nothing is known yet
    pub fn new(riot_id: impl Into<Box<str>>) -> Self {
        Self {
            riot_id: riot_id.into(),
            ..Default::default()
        }
    }

    /// See [`Self::health_ratio`]
    pub const fn with_health_ratio(mut self, health_ratio: f32) -> Self {
        self.health_ratio = Some(health_ratio);
        self
    }

    /// See [`Self::stacks`]
    pub const fn with_stacks(mut self, stacks: u32) -> Self {
        self.stacks = Some(stacks);
        self
    }

    /// See [`Self::item_exceptions`]
    pub fn with_item_exceptions(mut self, exceptions: impl Into<Box<[ValueException]>>) -> Self {
        self.item_exceptions = exceptions.into();
        self
    }
}
