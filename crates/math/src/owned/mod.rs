//! Owned, JavaScript-friendly versions of this crate's API, exported with
//! wasm-bindgen. Each item sits in the `js_namespace` of the module it mirrors,
//! so `math::calculator::calculator` is `calculator.calculator` in JavaScript.
//!
//! Values without methods cross as plain objects through serde, typed by
//! TypeScript interfaces. Values with methods, or that borrow in Rust, are
//! classes wrapping an owned copy.

pub mod calculator;
pub mod error;
pub mod ids;
pub mod model;
pub mod realtime;

use wasm_bindgen::{JsValue, prelude::wasm_bindgen};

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
}

/// Reads an id given either as itself, as `"Ahri"`, or as any object with an
/// `id`, as the class `Champion`, so methods take either
fn from_js_id<T: serde::de::DeserializeOwned>(value: JsValue) -> Result<T, error::Error> {
    use wasm_bindgen::JsCast;

    match value.is_object() {
        true => from_js(value.unchecked_into::<WithId>().id()),
        false => from_js(value),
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
