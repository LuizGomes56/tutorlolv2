//! Mirrors [`crate::calculator`]
use super::{from_js, model::OutputGame};
use crate::model::OwnedInputGame;
use wasm_bindgen::prelude::*;

/// See [`crate::calculator::calculator`]. A combo it rejects is dropped
#[wasm_bindgen(js_namespace = calculator)]
pub fn calculator(
    #[wasm_bindgen(unchecked_param_type = "OwnedInputGame")] game: JsValue,
) -> Result<OutputGame, JsValue> {
    let game = from_js::<OwnedInputGame>(game)?;

    Ok(OutputGame::from(game.calculate()))
}
