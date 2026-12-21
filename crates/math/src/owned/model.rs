//! Mirrors [`crate::model`]
use super::to_js;
use wasm_bindgen::prelude::*;

/// See [`crate::model::OutputGame`]
#[wasm_bindgen(js_namespace = model)]
pub struct OutputGame(pub(crate) crate::model::OutputGame);

#[wasm_bindgen(js_namespace = model)]
impl OutputGame {
    /// The whole result as a plain object
    pub fn to_json(&self) -> Result<JsValue, JsValue> {
        to_js(&self.0)
    }

    /// See [`crate::model::OutputGame::monster_level`]
    pub fn monster_level(&self) -> u8 {
        self.0.monster_level()
    }
}
