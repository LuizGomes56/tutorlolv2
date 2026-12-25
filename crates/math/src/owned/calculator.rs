//! Mirrors [`crate::calculator`]
use super::error::Error;
use super::{from_js, model::OutputGame};
use crate::model::{ComboStep, OwnedInputGame};
use alloc::boxed::Box;
use wasm_bindgen::prelude::*;

/// See [`crate::calculator::calculator`]. A combo it rejects is dropped
#[wasm_bindgen(js_namespace = calculator)]
pub fn calculator(
    #[wasm_bindgen(unchecked_param_type = "OwnedInputGame")] game: JsValue,
) -> Result<OutputGame, Error> {
    let game = from_js::<OwnedInputGame>(game)?;

    Ok(OutputGame::from(game.calculate()))
}

/// Builds the game the calculator reads, with the options of
/// [`crate::model::OwnedInputGame`]. Each `with_` method takes the builder and
/// returns a new one, so the builder it was called on can't be used again
#[wasm_bindgen(js_namespace = calculator)]
pub struct Calculator(OwnedInputGame);

#[wasm_bindgen(js_class = Calculator, js_namespace = calculator)]
impl Calculator {
    #[wasm_bindgen(constructor)]
    pub fn new(
        #[wasm_bindgen(unchecked_param_type = "OwnedInputGame")] game: JsValue,
    ) -> Result<Calculator, Error> {
        Ok(Self(from_js(game)?))
    }

    /// See [`crate::model::OwnedInputGame::with_combo`]
    pub fn with_combo(
        self,
        #[wasm_bindgen(unchecked_param_type = "ComboStep[]")] combo: JsValue,
    ) -> Result<Calculator, Error> {
        Ok(Self(self.0.with_combo(from_js::<Box<[ComboStep]>>(combo)?)))
    }

    /// See [`crate::model::OwnedInputGame::with_map`]
    pub fn with_map(
        self,
        #[wasm_bindgen(unchecked_param_type = "GameMap")] game_map: JsValue,
    ) -> Result<Calculator, Error> {
        Ok(Self(self.0.with_map(from_js(game_map)?)))
    }

    /// See [`crate::model::OwnedInputGame::with_monsters`]
    pub fn with_monsters(self, monsters: bool) -> Calculator {
        Self(self.0.with_monsters(monsters))
    }

    /// See [`crate::model::OwnedInputGame::calculate`]. A combo it rejects is dropped
    pub fn calculate(&self) -> OutputGame {
        OutputGame::from(self.0.calculate())
    }

    /// See [`crate::model::OwnedInputGame::calculate_with_combo`]. A combo it
    /// rejects is thrown
    pub fn calculate_with_combo(&self) -> Result<OutputGame, Error> {
        Ok(OutputGame::from(self.0.calculate_with_combo()?))
    }
}
