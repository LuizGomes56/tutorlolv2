// The TypeScript declarations of `ts` are written on the host, with std
#![cfg_attr(not(feature = "ts"), no_std)]
#![allow(clippy::missing_transmute_annotations)]

extern crate alloc;

/// Shared binary serialization settings; callers may add decoding size limits.
#[cfg(feature = "bincode")]
pub const BINCODE_CONFIG: bincode::config::Configuration = bincode::config::standard();

mod ability;
mod attack_speed_ratio;
mod ctx;
mod damage;
mod entity;
mod fixed;
mod game;
mod metadata;
mod stats;

#[cfg(feature = "yew")]
pub mod yew;

pub use {
    ability::*, attack_speed_ratio::*, ctx::*, damage::*, entity::*, fixed::*, game::*,
    metadata::*, stats::*,
};

use alloc::string::String;
use core::{fmt::Display, str::FromStr};
use strum::EnumCount;

/// What is left of a name after dropping its case, spaces and punctuation, as `kaisa` for
/// `Kai'Sa` and `KAI SA`. The build script stores the names of champions, items and runes
/// this way, and `from_name` converts what it is given, so both must use this function
pub fn name_key(name: &str) -> String {
    // Through uppercase first, since lowercase alone keeps apart letters that are the
    // same one in uppercase: `ß` and `SS`, or `σ` and `ς`
    name.chars()
        .flat_map(char::to_uppercase)
        .flat_map(char::to_lowercase)
        .filter(|c| c.is_alphanumeric())
        .collect()
}

// Keep the existing string error type when deriving parsers.
type ParseError = &'static str;
