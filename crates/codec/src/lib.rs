//! Build and render compact formula bytecode.
//!
//! This crate deliberately knows nothing about `ChampionId`, `ItemId`, `RuneId` or `CastId`.
//! Integration with those API types belongs in the consumer (`math` or a sibling crate).
//!
//! Reading and rendering need only `alloc`. Building the bytecode needs `std` and
//! the `build` feature.

#![no_std]

extern crate alloc;
#[cfg(feature = "build")]
extern crate std;

/// What `std`'s prelude would bring from `alloc`
mod prelude {
    #[allow(unused_imports)]
    pub use alloc::{
        borrow::ToOwned,
        boxed::Box,
        format,
        string::{String, ToString},
        vec,
        vec::Vec,
    };
}

#[cfg(feature = "build")]
pub mod build;
mod common;
pub mod markup;
pub mod render;

#[cfg(feature = "build")]
pub use build::{BuilderStats, CtxResolver, FormulaDbBuilder, FormulaSource, MapResolver};
pub use common::{DamageSlot, EntityKind, Error, MAGIC, ParseError, VERSION};
pub use markup::{Html, Markup, Span, Spans};
pub use render::{Bracket, Class, FormulaDb, GenericHighlighter, Highlighter, Language};
