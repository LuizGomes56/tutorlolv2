//! Errors thrown to JavaScript
//!
//! Every error is thrown as a `MathError`, a subclass of `Error` whose `kind`
//! is an [`ErrorKind`], a tagged union like the events, so a caller tells
//! errors apart without reading the message
use super::to_js;
use crate::{combo::ComboError, realtime::RealtimeError};
use alloc::string::{String, ToString};
use wasm_bindgen::prelude::*;

/// What went wrong, as `MathError.kind`
#[derive(Clone, Debug, PartialEq, serde::Serialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(rename = "MathErrorKind"))]
pub enum ErrorKind {
    /// An argument doesn't have the shape its TypeScript type declares
    InvalidInput(String),
    /// The realtime frame isn't valid JSON of the shape Riot sends
    InvalidFrame(String),
    /// The frame's active player isn't among its players, by riot id
    UnrecognizedCurrentPlayer(String),
    /// The combo was rejected
    Combo(ComboError),
    /// No champion has this name, in any language
    UnknownChampion(String),
    /// The champion has no such ability
    UnknownAbility {
        champion: crate::ChampionId,
        ability: types::AbilityId,
    },
    /// A result couldn't be written as a JavaScript value. A bug of this library
    Internal(String),
}

/// An error thrown to JavaScript as a `MathError`
#[derive(Clone, Debug, PartialEq)]
pub struct Error {
    pub kind: ErrorKind,
    pub message: String,
}

impl Error {
    pub fn new(kind: ErrorKind, message: impl ToString) -> Self {
        Self {
            kind,
            message: message.to_string(),
        }
    }

    pub fn invalid_input(error: impl ToString) -> Self {
        let message = error.to_string();
        Self::new(ErrorKind::InvalidInput(message.clone()), message)
    }

    pub fn invalid_frame(error: impl ToString) -> Self {
        let message = error.to_string();
        Self::new(ErrorKind::InvalidFrame(message.clone()), message)
    }
}

impl From<ComboError> for Error {
    fn from(error: ComboError) -> Self {
        Self::new(ErrorKind::Combo(error), error)
    }
}

impl From<RealtimeError<'_>> for Error {
    fn from(error: RealtimeError<'_>) -> Self {
        match error {
            RealtimeError::Combo(combo) => combo.into(),
            RealtimeError::UnrecognizedCurrentPlayer(id) => {
                Self::new(ErrorKind::UnrecognizedCurrentPlayer(id.into()), error)
            }
        }
    }
}

impl From<serde_wasm_bindgen::Error> for Error {
    fn from(error: serde_wasm_bindgen::Error) -> Self {
        let message = error.to_string();
        Self::new(ErrorKind::Internal(message.clone()), message)
    }
}

#[wasm_bindgen(inline_js = "
export class MathError extends Error {
    constructor(message, kind) {
        super(message);
        this.name = 'MathError';
        this.kind = kind;
    }
}
")]
extern "C" {
    #[wasm_bindgen(js_name = MathError)]
    type JsMathError;

    #[wasm_bindgen(constructor, js_class = "MathError")]
    fn new(message: &str, kind: JsValue) -> JsMathError;

    #[wasm_bindgen(thread_local_v2, js_name = MathError)]
    static CLASS: JsValue;
}

impl From<Error> for JsValue {
    fn from(error: Error) -> Self {
        let kind = to_js(&error.kind).unwrap_or(JsValue::UNDEFINED);

        JsMathError::new(&error.message, kind).into()
    }
}

/// The `MathError` class, which the package exports, so `instanceof` works
#[wasm_bindgen(js_name = mathErrorClass, skip_typescript)]
pub fn math_error_class() -> JsValue {
    CLASS.with(JsValue::clone)
}
