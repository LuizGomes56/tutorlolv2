//! Classes over the ids and monsters: `ChampionId::Lux.abilities()` is
//! `Champion.of("Lux").abilities()` in JavaScript. Inputs and outputs hold ids
//! as their names, as `"Lux"`, which `.id` gives back

/// A class over an id, with a method per method of it.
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
        $class:ident($id:ident = $id_ts:literal) {
            $(
                $(#[$attr:meta])*
                fn $name:ident($($arg:ident: $arg_ts:literal),* $(,)?) -> $ret:tt;
            )*
        }
    )*) => {pastey::paste! {$(
        $(#[$doc])*
        #[doc = "\n\nMirrors the methods of [`crate::" $id "`]"]
        #[wasm_bindgen]
        #[derive(Clone, Copy)]
        pub struct $class(pub(crate) crate::$id);

        #[wasm_bindgen]
        impl $class {
            #[doc = "Throws when `id` is not one"]
            pub fn of(#[wasm_bindgen(unchecked_param_type = $id_ts)] id: JsValue) -> Result<$class, Error> {
                Ok(Self(from_js(id)?))
            }

            #[doc = "Every one, as `<" $id " as strum::VariantArray>::VARIANTS`"]
            pub fn variants() -> Vec<$class> {
                <crate::$id as strum::VariantArray>::VARIANTS.iter().map(|&id| Self(id)).collect()
            }

            #[doc = "The id, as inputs and outputs hold it"]
            #[wasm_bindgen(getter, unchecked_return_type = $id_ts)]
            pub fn id(&self) -> Result<JsValue, Error> {
                to_js(&self.0)
            }

            #[doc = "The id, so that `JSON.stringify` writes it as inputs hold it"]
            #[wasm_bindgen(js_name = toJSON, unchecked_return_type = $id_ts)]
            pub fn to_json(&self) -> Result<JsValue, Error> {
                to_js(&self.0)
            }

            #[doc = "The id"]
            #[wasm_bindgen(js_name = toString)]
            pub fn to_string(&self) -> String {
                <crate::$id as strum::VariantNames>::VARIANTS[self.0 as usize].into()
            }
        }

        $(
            ids!(@fn $class, [
                $(#[$attr])*
                #[doc = "See [`crate::" $id "::" $name "`]"]
            ] $name($($arg: $arg_ts),*) -> $ret);
        )*
    )*}};

    (@fn $class:ident, [$(#[$attr:meta])*] $name:ident($($arg:ident: $arg_ts:literal),*) -> $ret:literal) => {
        #[wasm_bindgen]
        impl $class {
            $(#[$attr])*
            #[wasm_bindgen(unchecked_return_type = $ret)]
            pub fn $name(&self, $(#[wasm_bindgen(unchecked_param_type = $arg_ts)] $arg: JsValue),*) -> Result<JsValue, Error> {
                to_js(&self.0.$name($(from_js($arg)?),*))
            }
        }
    };

    (@fn $class:ident, [$(#[$attr:meta])*] $name:ident($($arg:ident: $arg_ts:literal),*) -> $ret:ty) => {
        #[wasm_bindgen]
        impl $class {
            $(#[$attr])*
            pub fn $name(&self, $(#[wasm_bindgen(unchecked_param_type = $arg_ts)] $arg: JsValue),*) -> Result<$ret, Error> {
                Ok(self.0.$name($(from_js($arg)?),*))
            }
        }
    };
}

use super::error::{Error, ErrorKind};
use super::{ctx_from_js, from_js, from_js_id, to_js};
use alloc::{string::String, vec::Vec};
use wasm_bindgen::prelude::*;

ids! {
    #[doc = "One champion"]
    Champion(ChampionId = "ChampionId") {
        fn name() -> "string";
        fn abilities() -> "TypeMetadata<AbilityId>[]";
        fn number_of_abilities() -> usize;
        fn index_of_ability(ability_id: "AbilityId") -> "number | undefined";
        #[doc = "They deal no damage: only a combo may list them"]
        fn buffs() -> "AbilityId[]";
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
    }

    #[doc = "One item"]
    Item(ItemId = "ItemId") {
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
    }

    #[doc = "One rune"]
    Rune(RuneId = "RuneId") {
        fn name() -> "string";
        fn riot_id() -> u32;
        fn metadata() -> "TypeMetadata<RuneId>";
        fn damage_type() -> "DamageType";
        fn deals_damage() -> bool;
        fn deals_max_damage() -> bool;
    }

    #[doc = "One monster: a jungle camp, an epic monster or a minion"]
    Monster(Monster = "MonsterId") {
        fn name() -> "string";
        #[doc = "Starting levels, such as level 11 of Baron Nashor, are ignored and clamp the value instead"]
        fn stats(level: "number") -> "SimpleStats";
    }
}

// Methods outside the pattern of `ids!`: by name, static, or returning classes

/// Wraps each id of `ids` in its class
fn classes<Id: Copy, Class>(ids: &[Id], class: fn(Id) -> Class) -> Vec<Class> {
    ids.iter().map(|&id| class(id)).collect()
}

#[wasm_bindgen]
impl Champion {
    /// The champion of a name in any language the game client uses, as
    /// `"Vex"` or `"薇可丝"`. Case, spaces and punctuation don't matter. See
    /// [`crate::ChampionId::from_name`]
    pub fn from_name(name: &str) -> Option<Champion> {
        crate::ChampionId::from_name(name).map(Self)
    }

    /// The formula of `ability` at `ctx`, as [`crate::ChampionId::eval`]: raw
    /// damage, before resistances and modifiers. `ctx` is a whole context, as
    /// `output.damages.ctx(r)` gives it, or only the fields the formula reads. Throws `UnknownAbility` when
    /// the champion has no such ability
    pub fn eval(
        &self,
        #[wasm_bindgen(unchecked_param_type = "AbilityId")] ability: JsValue,
        #[wasm_bindgen(unchecked_param_type = "Ctx | Partial<CtxFields>")] ctx: JsValue,
    ) -> Result<f32, Error> {
        let ability = from_js::<types::AbilityId>(ability)?;
        let ctx = ctx_from_js(ctx)?;

        match self.0.index_of_ability(ability) {
            Some(_) => Ok(self.0.eval(&ctx, ability)),
            None => Err(Error::new(
                ErrorKind::UnknownAbility {
                    champion: self.0,
                    ability,
                },
                format_args!("{:?} has no ability {ability}", self.0),
            )),
        }
    }

    /// As [`Champion::eval`], for a champion given as its id, its class or its
    /// name in any language the game client uses, as `"아트록스"`
    pub fn eval_ability(
        #[wasm_bindgen(unchecked_param_type = "ChampionId | Champion | string")] champion: JsValue,
        #[wasm_bindgen(unchecked_param_type = "AbilityId")] ability: JsValue,
        #[wasm_bindgen(unchecked_param_type = "Ctx | Partial<CtxFields>")] ctx: JsValue,
    ) -> Result<f32, Error> {
        let champion = match champion.as_string() {
            Some(name) => Self::from_name(&name).ok_or_else(|| {
                Error::new(
                    ErrorKind::UnknownChampion(name.clone()),
                    format_args!("no champion is named {name}"),
                )
            })?,
            None => Self(from_js_id(champion)?),
        };

        champion.eval(ability, ctx)
    }

    /// The fields of `Ctx` the formula of `ability` reads, see
    /// [`crate::ChampionId::identifiers`]. Throws `UnknownAbility` when the
    /// champion has no such ability
    #[wasm_bindgen(unchecked_return_type = "CtxVar[]")]
    pub fn identifiers(
        &self,
        #[wasm_bindgen(unchecked_param_type = "AbilityId")] ability: JsValue,
    ) -> Result<JsValue, Error> {
        let ability = from_js::<types::AbilityId>(ability)?;

        match self.0.index_of_ability(ability) {
            Some(index) => to_js(self.0.identifiers()[index]),
            None => Err(self.unknown_ability(ability)),
        }
    }

    /// The preset combos of the champion, see [`crate::ChampionId::combos`]
    #[wasm_bindgen(unchecked_return_type = "ComboElement[][]")]
    pub fn combos(&self) -> Result<JsValue, Error> {
        to_js(self.0.combos())
    }

    /// See [`crate::ChampionId::siml_items`]
    pub fn siml_items(
        &self,
        #[wasm_bindgen(unchecked_param_type = "Position")] position: JsValue,
    ) -> Result<Vec<Item>, Error> {
        Ok(classes(&self.0.siml_items(from_js(position)?), Item))
    }

    /// See [`crate::ChampionId::recommended_items`]
    pub fn recommended_items(
        &self,
        #[wasm_bindgen(unchecked_param_type = "Position")] position: JsValue,
    ) -> Result<Vec<Item>, Error> {
        Ok(classes(self.0.recommended_items(from_js(position)?), Item))
    }

    /// See [`crate::ChampionId::recommended_runes`]
    pub fn recommended_runes(
        &self,
        #[wasm_bindgen(unchecked_param_type = "Position")] position: JsValue,
    ) -> Result<Vec<Rune>, Error> {
        Ok(classes(self.0.recommended_runes(from_js(position)?), Rune))
    }
}

impl Champion {
    pub(super) fn unknown_ability(&self, ability: types::AbilityId) -> Error {
        Error::new(
            ErrorKind::UnknownAbility {
                champion: self.0,
                ability,
            },
            format_args!("{:?} has no ability {ability}", self.0),
        )
    }
}

#[wasm_bindgen]
impl Item {
    /// The item of a name in any language the game client uses. Case,
    /// spaces and punctuation don't matter. See [`crate::ItemId::from_name`]
    pub fn from_name(name: &str) -> Option<Item> {
        crate::ItemId::from_name(name).map(Self)
    }

    /// The `[minimum, maximum]` formulas at `ctx`, as [`crate::ItemId::eval`]:
    /// raw damage, before resistances and modifiers. Zero for one that deals none
    #[wasm_bindgen(unchecked_return_type = "[number, number]")]
    pub fn eval(
        &self,
        #[wasm_bindgen(unchecked_param_type = "Ctx | Partial<CtxFields>")] ctx: JsValue,
        #[wasm_bindgen(unchecked_param_type = "AttackType")] attack_type: JsValue,
    ) -> Result<JsValue, Error> {
        to_js(&self.0.eval(&ctx_from_js(ctx)?, from_js(attack_type)?))
    }

    /// The owned items buying this one consumes, as
    /// [`crate::ItemId::consume_components`]. `owned` is not changed
    pub fn consume_components(
        &self,
        #[wasm_bindgen(unchecked_param_type = "(ItemId | Item)[]")] owned: Vec<JsValue>,
    ) -> Result<Vec<Item>, Error> {
        let mut owned = owned
            .into_iter()
            .map(from_js_id)
            .collect::<Result<Vec<crate::ItemId>, _>>()?;

        Ok(classes(&self.0.consume_components(&mut owned), Item))
    }

    /// See [`crate::ItemId::builds_from`]
    pub fn builds_from(&self) -> Vec<Item> {
        classes(self.0.builds_from(), Item)
    }

    /// See [`crate::ItemId::builds_into`]
    pub fn builds_into(&self) -> Vec<Item> {
        self.0.builds_into().map(Item).collect()
    }

    /// The fields of `Ctx` the formulas read, see [`crate::ItemId::identifiers`]
    #[wasm_bindgen(unchecked_return_type = "CtxVar[]")]
    pub fn identifiers(&self) -> Result<JsValue, Error> {
        to_js(self.0.identifiers())
    }
}

#[wasm_bindgen]
impl Rune {
    /// The rune of a name in any language the game client uses. Case,
    /// spaces and punctuation don't matter. See [`crate::RuneId::from_name`]
    pub fn from_name(name: &str) -> Option<Rune> {
        crate::RuneId::from_name(name).map(Self)
    }

    /// The fields of `Ctx` the formulas read, see [`crate::RuneId::identifiers`]
    #[wasm_bindgen(unchecked_return_type = "CtxVar[]")]
    pub fn identifiers(&self) -> Result<JsValue, Error> {
        to_js(self.0.identifiers())
    }

    /// The `[minimum, maximum]` formulas at `ctx`, as [`crate::RuneId::eval`]:
    /// raw damage, before resistances and modifiers. Zero for one that deals none
    #[wasm_bindgen(unchecked_return_type = "[number, number]")]
    pub fn eval(
        &self,
        #[wasm_bindgen(unchecked_param_type = "Ctx | Partial<CtxFields>")] ctx: JsValue,
        #[wasm_bindgen(unchecked_param_type = "AttackType")] attack_type: JsValue,
    ) -> Result<JsValue, Error> {
        to_js(&self.0.eval(&ctx_from_js(ctx)?, from_js(attack_type)?))
    }
}

#[wasm_bindgen]
impl Monster {
    /// See [`crate::Monster::level`]
    pub fn level(
        #[wasm_bindgen(unchecked_param_type = "number[]")] levels: JsValue,
    ) -> Result<u8, Error> {
        Ok(crate::Monster::level(from_js::<Vec<u8>>(levels)?))
    }

    /// See [`crate::Monster::game_time`]
    pub fn game_time(level: u8) -> f32 {
        crate::Monster::game_time(level)
    }

    /// See [`crate::Monster::minion_upgrades`]
    pub fn minion_upgrades(level: u8) -> u32 {
        crate::Monster::minion_upgrades(level)
    }
}
