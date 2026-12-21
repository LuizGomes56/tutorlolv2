//! Mirrors [`crate::model`]
//!
//! The views of Rust borrow the result. Here each holds a shared reference to it
//! and the row it shows, so a view still works after its [`OutputGame`] is freed
use super::{from_js, to_js};
use crate::{L_MSTR, Monster, model};
use alloc::{rc::Rc, vec::Vec};
use wasm_bindgen::prelude::*;

/// See [`crate::model::OutputGame`]
#[wasm_bindgen(js_namespace = model)]
pub struct OutputGame(Rc<model::OutputGame>);

impl From<model::OutputGame> for OutputGame {
    fn from(game: model::OutputGame) -> Self {
        Self(Rc::new(game))
    }
}

#[wasm_bindgen(js_namespace = model)]
impl OutputGame {
    /// The whole result as a plain object
    pub fn to_json(&self) -> Result<JsValue, JsValue> {
        to_js(&*self.0)
    }

    /// See [`crate::model::OutputGame::current_player`]
    #[wasm_bindgen(getter, unchecked_return_type = "OutputCurrentPlayer")]
    pub fn current_player(&self) -> Result<JsValue, JsValue> {
        to_js(&self.0.current_player)
    }

    /// See [`crate::model::OutputGame::enemies`]
    #[wasm_bindgen(getter, unchecked_return_type = "OutputEnemy[]")]
    pub fn enemies(&self) -> Result<JsValue, JsValue> {
        to_js(&self.0.enemies)
    }

    /// See [`crate::model::OutputGame::tower_damages`]
    #[wasm_bindgen(getter)]
    pub fn tower_damages(&self) -> Vec<i32> {
        self.0.tower_damages.to_vec()
    }

    /// See [`crate::model::OutputGame::items_meta`]
    #[wasm_bindgen(getter, unchecked_return_type = "TypeMetadata<ItemId>[]")]
    pub fn items_meta(&self) -> Result<JsValue, JsValue> {
        to_js(&self.0.items_meta)
    }

    /// See [`crate::model::OutputGame::runes_meta`]
    #[wasm_bindgen(getter, unchecked_return_type = "TypeMetadata<RuneId>[]")]
    pub fn runes_meta(&self) -> Result<JsValue, JsValue> {
        to_js(&self.0.runes_meta)
    }

    /// See [`crate::model::OutputGame::combo`]
    #[wasm_bindgen(getter, unchecked_return_type = "ComboStep[]")]
    pub fn combo(&self) -> Result<JsValue, JsValue> {
        to_js(&self.0.combo)
    }

    /// See [`crate::model::OutputGame::monster_level`]
    pub fn monster_level(&self) -> u8 {
        self.0.monster_level()
    }

    /// See [`crate::model::OutputGame::enemy_view`]
    pub fn enemy_view(&self, e: usize) -> Option<DamageView> {
        (e < self.0.enemies.len()).then(|| self.view(L_MSTR + e))
    }

    /// See [`crate::model::OutputGame::monster_view`]
    pub fn monster_view(
        &self,
        #[wasm_bindgen(unchecked_param_type = "Monster")] monster: JsValue,
    ) -> Result<DamageView, JsValue> {
        Ok(self.view(from_js::<Monster>(monster)? as usize))
    }

    /// See [`crate::model::OutputGame::enemy_combo`]
    pub fn enemy_combo(&self, e: usize) -> Option<ComboView> {
        self.0.enemy_combo(e).map(|_| self.combo_view(L_MSTR + e))
    }

    /// See [`crate::model::OutputGame::monster_combo`]
    pub fn monster_combo(
        &self,
        #[wasm_bindgen(unchecked_param_type = "Monster")] monster: JsValue,
    ) -> Result<Option<ComboView>, JsValue> {
        let monster = from_js::<Monster>(monster)?;

        Ok(self
            .0
            .monster_combo(monster)
            .map(|_| self.combo_view(monster as usize)))
    }

    /// See [`crate::model::OutputGame::tower_damage`]
    pub fn tower_damage(&self, bulwark_stacks: usize) -> Option<i32> {
        self.0.tower_damage(bulwark_stacks)
    }
}

impl OutputGame {
    fn view(&self, row: usize) -> DamageView {
        DamageView {
            game: self.0.clone(),
            row,
        }
    }

    fn combo_view(&self, row: usize) -> ComboView {
        ComboView {
            game: self.0.clone(),
            row,
        }
    }
}

/// See [`crate::model::DamageView`]
#[wasm_bindgen(js_namespace = model)]
pub struct DamageView {
    game: Rc<model::OutputGame>,
    /// Monsters first, then enemies, as in [`crate::model::DamageTable`]
    row: usize,
}

impl DamageView {
    fn get(&self) -> model::DamageView<'_> {
        match self.row.checked_sub(L_MSTR) {
            Some(e) => self
                .game
                .enemy_view(e)
                .expect("rows are checked on creation"),
            None => self
                .game
                .monster_view(Monster::from_repr(self.row as u8).expect("a monster row")),
        }
    }
}

#[wasm_bindgen(js_namespace = model)]
impl DamageView {
    /// See [`crate::model::DamageView::attacks`]
    #[wasm_bindgen(unchecked_return_type = "Attacks")]
    pub fn attacks(&self) -> Result<JsValue, JsValue> {
        to_js(&self.get().attacks())
    }

    /// See [`crate::model::DamageView::ctx`]
    #[wasm_bindgen(unchecked_return_type = "Ctx")]
    pub fn ctx(&self) -> Result<JsValue, JsValue> {
        to_js(&self.get().ctx())
    }

    /// See [`crate::model::DamageView::sum`]
    pub fn sum(&self) -> i32 {
        self.get().sum()
    }

    /// See [`crate::model::DamageView::abilities`]
    #[wasm_bindgen(unchecked_return_type = "Labeled<AbilityId, number>[]")]
    pub fn abilities(&self) -> Result<JsValue, JsValue> {
        to_js(&self.get().abilities().collect::<Vec<_>>())
    }

    /// See [`crate::model::DamageView::ability`]
    pub fn ability(
        &self,
        #[wasm_bindgen(unchecked_param_type = "AbilityId")] ability_id: JsValue,
    ) -> Result<Option<i32>, JsValue> {
        Ok(self.get().ability(from_js(ability_id)?))
    }

    /// See [`crate::model::DamageView::items`]
    #[wasm_bindgen(unchecked_return_type = "Labeled<ItemId, RangeDamage>[]")]
    pub fn items(&self) -> Result<JsValue, JsValue> {
        to_js(&self.get().items().collect::<Vec<_>>())
    }

    /// See [`crate::model::DamageView::item`]
    #[wasm_bindgen(unchecked_return_type = "RangeDamage | undefined")]
    pub fn item(
        &self,
        #[wasm_bindgen(unchecked_param_type = "ItemId")] item_id: JsValue,
    ) -> Result<JsValue, JsValue> {
        to_js(&self.get().item(from_js(item_id)?))
    }

    /// See [`crate::model::DamageView::runes`]
    #[wasm_bindgen(unchecked_return_type = "Labeled<RuneId, RangeDamage>[]")]
    pub fn runes(&self) -> Result<JsValue, JsValue> {
        to_js(&self.get().runes().collect::<Vec<_>>())
    }

    /// See [`crate::model::DamageView::rune`]
    #[wasm_bindgen(unchecked_return_type = "RangeDamage | undefined")]
    pub fn rune(
        &self,
        #[wasm_bindgen(unchecked_param_type = "RuneId")] rune_id: JsValue,
    ) -> Result<JsValue, JsValue> {
        to_js(&self.get().rune(from_js(rune_id)?))
    }
}

/// See [`crate::model::ComboView`]
#[wasm_bindgen(js_namespace = model)]
pub struct ComboView {
    game: Rc<model::OutputGame>,
    /// Monsters first, then enemies, as in [`crate::model::DamageTable`]
    row: usize,
}

impl ComboView {
    fn get(&self) -> model::ComboView<'_> {
        match self.row.checked_sub(L_MSTR) {
            Some(e) => self.game.enemy_combo(e),
            None => self
                .game
                .monster_combo(Monster::from_repr(self.row as u8).expect("a monster row")),
        }
        .expect("rows are checked on creation")
    }
}

#[wasm_bindgen(js_namespace = model)]
impl ComboView {
    /// See [`crate::model::ComboView::total`]
    pub fn total(&self) -> i32 {
        self.get().total()
    }

    /// See [`crate::model::ComboView::final_health`]
    pub fn final_health(&self) -> i32 {
        self.get().final_health()
    }

    /// See [`crate::model::ComboView::steps`]
    #[wasm_bindgen(unchecked_return_type = "[ComboStep, number][]")]
    pub fn steps(&self) -> Result<JsValue, JsValue> {
        to_js(&self.get().steps().collect::<Vec<_>>())
    }

    /// See [`crate::model::ComboView::kill_step`]
    #[wasm_bindgen(unchecked_return_type = "[number, ComboStep] | undefined")]
    pub fn kill_step(&self) -> Result<JsValue, JsValue> {
        to_js(&self.get().kill_step())
    }
}
