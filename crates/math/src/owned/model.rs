//! Mirrors [`crate::model`]
//!
//! The views of Rust borrow the result. Here each holds a shared reference to it
//! and the row it shows, so a view still works after its [`OutputGame`] or
//! [`Realtime`] is freed
use super::error::Error;
use super::{
    from_js, from_js_id,
    ids::Item,
    realtime::{Frame, RiotEvent},
    to_js,
};
use crate::{ChampionId, ItemId, Monster, model};
use alloc::{rc::Rc, string::String, vec::Vec};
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
    pub fn to_json(&self) -> Result<JsValue, Error> {
        to_js(&*self.0)
    }

    /// See [`crate::model::OutputGame::damages`]
    #[wasm_bindgen(getter)]
    pub fn damages(&self) -> DamageTable {
        DamageTable(Source::Game(self.0.clone()))
    }

    /// See [`crate::model::OutputGame::current_player`]
    #[wasm_bindgen(getter, unchecked_return_type = "OutputCurrentPlayer")]
    pub fn current_player(&self) -> Result<JsValue, Error> {
        to_js(&self.0.current_player)
    }

    /// See [`crate::model::OutputGame::enemies`]
    #[wasm_bindgen(getter, unchecked_return_type = "OutputEnemy[]")]
    pub fn enemies(&self) -> Result<JsValue, Error> {
        to_js(&self.0.enemies)
    }

    /// See [`crate::model::OutputGame::tower_damages`]
    #[wasm_bindgen(getter)]
    pub fn tower_damages(&self) -> Vec<i32> {
        self.0.tower_damages.to_vec()
    }

    /// See [`crate::model::OutputGame::tower_burn`]
    #[wasm_bindgen(getter)]
    pub fn tower_burn(&self) -> i32 {
        self.0.tower_burn
    }

    /// See [`crate::model::OutputGame::items_meta`]
    #[wasm_bindgen(getter, unchecked_return_type = "TypeMetadata<ItemId>[]")]
    pub fn items_meta(&self) -> Result<JsValue, Error> {
        to_js(&self.0.items_meta)
    }

    /// See [`crate::model::OutputGame::runes_meta`]
    #[wasm_bindgen(getter, unchecked_return_type = "TypeMetadata<RuneId>[]")]
    pub fn runes_meta(&self) -> Result<JsValue, Error> {
        to_js(&self.0.runes_meta)
    }

    /// See [`crate::model::OutputGame::buffs_meta`]
    #[wasm_bindgen(getter, unchecked_return_type = "TypeMetadata<BuffId>[]")]
    pub fn buffs_meta(&self) -> Result<JsValue, Error> {
        to_js(&self.0.buffs_meta)
    }

    /// See [`crate::model::OutputGame::combo`]
    #[wasm_bindgen(getter, unchecked_return_type = "ComboStep[]")]
    pub fn combo(&self) -> Result<JsValue, Error> {
        to_js(&self.0.combo)
    }

    /// See [`crate::model::OutputGame::monster_level`]
    pub fn monster_level(&self) -> u8 {
        self.0.monster_level()
    }

    /// See [`crate::model::OutputGame::enemy_view`]
    pub fn enemy_view(&self, e: usize) -> Option<DamageView> {
        self.0
            .enemy_view(e)
            .map(|_| DamageView(Row::Enemy(self.0.clone(), e)))
    }

    /// See [`crate::model::OutputGame::enemy_damages`]. `undefined` past the last enemy
    #[wasm_bindgen(unchecked_return_type = "Damages | undefined")]
    pub fn enemy_damages(&self, e: usize) -> Result<JsValue, Error> {
        to_js(&(e < self.0.enemies.len()).then(|| self.0.enemy_damages(e)))
    }

    /// See [`crate::model::OutputGame::monster_groups`]
    #[wasm_bindgen(unchecked_return_type = "MonsterGroup[]")]
    pub fn monster_groups(&self) -> Result<JsValue, Error> {
        to_js(&self.0.monster_groups())
    }

    /// See [`crate::model::OutputGame::monster_damages`]. `undefined` without
    /// `with_monsters`
    #[wasm_bindgen(unchecked_return_type = "Damages | undefined")]
    pub fn monster_damages(
        &self,
        #[wasm_bindgen(unchecked_param_type = "MonsterId | Monster")] monster: JsValue,
    ) -> Result<JsValue, Error> {
        to_js(
            &self
                .0
                .monster_damages(from_js_id::<Monster>(monster)? as usize),
        )
    }

    /// See [`crate::model::OutputGame::monster_view`]. `undefined` without
    /// `with_monsters`
    pub fn monster_view(
        &self,
        #[wasm_bindgen(unchecked_param_type = "MonsterId | Monster")] monster: JsValue,
    ) -> Result<Option<DamageView>, Error> {
        let monster = from_js_id::<Monster>(monster)?;

        Ok(self
            .0
            .monster_view(monster)
            .map(|_| DamageView(Row::Monster(self.0.clone(), monster))))
    }

    /// See [`crate::model::OutputGame::enemy_combo`]
    pub fn enemy_combo(&self, e: usize) -> Option<ComboView> {
        self.0
            .enemy_combo(e)
            .map(|_| ComboView(Row::Enemy(self.0.clone(), e)))
    }

    /// See [`crate::model::OutputGame::monster_combo`]
    pub fn monster_combo(
        &self,
        #[wasm_bindgen(unchecked_param_type = "MonsterId | Monster")] monster: JsValue,
    ) -> Result<Option<ComboView>, Error> {
        let monster = from_js_id::<Monster>(monster)?;

        Ok(self
            .0
            .monster_combo(monster)
            .map(|_| ComboView(Row::Monster(self.0.clone(), monster))))
    }

    /// See [`crate::model::OutputGame::tower_damage`]
    pub fn tower_damage(&self, bulwark_stacks: usize) -> Option<i32> {
        self.0.tower_damage(bulwark_stacks)
    }
}

/// See [`crate::model::Realtime`]
#[wasm_bindgen(js_namespace = model)]
pub struct Realtime(pub(crate) Rc<Frame>);

#[wasm_bindgen(js_namespace = model)]
impl Realtime {
    /// The whole result as a plain object
    #[wasm_bindgen(unchecked_return_type = "Realtime")]
    pub fn to_json(&self) -> Result<JsValue, Error> {
        to_js(self.0.get())
    }

    /// See [`crate::model::Realtime::damages`]
    #[wasm_bindgen(getter)]
    pub fn damages(&self) -> DamageTable {
        DamageTable(Source::Realtime(self.0.clone()))
    }

    /// See [`crate::model::Realtime::current_player`]
    #[wasm_bindgen(getter, unchecked_return_type = "CurrentPlayer")]
    pub fn current_player(&self) -> Result<JsValue, Error> {
        to_js(&self.0.get().current_player)
    }

    /// See [`crate::model::Realtime::enemies`]
    #[wasm_bindgen(getter, unchecked_return_type = "Enemy[]")]
    pub fn enemies(&self) -> Result<JsValue, Error> {
        to_js(&self.0.get().enemies)
    }

    /// See [`crate::model::Realtime::combo`]
    #[wasm_bindgen(getter, unchecked_return_type = "ComboStep[]")]
    pub fn combo(&self) -> Result<JsValue, Error> {
        to_js(&self.0.get().combo)
    }

    /// See [`crate::model::Realtime::siml_items`]
    #[wasm_bindgen(getter)]
    pub fn siml_items(&self) -> Vec<Item> {
        self.0.get().siml_items.iter().copied().map(Item).collect()
    }

    /// See [`crate::model::Realtime::scoreboard`]
    #[wasm_bindgen(getter, unchecked_return_type = "Scoreboard[]")]
    pub fn scoreboard(&self) -> Result<JsValue, Error> {
        to_js(&self.0.get().scoreboard)
    }

    /// See [`crate::model::Realtime::items_meta`]
    #[wasm_bindgen(getter, unchecked_return_type = "TypeMetadata<ItemId>[]")]
    pub fn items_meta(&self) -> Result<JsValue, Error> {
        to_js(&self.0.get().items_meta)
    }

    /// See [`crate::model::Realtime::runes_meta`]
    #[wasm_bindgen(getter, unchecked_return_type = "TypeMetadata<RuneId>[]")]
    pub fn runes_meta(&self) -> Result<JsValue, Error> {
        to_js(&self.0.get().runes_meta)
    }

    /// See [`crate::model::Realtime::buffs_meta`]
    #[wasm_bindgen(getter, unchecked_return_type = "TypeMetadata<BuffId>[]")]
    pub fn buffs_meta(&self) -> Result<JsValue, Error> {
        to_js(&self.0.get().buffs_meta)
    }

    /// See [`crate::model::Realtime::game_time`]
    #[wasm_bindgen(getter)]
    pub fn game_time(&self) -> u32 {
        self.0.get().game_time
    }

    /// See [`crate::model::Realtime::ability_levels`]
    #[wasm_bindgen(getter, unchecked_return_type = "AbilityLevels")]
    pub fn ability_levels(&self) -> Result<JsValue, Error> {
        to_js(&self.0.get().ability_levels)
    }

    /// See [`crate::model::Realtime::dragons`]
    #[wasm_bindgen(getter, unchecked_return_type = "Dragons")]
    pub fn dragons(&self) -> Result<JsValue, Error> {
        to_js(&self.0.get().dragons)
    }

    /// Events of the frame, see [`crate::riot::RiotRealtimeEvents`]
    #[wasm_bindgen(unchecked_return_type = "RiotEvent[]")]
    pub fn events(&self) -> Result<JsValue, Error> {
        let events = &self.0.request().frame.events.events;

        to_js(&events.iter().map(RiotEvent::from).collect::<Vec<_>>())
    }

    /// See [`crate::model::Realtime::rows_per_enemy`]
    pub fn rows_per_enemy(&self) -> usize {
        self.0.get().rows_per_enemy()
    }

    /// See [`crate::model::Realtime::enemy_index`]
    pub fn enemy_index(&self, riot_id: String) -> Option<usize> {
        self.0.get().enemy_index(&riot_id)
    }

    /// See [`crate::model::Realtime::enemy_index_of`]
    pub fn enemy_index_of(
        &self,
        #[wasm_bindgen(unchecked_param_type = "ChampionId | Champion")] champion_id: JsValue,
    ) -> Result<Option<usize>, Error> {
        Ok(self
            .0
            .get()
            .enemy_index_of(from_js_id::<ChampionId>(champion_id)?))
    }

    /// See [`crate::model::Realtime::enemy_view`]
    pub fn enemy_view(&self, e: usize) -> Option<DamageView> {
        self.0
            .get()
            .enemy_view(e)
            .map(|_| DamageView(Row::Realtime(self.0.clone(), e, None)))
    }

    /// See [`crate::model::Realtime::purchase_view`]
    pub fn purchase_view(
        &self,
        e: usize,
        #[wasm_bindgen(unchecked_param_type = "ItemId | Item")] item_id: JsValue,
    ) -> Result<Option<DamageView>, Error> {
        let item_id = from_js_id::<ItemId>(item_id)?;

        Ok(self
            .0
            .get()
            .purchase_view(e, item_id)
            .map(|_| DamageView(Row::Realtime(self.0.clone(), e, Some(item_id)))))
    }

    /// See [`crate::model::Realtime::enemy_combo`]
    pub fn enemy_combo(&self, e: usize) -> Option<ComboView> {
        self.0
            .get()
            .enemy_combo(e)
            .map(|_| ComboView(Row::Realtime(self.0.clone(), e, None)))
    }

    /// See [`crate::model::Realtime::purchase_combo`]
    pub fn purchase_combo(
        &self,
        e: usize,
        #[wasm_bindgen(unchecked_param_type = "ItemId | Item")] item_id: JsValue,
    ) -> Result<Option<ComboView>, Error> {
        let item_id = from_js_id::<ItemId>(item_id)?;

        Ok(self
            .0
            .get()
            .purchase_combo(e, item_id)
            .map(|_| ComboView(Row::Realtime(self.0.clone(), e, Some(item_id)))))
    }

    /// See [`crate::model::Realtime::combo_ranking_items`]
    pub fn combo_ranking_items(&self, e: usize) -> Vec<Item> {
        self.0.get().combo_ranking_items(e).map(Item).collect()
    }

    /// See [`crate::model::Realtime::item_ranking`]. Empty past the last enemy
    #[wasm_bindgen(unchecked_return_type = "ItemRank[]")]
    pub fn item_ranking(&self, e: usize) -> Result<JsValue, Error> {
        let realtime = self.0.get();

        match e < realtime.enemies.len() {
            true => to_js(&realtime.item_ranking(e)),
            false => to_js(&[] as &[model::ItemRank]),
        }
    }

    /// See [`crate::model::Realtime::siml_index`]
    pub fn siml_index(
        &self,
        #[wasm_bindgen(unchecked_param_type = "ItemId | Item")] item_id: JsValue,
    ) -> Result<Option<usize>, Error> {
        Ok(self.0.get().siml_index(from_js_id(item_id)?))
    }

    /// See [`crate::model::Realtime::enemy_damages`]. `undefined` past the last enemy
    #[wasm_bindgen(unchecked_return_type = "Damages | undefined")]
    pub fn enemy_damages(&self, e: usize) -> Result<JsValue, Error> {
        let realtime = self.0.get();

        to_js(&(e < realtime.enemies.len()).then(|| realtime.enemy_damages(e)))
    }

    /// See [`crate::model::Realtime::siml_damages`]. `undefined` past the last
    /// enemy or simulated purchase
    #[wasm_bindgen(unchecked_return_type = "Damages | undefined")]
    pub fn siml_damages(&self, e: usize, i: usize) -> Result<JsValue, Error> {
        let realtime = self.0.get();
        let exists = e < realtime.enemies.len() && i < realtime.siml_items.len();

        to_js(&exists.then(|| realtime.siml_damages(e, i)))
    }
}

/// Where a [`DamageTable`] is read from
#[derive(Clone)]
enum Source {
    Game(Rc<model::OutputGame>),
    Realtime(Rc<Frame>),
}

/// See [`crate::model::DamageTable`]: every row of a result, as computed. The
/// views read the same rows by target
#[wasm_bindgen(js_namespace = model)]
pub struct DamageTable(Source);

impl DamageTable {
    fn get(&self) -> &model::DamageTable {
        match self.0 {
            Source::Game(ref game) => &game.damages,
            Source::Realtime(ref frame) => &frame.get().damages,
        }
    }

    /// `r` if the table has such a row
    fn checked(&self, r: usize) -> Option<usize> {
        (r < self.get().rows()).then_some(r)
    }
}

#[wasm_bindgen(js_namespace = model)]
impl DamageTable {
    /// See [`crate::model::DamageTable::rows`]
    pub fn rows(&self) -> usize {
        self.get().rows()
    }

    /// See [`crate::model::DamageTable::layout`]
    #[wasm_bindgen(unchecked_return_type = "DamageLayout")]
    pub fn layout(&self) -> Result<JsValue, Error> {
        to_js(&self.get().layout())
    }

    /// See [`crate::model::DamageTable::row`]. `undefined` past the last row
    #[wasm_bindgen(unchecked_return_type = "Damages | undefined")]
    pub fn row(&self, r: usize) -> Result<JsValue, Error> {
        to_js(&self.checked(r).map(|r| self.get().row(r)))
    }

    /// See [`crate::model::DamageTable::ctx`]. `undefined` past the last row
    #[wasm_bindgen(unchecked_return_type = "Ctx | undefined")]
    pub fn ctx(&self, r: usize) -> Result<JsValue, Error> {
        to_js(&self.checked(r).map(|r| self.get().ctx(r)))
    }

    /// See [`crate::model::DamageTable::modifiers`]: each damage of row `r` is
    /// its formula at `ctx(r)` times these. `undefined` past the last row
    #[wasm_bindgen(unchecked_return_type = "Modifiers | undefined")]
    pub fn modifiers(&self, r: usize) -> Result<JsValue, Error> {
        to_js(&self.checked(r).map(|r| self.get().modifiers(r)))
    }
}

/// The row a view shows. Each is checked when its view is made
enum Row {
    Enemy(Rc<model::OutputGame>, usize),
    Monster(Rc<model::OutputGame>, Monster),
    /// An enemy, and the simulated purchase if any
    Realtime(Rc<Frame>, usize, Option<ItemId>),
}

/// See [`crate::model::DamageView`]
#[wasm_bindgen(js_namespace = model)]
pub struct DamageView(Row);

impl DamageView {
    fn get(&self) -> model::DamageView<'_> {
        match self.0 {
            Row::Enemy(ref game, e) => game.enemy_view(e),
            Row::Monster(ref game, monster) => game.monster_view(monster),
            Row::Realtime(ref frame, e, None) => frame.get().enemy_view(e),
            Row::Realtime(ref frame, e, Some(item_id)) => frame.get().purchase_view(e, item_id),
        }
        .expect("rows are checked on creation")
    }
}

#[wasm_bindgen(js_namespace = model)]
impl DamageView {
    /// See [`crate::model::DamageView::attacks`]
    #[wasm_bindgen(unchecked_return_type = "Attacks")]
    pub fn attacks(&self) -> Result<JsValue, Error> {
        to_js(&self.get().attacks())
    }

    /// See [`crate::model::DamageView::ctx`]
    #[wasm_bindgen(unchecked_return_type = "Ctx")]
    pub fn ctx(&self) -> Result<JsValue, Error> {
        to_js(&self.get().ctx())
    }

    /// See [`crate::model::DamageView::sum`]
    pub fn sum(&self) -> i32 {
        self.get().sum()
    }

    /// See [`crate::model::DamageView::abilities`]
    #[wasm_bindgen(unchecked_return_type = "Labeled<AbilityId, number>[]")]
    pub fn abilities(&self) -> Result<JsValue, Error> {
        to_js(&self.get().abilities().collect::<Vec<_>>())
    }

    /// See [`crate::model::DamageView::ability`]
    pub fn ability(
        &self,
        #[wasm_bindgen(unchecked_param_type = "AbilityId")] ability_id: JsValue,
    ) -> Result<Option<i32>, Error> {
        Ok(self.get().ability(from_js(ability_id)?))
    }

    /// See [`crate::model::DamageView::items`]
    #[wasm_bindgen(unchecked_return_type = "Labeled<ItemId, RangeDamage>[]")]
    pub fn items(&self) -> Result<JsValue, Error> {
        to_js(&self.get().items().collect::<Vec<_>>())
    }

    /// See [`crate::model::DamageView::item`]
    #[wasm_bindgen(unchecked_return_type = "RangeDamage | undefined")]
    pub fn item(
        &self,
        #[wasm_bindgen(unchecked_param_type = "ItemId | Item")] item_id: JsValue,
    ) -> Result<JsValue, Error> {
        to_js(&self.get().item(from_js_id(item_id)?))
    }

    /// See [`crate::model::DamageView::runes`]
    #[wasm_bindgen(unchecked_return_type = "Labeled<RuneId, RangeDamage>[]")]
    pub fn runes(&self) -> Result<JsValue, Error> {
        to_js(&self.get().runes().collect::<Vec<_>>())
    }

    /// See [`crate::model::DamageView::rune`]
    #[wasm_bindgen(unchecked_return_type = "RangeDamage | undefined")]
    pub fn rune(
        &self,
        #[wasm_bindgen(unchecked_param_type = "RuneId | Rune")] rune_id: JsValue,
    ) -> Result<JsValue, Error> {
        to_js(&self.get().rune(from_js_id(rune_id)?))
    }

    /// See [`crate::model::DamageView::buffs`]
    #[wasm_bindgen(unchecked_return_type = "Labeled<BuffId, number>[]")]
    pub fn buffs(&self) -> Result<JsValue, Error> {
        to_js(&self.get().buffs().collect::<Vec<_>>())
    }
}

/// See [`crate::model::ComboView`]
#[wasm_bindgen(js_namespace = model)]
pub struct ComboView(Row);

impl ComboView {
    fn get(&self) -> model::ComboView<'_> {
        match self.0 {
            Row::Enemy(ref game, e) => game.enemy_combo(e),
            Row::Monster(ref game, monster) => game.monster_combo(monster),
            Row::Realtime(ref frame, e, None) => frame.get().enemy_combo(e),
            Row::Realtime(ref frame, e, Some(item_id)) => frame.get().purchase_combo(e, item_id),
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
    pub fn steps(&self) -> Result<JsValue, Error> {
        to_js(&self.get().steps().collect::<Vec<_>>())
    }

    /// See [`crate::model::ComboView::kill_step`]
    #[wasm_bindgen(unchecked_return_type = "[number, ComboStep] | undefined")]
    pub fn kill_step(&self) -> Result<JsValue, Error> {
        to_js(&self.get().kill_step())
    }
}
