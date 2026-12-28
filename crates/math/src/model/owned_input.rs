//! Owned calculator requests and safe views over their collections.
use super::*;

#[derive(Clone, Debug, Default, PartialEq, PartialOrd)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
#[cfg_attr(feature = "bincode", derive(bincode::Encode, bincode::Decode))]
pub struct OwnedInputGame {
    pub active_player: OwnedInputActivePlayer,
    pub enemy_players: Box<[OwnedInputMinData<EnemyStats>]>,
    #[cfg_attr(
        feature = "ts",
        ts(
            type = "{ ally?: Partial<TeamDragons>, enemy?: Partial<TeamDragons>, aspect?: number | null }"
        )
    )]
    pub dragons: Dragons,
    #[cfg_attr(feature = "serde", serde(default))]
    pub game_map: GameMap,
    #[cfg_attr(feature = "serde", serde(default))]
    pub combo: Box<[ComboStep]>,
    #[cfg_attr(feature = "serde", serde(default))]
    pub monsters: bool,
}

#[derive(Clone, Debug, Default, PartialEq, PartialOrd)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
#[cfg_attr(feature = "bincode", derive(bincode::Encode, bincode::Decode))]
pub struct OwnedInputActivePlayer {
    pub runes: Box<[RuneId]>,
    pub rune_exceptions: Box<[ValueException]>,
    pub abilities: AbilityLevels,
    pub data: OwnedInputMinData<PlayerStats>,
    #[cfg_attr(feature = "serde", serde(default))]
    pub current_health: f32,
    /// See [`InputActivePlayer::hand_of_baron`]
    #[cfg_attr(feature = "serde", serde(default))]
    #[cfg_attr(feature = "ts", ts(optional))]
    pub hand_of_baron: Option<u16>,
    /// See [`InputActivePlayer::void_grubs`]
    #[cfg_attr(feature = "serde", serde(default))]
    #[cfg_attr(feature = "ts", ts(optional, as = "Option<u8>"))]
    pub void_grubs: u8,
}

#[derive(Clone, Debug, PartialEq, PartialOrd)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
#[cfg_attr(feature = "bincode", derive(bincode::Encode, bincode::Decode))]
pub struct OwnedInputMinData<T> {
    pub stats: Option<T>,
    pub items: Box<[ItemId]>,
    pub item_exceptions: Box<[ValueException]>,
    pub stacks: u32,
    pub level: NonZeroU8,
    pub champion_id: ChampionId,
    pub is_mega_gnar: bool,
}

impl<T> Default for OwnedInputMinData<T> {
    fn default() -> Self {
        Self {
            stats: None,
            items: Box::new([]),
            item_exceptions: Box::new([]),
            stacks: 0,
            level: NonZeroU8::MIN,
            champion_id: ChampionId::default(),
            is_mega_gnar: false,
        }
    }
}

impl<T: Copy> OwnedInputMinData<T> {
    pub fn as_input(&self) -> InputMinData<'_, T> {
        InputMinData {
            stats: self.stats,
            items: &self.items,
            item_exceptions: &self.item_exceptions,
            stacks: self.stacks,
            level: self.level,
            champion_id: self.champion_id,
            is_mega_gnar: self.is_mega_gnar,
        }
    }
}

impl<'a, T: Copy> From<&'a OwnedInputMinData<T>> for InputMinData<'a, T> {
    fn from(value: &'a OwnedInputMinData<T>) -> Self {
        value.as_input()
    }
}

impl OwnedInputActivePlayer {
    pub fn as_input(&self) -> InputActivePlayer<'_> {
        InputActivePlayer {
            runes: &self.runes,
            rune_exceptions: &self.rune_exceptions,
            abilities: self.abilities,
            data: self.data.as_input(),
            current_health: self.current_health,
            hand_of_baron: self.hand_of_baron,
            void_grubs: self.void_grubs,
        }
    }
}

impl<'a> From<&'a OwnedInputActivePlayer> for InputActivePlayer<'a> {
    fn from(value: &'a OwnedInputActivePlayer) -> Self {
        value.as_input()
    }
}

/// Owns only the enemy view records; their collections borrow the request.
/// Keep this value alive while passing `as_input()` to the calculator.
#[derive(Debug)]
pub struct PreparedInputGame<'a> {
    active_player: InputActivePlayer<'a>,
    enemy_players: Box<[InputMinData<'a, EnemyStats>]>,
    dragons: Dragons,
    game_map: GameMap,
    combo: &'a [ComboStep],
    monsters: bool,
}

impl OwnedInputGame {
    pub fn prepare(&self) -> PreparedInputGame<'_> {
        PreparedInputGame {
            active_player: self.active_player.as_input(),
            enemy_players: self
                .enemy_players
                .iter()
                .map(OwnedInputMinData::as_input)
                .collect(),
            dragons: self.dragons,
            game_map: self.game_map,
            combo: &self.combo,
            monsters: self.monsters,
        }
    }
}

impl PreparedInputGame<'_> {
    pub fn as_input(&self) -> InputGame<'_> {
        InputGame {
            active_player: self.active_player,
            enemy_players: &self.enemy_players,
            dragons: self.dragons,
            game_map: self.game_map,
            combo: self.combo,
            monsters: self.monsters,
        }
    }
}

impl<T> OwnedInputMinData<T> {
    /// A champion with no items and no stacks. Without stats, they are
    /// inferred from the champion, its level and its items
    pub fn new(champion_id: ChampionId, level: NonZeroU8) -> Self {
        Self {
            champion_id,
            level,
            ..Default::default()
        }
    }

    pub fn with_items(mut self, items: impl Into<Box<[ItemId]>>) -> Self {
        self.items = items.into();
        self
    }

    /// Stacks of the items that keep them, see [`ValueException::pack_item_id`]
    pub fn with_item_exceptions(mut self, exceptions: impl Into<Box<[ValueException]>>) -> Self {
        self.item_exceptions = exceptions.into();
        self
    }

    /// Stats as the game shows them, instead of inferring them
    pub fn with_stats(mut self, stats: T) -> Self {
        self.stats = Some(stats);
        self
    }

    /// Stacks of the champion, as of Veigar or Nasus
    pub fn with_stacks(mut self, stacks: u32) -> Self {
        self.stacks = stacks;
        self
    }

    pub fn with_mega_gnar(mut self, is_mega_gnar: bool) -> Self {
        self.is_mega_gnar = is_mega_gnar;
        self
    }
}

impl OwnedInputGame {
    /// A game of `champion_id` with no enemies yet, on Summoner's Rift
    pub fn new(champion_id: ChampionId, level: NonZeroU8) -> Self {
        Self {
            active_player: OwnedInputActivePlayer {
                data: OwnedInputMinData::new(champion_id, level),
                ..Default::default()
            },
            ..Default::default()
        }
    }

    pub fn with_items(mut self, items: impl Into<Box<[ItemId]>>) -> Self {
        self.active_player.data.items = items.into();
        self
    }

    pub fn with_runes(mut self, runes: impl Into<Box<[RuneId]>>) -> Self {
        self.active_player.runes = runes.into();
        self
    }

    pub fn with_abilities(mut self, abilities: AbilityLevels) -> Self {
        self.active_player.abilities = abilities;
        self
    }

    /// Stats as the game shows them, instead of inferring them
    pub fn with_stats(mut self, stats: PlayerStats) -> Self {
        self.active_player.data.stats = Some(stats);
        self
    }

    /// Adds an enemy, see [`OwnedInputMinData::new`]
    pub fn with_enemy(mut self, enemy: OwnedInputMinData<EnemyStats>) -> Self {
        let mut enemies = core::mem::take(&mut self.enemy_players).into_vec();
        enemies.push(enemy);
        self.enemy_players = enemies.into_boxed_slice();
        self
    }

    pub fn with_dragons(mut self, dragons: Dragons) -> Self {
        self.dragons = dragons;
        self
    }

    /// Baron Nashor was killed at `seconds`, see [`InputActivePlayer::hand_of_baron`]
    pub fn with_hand_of_baron(mut self, seconds: u16) -> Self {
        self.active_player.hand_of_baron = Some(seconds);
        self
    }

    /// See [`InputActivePlayer::void_grubs`]
    pub fn with_void_grubs(mut self, void_grubs: u8) -> Self {
        self.active_player.void_grubs = void_grubs;
        self
    }

    pub fn with_map(mut self, game_map: GameMap) -> Self {
        self.game_map = game_map;
        self
    }

    /// Steps evaluated on every row, see [`crate::calculator::calculator_with_combo`]
    pub fn with_combo(mut self, combo: impl Into<Box<[ComboStep]>>) -> Self {
        self.combo = combo.into();
        self
    }

    /// Evaluates every monster too, see [`InputGame::monsters`]. Off by default
    pub fn with_monsters(mut self, monsters: bool) -> Self {
        self.monsters = monsters;
        self
    }

    /// Damages against every enemy, and every monster with [`Self::with_monsters`],
    /// see [`crate::calculator::calculator`]. A combo it rejects is dropped
    #[cfg(feature = "engine")]
    pub fn calculate(&self) -> OutputGame {
        crate::calculator::calculator(self.prepare().as_input())
    }

    /// As [`Self::calculate`], but a rejected combo is an error
    #[cfg(feature = "engine")]
    pub fn calculate_with_combo(&self) -> Result<OutputGame, crate::combo::ComboError> {
        let prepared = self.prepare();
        let input = prepared.as_input();

        crate::calculator::calculator_with_combo(input, input.combo)
    }
}
