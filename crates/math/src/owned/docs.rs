//! The formulas as text, in Rust or JavaScript. Only in the `formula-docs`
//! build of the package, `tutorlolv2-math/debug`
use super::{
    error::{Error, ErrorKind},
    from_js,
    ids::{Champion, Item, Rune},
};
use crate::{
    CastId,
    formula_docs::{FORMULA_RENDERER, FormulaRenderer, MayFail},
};
use alloc::string::{String, ToString};
use codec::{Html, Language};
use types::{AttackType, DamageIndex};
use wasm_bindgen::{JsValue, prelude::wasm_bindgen};

/// How [`Champion::formula`] and the others write a formula
#[derive(Default, serde::Deserialize)]
#[serde(default)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
pub struct FormulaOptions {
    /// `"JavaScript"` unless given. A formula in JavaScript is an expression
    /// that reads its variables from `ctx`, as `ctx_variables` gives them, and
    /// calls the formulas it refers to as `aatrox.q1max(ctx)`
    #[cfg_attr(feature = "ts", ts(optional))]
    pub language: Option<FormulaLanguage>,
    /// Highlighted HTML, a `<span class="C{n}">` around each token, rather than text
    #[cfg_attr(feature = "ts", ts(optional))]
    pub html: Option<bool>,
    /// For an item or a rune: the maximum damage rather than the minimum
    #[cfg_attr(feature = "ts", ts(optional))]
    pub max: Option<bool>,
}

#[derive(Clone, Copy, Default, serde::Deserialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
pub enum FormulaLanguage {
    #[default]
    JavaScript,
    Rust,
}

impl FormulaOptions {
    fn from_js(value: Option<JsValue>) -> Result<Self, Error> {
        match value {
            Some(value) if !value.is_undefined() => from_js(value),
            _ => Ok(Self::default()),
        }
    }

    /// Renders with `text`, or `html` when the options ask for HTML
    fn render(
        &self,
        text: impl FnOnce(Language) -> MayFail<String>,
        html: impl FnOnce(Language) -> MayFail<Html>,
    ) -> Result<String, Error> {
        let language = match self.language {
            Some(FormulaLanguage::Rust) => Language::Rust,
            _ => Language::JavaScript,
        };

        let result = match self.html {
            Some(true) => html(language).map(Html::into_string),
            _ => text(language),
        };

        result.map_err(|error| Error::new(ErrorKind::InvalidInput(error.to_string()), error))
    }
}

fn cast_id_formula<T: CastId>(
    id: T,
    attack_type: JsValue,
    options: Option<JsValue>,
) -> Result<String, Error> {
    let options = FormulaOptions::from_js(options)?;
    let index = match options.max {
        Some(true) => DamageIndex::Max,
        _ => DamageIndex::Min,
    };

    let slot = FormulaRenderer::damage_slot(from_js::<AttackType>(attack_type)?, index);

    options.render(
        |language| FORMULA_RENDERER.cast_id_formula_in(language, id, slot),
        |language| FORMULA_RENDERER.cast_id_formula_in(language, id, slot),
    )
}

#[wasm_bindgen(js_class = Champion)]
impl Champion {
    /// The formula of `ability` as text, in JavaScript unless `options` says
    /// otherwise. Throws `UnknownAbility` when the champion has no such ability
    pub fn formula(
        &self,
        #[wasm_bindgen(unchecked_param_type = "AbilityId")] ability: JsValue,
        #[wasm_bindgen(unchecked_optional_param_type = "FormulaOptions")] options: Option<JsValue>,
    ) -> Result<String, Error> {
        let ability = from_js::<types::AbilityId>(ability)?;

        if self.0.index_of_ability(ability).is_none() {
            return Err(self.unknown_ability(ability));
        }

        FormulaOptions::from_js(options)?.render(
            |language| FORMULA_RENDERER.champion_formula_in(language, self.0, ability),
            |language| FORMULA_RENDERER.champion_formula_in(language, self.0, ability),
        )
    }
}

#[wasm_bindgen(js_class = Item)]
impl Item {
    /// The formula of the item for `attack_type` as text, in JavaScript unless
    /// `options` says otherwise. Throws `InvalidInput` when it deals no such damage
    pub fn formula(
        &self,
        #[wasm_bindgen(unchecked_param_type = "AttackType")] attack_type: JsValue,
        #[wasm_bindgen(unchecked_optional_param_type = "FormulaOptions")] options: Option<JsValue>,
    ) -> Result<String, Error> {
        cast_id_formula(self.0, attack_type, options)
    }
}

#[wasm_bindgen(js_class = Rune)]
impl Rune {
    /// As [`Item::formula`], for a rune
    pub fn formula(
        &self,
        #[wasm_bindgen(unchecked_param_type = "AttackType")] attack_type: JsValue,
        #[wasm_bindgen(unchecked_optional_param_type = "FormulaOptions")] options: Option<JsValue>,
    ) -> Result<String, Error> {
        cast_id_formula(self.0, attack_type, options)
    }
}
