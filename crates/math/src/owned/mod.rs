//! Owned, JavaScript-friendly versions of this crate's API, exported with
//! wasm-bindgen. Each item sits in the `js_namespace` of the module it mirrors,
//! so `math::calculator::calculator` is `calculator.calculator` in JavaScript.
//!
//! Values without methods cross as plain objects through serde, typed by
//! TypeScript interfaces. Values with methods, or that borrow in Rust, are
//! classes wrapping an owned copy.

pub mod calculator;
pub mod model;

use wasm_bindgen::{JsValue, prelude::wasm_bindgen};

// Step 2 generates these from the Rust types
#[wasm_bindgen(typescript_custom_section)]
const INTERFACES: &str = "export type OwnedInputGame = unknown;";

/// Reads a plain JavaScript object into `T`
fn from_js<T: serde::de::DeserializeOwned>(value: JsValue) -> Result<T, JsValue> {
    serde_wasm_bindgen::from_value(value).map_err(Into::into)
}

/// Writes `value` as a plain JavaScript object
fn to_js<T: serde::Serialize>(value: &T) -> Result<JsValue, JsValue> {
    serde_wasm_bindgen::to_value(value).map_err(Into::into)
}
