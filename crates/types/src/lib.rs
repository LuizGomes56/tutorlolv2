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
mod name_key;
mod stats;

#[cfg(feature = "yew")]
pub mod yew;

pub use {
    ability::*, attack_speed_ratio::*, ctx::*, damage::*, entity::*, fixed::*, game::*,
    metadata::*, name_key::*, stats::*,
};

use core::{fmt::Display, str::FromStr};
use strum::EnumCount;

// Keep the existing string error type when deriving parsers.
type ParseError = &'static str;
