//! Abilities: their keys, levels, identifiers, names and combos.
use super::*;

#[derive(Clone, Copy, Debug, Default, Eq, Hash, Ord, PartialEq, PartialOrd)]
#[cfg_attr(feature = "serde", derive(serde::Deserialize, serde::Serialize))]
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
pub enum Key {
    #[default]
    P,
    Q,
    W,
    E,
    R,
}

/// Holds the levels of the abilities of a champion
#[derive(Clone, Copy, Debug, Default, Eq, Ord, PartialEq, PartialOrd)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
#[cfg_attr(feature = "bincode", derive(bincode::Encode, bincode::Decode))]
pub struct AbilityLevels {
    pub q: u8,
    pub w: u8,
    pub e: u8,
    pub r: u8,
}

impl AbilityLevels {
    pub const ABILITIES: [Key; 4] = [Key::Q, Key::W, Key::E, Key::R];

    pub const fn new(q: u8, w: u8, e: u8, r: u8) -> Self {
        Self { q, w, e, r }
    }

    pub const fn default() -> Self {
        Self {
            q: 0,
            w: 0,
            e: 0,
            r: 0,
        }
    }
}

impl core::ops::Index<Key> for AbilityLevels {
    type Output = u8;

    fn index(&self, index: Key) -> &Self::Output {
        match index {
            Key::P => panic!("Can't use Key::P to index AbilityLevels"),
            Key::Q => &self.q,
            Key::W => &self.w,
            Key::E => &self.e,
            Key::R => &self.r,
        }
    }
}

impl core::ops::IndexMut<Key> for AbilityLevels {
    fn index_mut(&mut self, index: Key) -> &mut Self::Output {
        match index {
            Key::P => panic!("Can't use Key::P to index AbilityLevels"),
            Key::Q => &mut self.q,
            Key::W => &mut self.w,
            Key::E => &mut self.e,
            Key::R => &mut self.r,
        }
    }
}

impl Key {
    pub const fn as_char(&self) -> char {
        match self {
            Key::P => 'P',
            Key::Q => 'Q',
            Key::W => 'W',
            Key::E => 'E',
            Key::R => 'R',
        }
    }

    pub const fn as_ctx_var(&self) -> CtxVar {
        match self {
            Key::P => CtxVar::Level,
            Key::Q => CtxVar::QLevel,
            Key::W => CtxVar::WLevel,
            Key::E => CtxVar::ELevel,
            Key::R => CtxVar::RLevel,
        }
    }
}

impl TryFrom<char> for Key {
    type Error = &'static str;

    fn try_from(value: char) -> Result<Self, Self::Error> {
        match value {
            'I' | 'A' | 'P' => Ok(Key::P),
            'Q' => Ok(Key::Q),
            'W' => Ok(Key::W),
            'E' => Ok(Key::E),
            'R' => Ok(Key::R),
            _ => Err("Invalid char when calling Key::try_from"),
        }
    }
}

/// Enum that represents one ability of a champion, with a custom display name.
/// - [`AbilityId::P`] represents the passive of a champion
/// - Other variants correspond to the abilities `Q`, `W`, `E`, and `R` (ultimate)
///
/// Its text form is the key then the name without its leading underscore, as
/// `Q`, `Q1`, `EMin`, `R2Max` or `PMonster`: serde and [`core::fmt::Display`]
/// write it, and [`core::str::FromStr`] reads it
#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
#[cfg_attr(feature = "bincode", derive(bincode::Encode, bincode::Decode))]
#[cfg_attr(feature = "bake", derive(databake::Bake), databake(path = types))]
pub enum AbilityId {
    P(AbilityName),
    Q(AbilityName),
    W(AbilityName),
    E(AbilityName),
    R(AbilityName),
}

impl core::fmt::Display for AbilityId {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        let name: &'static str = self.ability_name().into();
        let name = match self.ability_name() {
            AbilityName::Void => "",
            _ => name.strip_prefix('_').unwrap_or(name),
        };

        write!(f, "{}{name}", self.as_char())
    }
}

/// A text that isn't a key followed by an [`AbilityName`], see [`AbilityId`]
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct ParseAbilityIdError;

impl core::fmt::Display for ParseAbilityIdError {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.write_str("not an ability id, such as `Q`, `Q1` or `EMin`")
    }
}

impl core::str::FromStr for AbilityId {
    type Err = ParseAbilityIdError;

    fn from_str(text: &str) -> Result<Self, Self::Err> {
        let mut chars = text.chars();
        let key = chars
            .next()
            .and_then(|c| Key::try_from(c).ok())
            .ok_or(ParseAbilityIdError)?;

        let rest = chars.as_str();

        let name = match rest.as_bytes().first() {
            None => AbilityName::Void,
            // Names that start with a digit lost their underscore
            Some(b'0'..=b'9') => {
                let mut buffer = [0u8; 16];
                let named = buffer
                    .get_mut(..rest.len() + 1)
                    .ok_or(ParseAbilityIdError)?;

                named[0] = b'_';
                named[1..].copy_from_slice(rest.as_bytes());

                core::str::from_utf8(named)
                    .ok()
                    .and_then(|named| named.parse().ok())
                    .ok_or(ParseAbilityIdError)?
            }
            // `Void` is written as nothing, and `_1` as `1`
            Some(_) if rest == "Void" || rest.starts_with('_') => return Err(ParseAbilityIdError),
            Some(_) => rest.parse().map_err(|_| ParseAbilityIdError)?,
        };

        Ok(Self::from_key_fn(key)(name))
    }
}

#[cfg(feature = "serde")]
impl serde::Serialize for AbilityId {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.collect_str(self)
    }
}

#[cfg(feature = "serde")]
impl<'de> serde::Deserialize<'de> for AbilityId {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        struct Visitor;

        impl serde::de::Visitor<'_> for Visitor {
            type Value = AbilityId;

            fn expecting(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
                f.write_str("an ability id, such as `Q`, `Q1` or `EMin`")
            }

            fn visit_str<E: serde::de::Error>(self, text: &str) -> Result<AbilityId, E> {
                text.parse()
                    .map_err(|_| E::invalid_value(serde::de::Unexpected::Str(text), &self))
            }
        }

        deserializer.deserialize_str(Visitor)
    }
}

/// Every text form, as a union of string literals
#[cfg(feature = "ts")]
impl ts_rs::TS for AbilityId {
    type WithoutGenerics = Self;
    type OptionInnerType = Self;

    fn name(_: &ts_rs::Config) -> String {
        "AbilityId".into()
    }

    fn inline(_: &ts_rs::Config) -> String {
        let names = <AbilityName as strum::IntoEnumIterator>::iter().collect::<Vec<_>>();

        [Key::P, Key::Q, Key::W, Key::E, Key::R]
            .into_iter()
            .flat_map(|key| {
                names
                    .iter()
                    .map(move |&name| AbilityId::from_key_fn(key)(name))
            })
            .map(|id| format!("{:?}", id.to_string()))
            .collect::<Vec<_>>()
            .join(" | ")
    }

    fn decl(cfg: &ts_rs::Config) -> String {
        format!("type AbilityId = {};", Self::inline(cfg))
    }

    fn decl_concrete(cfg: &ts_rs::Config) -> String {
        Self::decl(cfg)
    }

    fn output_path() -> Option<std::path::PathBuf> {
        Some("AbilityId.ts".into())
    }
}

impl From<Key> for AbilityId {
    fn from(value: Key) -> Self {
        AbilityId::from_key_fn(value)(AbilityName::Void)
    }
}

impl From<AbilityId> for Key {
    fn from(value: AbilityId) -> Self {
        value.as_key()
    }
}

impl AbilityId {
    pub const fn const_eq(self, other: AbilityId) -> bool {
        unsafe {
            let a: [u8; 2] = core::mem::transmute(self);
            let b: [u8; 2] = core::mem::transmute(other);
            a[0] == b[0] && a[1] == b[1]
        }
    }

    pub const fn setter(&self) -> fn(AbilityName) -> Self {
        match self {
            AbilityId::P(_) => AbilityId::P,
            AbilityId::Q(_) => AbilityId::Q,
            AbilityId::W(_) => AbilityId::W,
            AbilityId::E(_) => AbilityId::E,
            AbilityId::R(_) => AbilityId::R,
        }
    }

    pub const fn from_key_fn(key: Key) -> fn(AbilityName) -> Self {
        match key {
            Key::P => AbilityId::P,
            Key::Q => AbilityId::Q,
            Key::W => AbilityId::W,
            Key::E => AbilityId::E,
            Key::R => AbilityId::R,
        }
    }

    pub const fn as_key(&self) -> Key {
        match self {
            AbilityId::P(_) => Key::P,
            AbilityId::Q(_) => Key::Q,
            AbilityId::W(_) => Key::W,
            AbilityId::E(_) => Key::E,
            AbilityId::R(_) => Key::R,
        }
    }

    pub const fn as_char(&self) -> char {
        self.as_key().as_char()
    }

    pub const fn ability_name(&self) -> AbilityName {
        match self {
            AbilityId::P(v) => *v,
            AbilityId::Q(v) => *v,
            AbilityId::W(v) => *v,
            AbilityId::E(v) => *v,
            AbilityId::R(v) => *v,
        }
    }
}

#[derive(Clone, Copy, Debug, Hash, PartialEq, PartialOrd)]
#[cfg_attr(feature = "serde", derive(serde::Deserialize, serde::Serialize))]
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
#[cfg_attr(feature = "bincode", derive(bincode::Encode))]
#[cfg_attr(feature = "bake", derive(databake::Bake), databake(path = types))]
pub enum ComboElement {
    Ability(AbilityId),
    Attack,
}

#[derive(
    Clone,
    Copy,
    Debug,
    Eq,
    Hash,
    Ord,
    PartialEq,
    PartialOrd,
    strum::EnumIter,
    strum::EnumString,
    strum::Display,
    strum::VariantNames,
    strum::IntoStaticStr,
    strum::FromRepr,
)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
#[cfg_attr(feature = "bincode", derive(bincode::Encode, bincode::Decode))]
#[repr(u8)]
#[cfg_attr(feature = "bake", derive(databake::Bake), databake(path = types))]
pub enum AbilityName {
    Void,
    _1,
    _2,
    _3,
    _4,
    _5,
    _6,
    _7,
    _8,
    Min,
    _1Min,
    _2Min,
    _3Min,
    _4Min,
    _5Min,
    _6Min,
    _7Min,
    _8Min,
    Max,
    _1Max,
    _2Max,
    _3Max,
    _4Max,
    _5Max,
    _6Max,
    _7Max,
    _8Max,
    Mega,
    Minion,
    Minion1,
    Minion2,
    Minion3,
    MinionMax,
    Monster,
    Monster1,
    Monster2,
    Monster3,
    Monster4,
    MonsterMax,
}

impl AbilityName {
    pub const JMP: u8 = Self::Min as u8;

    pub const fn short(&self) -> &'static str {
        match self {
            Self::Void => "",
            Self::_1 => "1",
            Self::_2 => "2",
            Self::_3 => "3",
            Self::_4 => "4",
            Self::_5 => "5",
            Self::_6 => "6",
            Self::_7 => "7",
            Self::_8 => "8",
            Self::Min => "min",
            Self::_1Min => "1min",
            Self::_2Min => "2min",
            Self::_3Min => "3min",
            Self::_4Min => "4min",
            Self::_5Min => "5min",
            Self::_6Min => "6min",
            Self::_7Min => "7min",
            Self::_8Min => "8min",
            Self::Max => "max",
            Self::_1Max => "1max",
            Self::_2Max => "2max",
            Self::_3Max => "3max",
            Self::_4Max => "4max",
            Self::_5Max => "5max",
            Self::_6Max => "6max",
            Self::_7Max => "7max",
            Self::_8Max => "8max",
            Self::Mega => "mega",
            Self::Minion => "c",
            Self::Minion1 => "c1",
            Self::Minion2 => "c2",
            Self::Minion3 => "c3",
            Self::MinionMax => "cmax",
            Self::Monster => "m",
            Self::Monster1 => "m1",
            Self::Monster2 => "m2",
            Self::Monster3 => "m3",
            Self::Monster4 => "m4",
            Self::MonsterMax => "mmax",
        }
    }

    pub const fn cast_max(&self) -> Self {
        let byte = *self as u8;
        assert!(byte < Self::Mega as u8 - 1);

        match byte >= Self::Max as u8 {
            true => *self,
            false if byte < Self::Min as u8 => Self::from_repr(byte + (Self::JMP << 1)).unwrap(),
            false => Self::from_repr(byte + Self::JMP).unwrap(),
        }
    }

    pub const fn cast_min(&self) -> Self {
        Self::from_repr(self.cast_max() as u8 - Self::JMP).unwrap()
    }
}
