//! Owned, JavaScript-friendly versions of this crate's API, exported with
//! wasm-bindgen. Each item sits in the `js_namespace` of the module it mirrors,
//! so `math::calculator::calculator` is `calculator.calculator` in JavaScript.
//!
//! Values without methods cross as plain objects through serde, typed by
//! TypeScript interfaces. Values with methods, or that borrow in Rust, are
//! classes wrapping an owned copy.

pub mod calculator;
#[cfg(feature = "formula-docs")]
pub mod docs;
pub mod error;
pub mod formulas;
pub mod ids;
pub mod model;
pub mod realtime;

use wasm_bindgen::{JsCast, JsValue, prelude::wasm_bindgen};

/// The types of the plain objects, generated from the Rust types by
/// `crates/math-wasm/tests/declarations.rs`
#[wasm_bindgen(typescript_custom_section)]
const INTERFACES: &str = include_str!("interfaces.d.ts");

/// Reads a plain JavaScript object into `T`
fn from_js<T: serde::de::DeserializeOwned>(value: JsValue) -> Result<T, error::Error> {
    serde_wasm_bindgen::from_value(value).map_err(error::Error::invalid_input)
}

#[wasm_bindgen]
extern "C" {
    /// Any object with an `id`, as the classes of [`ids`]
    type WithId;

    #[wasm_bindgen(method, getter, structural)]
    fn id(this: &WithId) -> JsValue;

    /// Any object with `multipliers`, as a whole [`types::Ctx`]
    type WithMultipliers;

    #[wasm_bindgen(method, getter, structural)]
    fn multipliers(this: &WithMultipliers) -> JsValue;
}

/// Reads an id given either as itself, as `"Ahri"`, or as any object with an
/// `id`, as the class `Champion`, so methods take either
fn from_js_id<T: serde::de::DeserializeOwned>(value: JsValue) -> Result<T, error::Error> {
    match value.is_object() {
        true => from_js(value.unchecked_into::<WithId>().id()),
        false => from_js(value),
    }
}

/// Reads a context given either whole, as tables give it, or as some of its
/// [`types::CtxFields`], the rest taking their defaults. Only a whole context
/// has `multipliers`
fn ctx_from_js(value: JsValue) -> Result<types::Ctx, error::Error> {
    let whole = value.is_object()
        && !value
            .unchecked_ref::<WithMultipliers>()
            .multipliers()
            .is_undefined();

    match whole {
        true => from_js(value),
        false if value.is_undefined() => Ok(types::Ctx::DEFAULT),
        false => from_js::<types::CtxFields>(value).map(|fields| fields.build()),
    }
}

/// The context of `fields`: the compact fields packed, the flags set and the
/// multipliers of the resists derived. Missing fields take their defaults:
/// zero, but `level`, `1`, and `crit_damage`, `175`. See [`types::CtxFields`]
#[wasm_bindgen(unchecked_return_type = "Ctx")]
pub fn ctx(
    #[wasm_bindgen(unchecked_param_type = "Partial<CtxFields>")] fields: JsValue,
) -> Result<JsValue, error::Error> {
    to_js(&ctx_from_js(fields)?)
}

/// Every variable a formula reads, by its name in snake case, as `bonus_ad`,
/// with `map`, the mode of the map, and `target_kind`, what the target is. A
/// formula in JavaScript runs with this as its `ctx`, and the derived values here,
/// as `bonus_ad`, are those `eval` reads
#[wasm_bindgen(unchecked_return_type = "CtxVariables")]
pub fn ctx_variables(
    #[wasm_bindgen(unchecked_param_type = "Ctx | Partial<CtxFields>")] ctx: JsValue,
) -> Result<JsValue, error::Error> {
    to_js(&CtxVariables(ctx_from_js(ctx)?))
}

/// Writes every variable of a context as a field, see [`ctx_variables`]
struct CtxVariables(types::Ctx);

impl serde::Serialize for CtxVariables {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        use serde::ser::SerializeStruct;
        use strum::VariantArray;

        let vars = types::CtxVar::VARIANTS;
        let mut object = serializer.serialize_struct("CtxVariables", vars.len() + 2)?;

        for var in vars {
            object.serialize_field(var.to_snake_case(), &self.0.get(*var))?;
        }

        object.serialize_field("map", &self.0.map)?;
        object.serialize_field("target_kind", &self.0.flags.target_kind())?;
        object.end()
    }
}

/// Writes `value` as a plain JavaScript object. A `None` inside it is `null`, as
/// the TypeScript interfaces declare it, and a returned `None` is `undefined`, as
/// wasm-bindgen writes the `Option`s it returns
fn to_js<T: serde::Serialize + ?Sized>(value: &T) -> Result<JsValue, error::Error> {
    let serializer = serde_wasm_bindgen::Serializer::new().serialize_missing_as_null(true);
    let value = value.serialize(&serializer)?;

    Ok(match value.is_null() {
        true => JsValue::UNDEFINED,
        false => value,
    })
}
