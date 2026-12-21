//! Mirrors [`crate::model::formulas`]: the formulas the calculator applies on
//! top of the generated ones, such as a basic attack against a turret
use super::{error::Error, from_js, to_js};
use crate::model::formulas;
use alloc::vec::Vec;
use core::num::NonZeroU8;
use wasm_bindgen::prelude::*;

/// See [`crate::model::formulas::capped_move_speed`]
#[wasm_bindgen(js_namespace = ["model", "formulas"])]
pub fn capped_move_speed(raw: f32) -> f32 {
    formulas::capped_move_speed(raw)
}

/// See [`crate::model::formulas::raw_move_speed`]
#[wasm_bindgen(js_namespace = ["model", "formulas"])]
pub fn raw_move_speed(capped: f32) -> f32 {
    formulas::raw_move_speed(capped)
}

/// See [`crate::model::formulas::missing_health_ratio`]
#[wasm_bindgen(js_namespace = ["model", "formulas"])]
pub fn missing_health_ratio(current_health: f32, max_health: f32) -> f32 {
    formulas::missing_health_ratio(current_health, max_health)
}

/// See [`crate::model::formulas::get_bloodmail_retribution`]
#[wasm_bindgen(js_namespace = ["model", "formulas"])]
pub fn get_bloodmail_retribution(
    missing_health: f32,
    #[wasm_bindgen(unchecked_param_type = "GameMap")] game_map: JsValue,
) -> Result<f32, Error> {
    Ok(formulas::get_bloodmail_retribution(
        missing_health,
        from_js(game_map)?,
    ))
}

/// See [`crate::model::formulas::get_sinister_pact`]
#[wasm_bindgen(js_namespace = ["model", "formulas"])]
pub fn get_sinister_pact(missing_health: f32) -> f32 {
    formulas::get_sinister_pact(missing_health)
}

/// See [`crate::model::formulas::get_last_stand`]
#[wasm_bindgen(js_namespace = ["model", "formulas"])]
pub fn get_last_stand(missing_health: f32) -> f32 {
    formulas::get_last_stand(missing_health)
}

/// See [`crate::model::formulas::earth_dragon_mult`]
#[wasm_bindgen(js_namespace = ["model", "formulas"])]
pub fn earth_dragon_mult(dragons: u16) -> f32 {
    formulas::earth_dragon_mult(dragons)
}

/// See [`crate::model::formulas::fire_dragon_mult`]
#[wasm_bindgen(js_namespace = ["model", "formulas"])]
pub fn fire_dragon_mult(dragons: u16) -> f32 {
    formulas::fire_dragon_mult(dragons)
}

/// See [`crate::model::formulas::percent_value`]
#[wasm_bindgen(js_namespace = ["model", "formulas"])]
pub fn percent_value(values: Vec<f32>) -> f32 {
    formulas::percent_value(&values)
}

/// See [`crate::model::formulas::by_rank`]
#[wasm_bindgen(js_namespace = ["model", "formulas"])]
pub fn by_rank(values: Vec<f32>, rank: u8) -> f32 {
    formulas::by_rank(&values, rank)
}

/// See [`crate::model::formulas::by_level`]. A level of `0` is read as `1`
#[wasm_bindgen(js_namespace = ["model", "formulas"])]
pub fn by_level(min: f32, max: f32, level: u8) -> f32 {
    formulas::by_level(min, max, NonZeroU8::new(level).unwrap_or(NonZeroU8::MIN))
}

/// See [`crate::model::formulas::stacking_adaptive_force`]
#[wasm_bindgen(js_namespace = ["model", "formulas"])]
pub fn stacking_adaptive_force(
    stacks: u32,
    per_stack: f32,
    max_stacks: f32,
    completion: f32,
) -> f32 {
    formulas::stacking_adaptive_force(stacks, per_stack, max_stacks, completion)
}

/// See [`crate::model::formulas::compose_percentage`]
#[wasm_bindgen(js_namespace = ["model", "formulas"])]
pub fn compose_percentage(a: f32, b: f32) -> f32 {
    formulas::compose_percentage(a, b)
}

/// See [`crate::model::formulas::decompose_percentage`]
#[wasm_bindgen(js_namespace = ["model", "formulas"])]
pub fn decompose_percentage(total: f32, part: f32) -> f32 {
    formulas::decompose_percentage(total, part)
}

/// See [`crate::model::formulas::tower_damage_type`]
#[wasm_bindgen(js_namespace = ["model", "formulas"], unchecked_return_type = "AdaptiveType")]
pub fn tower_damage_type(
    bonus_attack_damage: f32,
    ability_power: f32,
    #[wasm_bindgen(unchecked_param_type = "AdaptiveType")] tie: JsValue,
) -> Result<JsValue, Error> {
    to_js(&formulas::tower_damage_type(
        bonus_attack_damage,
        ability_power,
        from_js(tie)?,
    ))
}

/// See [`crate::model::formulas::tower_damage`]
#[wasm_bindgen(js_namespace = ["model", "formulas"])]
pub fn tower_damage(
    bulwark_stacks: u32,
    base_attack_damage: f32,
    bonus_attack_damage: f32,
    ability_power: f32,
    pen_percent: f32,
    pen_flat: f32,
) -> i32 {
    formulas::tower_damage(
        bulwark_stacks,
        base_attack_damage,
        bonus_attack_damage,
        ability_power,
        pen_percent,
        pen_flat,
    )
}
