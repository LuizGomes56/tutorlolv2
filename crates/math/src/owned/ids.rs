//! Static data of the ids, which cross as their names: `ChampionId::Lux.abilities()`
//! is `ChampionId.abilities("Lux")` in JavaScript. A name that isn't an id throws

/// A module of functions in the `js_namespace` of an id, one per method of it,
/// named after the id in snake case.
///
/// Each method is written as `fn name(argument: "TsType") -> Return;`. wasm-bindgen
/// takes only literal strings in its attributes, so TypeScript types are strings.
/// Arguments are read with serde into the type the method takes. A quoted return
/// type is written with serde, and a bare one, as `u16`, is returned as it is.
///
/// Docs of a method are written as `#[doc = "..."]`: a `///` comment passes
/// through the macro as a raw string, which wasm-bindgen copies with its `r"`
macro_rules! ids {
    ($(
        $(#[$doc:meta])*
        $id:ident = $id_ts:literal, variants: $variants_ts:literal {
            $(
                $(#[$attr:meta])*
                fn $name:ident($($arg:ident: $arg_ts:literal),* $(,)?) -> $ret:tt;
            )*
        }
    )*) => {pastey::paste! {$(
        $(#[$doc])*
        #[doc = "\n\nMirrors the methods of [`crate::" $id "`]"]
        pub mod [<$id:snake>] {
            use crate::{
                $id,
                owned::{from_js, to_js},
            };
            use wasm_bindgen::prelude::*;

            #[doc = "Every id, as `<" $id " as strum::VariantNames>::VARIANTS`"]
            #[wasm_bindgen(js_namespace = $id, unchecked_return_type = $variants_ts)]
            pub fn variants() -> Result<JsValue, JsValue> {
                to_js(&<$id as strum::VariantNames>::VARIANTS)
            }

            $(
                ids!(@fn $id, $id_ts, [
                    $(#[$attr])*
                    #[doc = "See [`" $id "::" $name "`]"]
                ] $name($($arg: $arg_ts),*) -> $ret);
            )*
        }
    )*}};

    (@fn $id:ident, $id_ts:literal, [$(#[$attr:meta])*] $name:ident($($arg:ident: $arg_ts:literal),*) -> $ret:literal) => {
        $(#[$attr])*
        #[wasm_bindgen(js_namespace = $id, unchecked_return_type = $ret)]
        pub fn $name(
            #[wasm_bindgen(unchecked_param_type = $id_ts)] id: JsValue,
            $(#[wasm_bindgen(unchecked_param_type = $arg_ts)] $arg: JsValue),*
        ) -> Result<JsValue, JsValue> {
            to_js(&from_js::<$id>(id)?.$name($(from_js($arg)?),*))
        }
    };

    (@fn $id:ident, $id_ts:literal, [$(#[$attr:meta])*] $name:ident($($arg:ident: $arg_ts:literal),*) -> $ret:ty) => {
        $(#[$attr])*
        #[wasm_bindgen(js_namespace = $id)]
        pub fn $name(
            #[wasm_bindgen(unchecked_param_type = $id_ts)] id: JsValue,
            $(#[wasm_bindgen(unchecked_param_type = $arg_ts)] $arg: JsValue),*
        ) -> Result<$ret, JsValue> {
            Ok(from_js::<$id>(id)?.$name($(from_js($arg)?),*))
        }
    };
}

ids! {
    ChampionId = "ChampionId", variants: "ChampionId[]" {
        fn name() -> "string";
        fn abilities() -> "TypeMetadata<AbilityId>[]";
        fn number_of_abilities() -> usize;
        fn index_of_ability(ability_id: "AbilityId") -> "number | undefined";
        fn stats() -> "WikiStats";
        fn stats_on(game_map: "GameMap") -> "WikiStats";
        fn map_stats(game_map: "GameMap") -> "MapStats | undefined";
        #[doc = "`level` is 1 or more"]
        fn base_stats(level: "number", is_mega_gnar: "boolean") -> "BasicStats";
        fn avg_stacks(game_time: "number") -> f32;
        fn adaptive_type() -> "AdaptiveType";
        fn attack_type() -> "AttackType";
        fn positions() -> "Position[]";
        fn main_position() -> "Position";
        fn recommended_items(position: "Position") -> "ItemId[]";
        fn recommended_runes(position: "Position") -> "RuneId[]";
    }

    ItemId = "ItemId", variants: "ItemId[]" {
        fn name() -> "string";
        fn riot_id() -> u32;
        fn metadata() -> "TypeMetadata<ItemId>";
        fn damage_type() -> "DamageType";
        fn deals_damage() -> bool;
        fn deals_max_damage() -> bool;
        fn stats() -> "[StatName, number][]";
        fn stats_on(game_map: "GameMap") -> "[StatName, number][]";
        fn has_stat(stat_name: "StatName") -> bool;
        fn price() -> u16;
        fn gold_value() -> f32;
        fn gold_efficiency() -> f32;
        fn item_score() -> u8;
        fn tier() -> u8;
        fn purchasable() -> bool;
        fn is_siml() -> bool;
        fn maps() -> "GameMap[]";
        fn has_map(game_map: "GameMap") -> bool;
        fn builds_from() -> "ItemId[]";
        #[doc = "Its data exists only with the `yew` or `formula-docs` features"]
        #[cfg(any(feature = "yew", feature = "formula-docs"))]
        fn builds_into() -> "ItemId[]";
    }

    RuneId = "RuneId", variants: "RuneId[]" {
        fn name() -> "string";
        fn riot_id() -> u32;
        fn metadata() -> "TypeMetadata<RuneId>";
        fn damage_type() -> "DamageType";
        fn deals_damage() -> bool;
        fn deals_max_damage() -> bool;
    }
}
