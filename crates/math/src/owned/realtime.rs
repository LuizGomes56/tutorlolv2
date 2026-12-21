//! Mirrors [`crate::realtime`]
//!
//! A [`crate::model::Realtime`] borrows the frame it was evaluated from, and the
//! frame borrows its strings from the JSON text. [`Frame`] owns all three, so a
//! frame is passed as the text of `https://127.0.0.1:2999/liveclientdata/allgamedata`
use super::{from_js, model::Realtime};
use crate::{
    model::{self, ComboStep},
    riot::{RealtimeEvent, RealtimeRequest, RiotEventKind},
};
use alloc::{boxed::Box, rc::Rc, string::String, string::ToString};
use core::ptr::NonNull;
use wasm_bindgen::prelude::*;

/// See [`crate::realtime::realtime`]
#[wasm_bindgen(js_namespace = realtime)]
pub fn realtime(frame: String) -> Result<Realtime, JsValue> {
    Frame::new(frame, Box::default(), false).map(|frame| Realtime(Rc::new(frame)))
}

/// See [`crate::realtime::realtime_with_combo`]
#[wasm_bindgen(js_namespace = realtime)]
pub fn realtime_with_combo(
    frame: String,
    #[wasm_bindgen(unchecked_param_type = "ComboStep[]")] combo: JsValue,
    consume_components: bool,
) -> Result<Realtime, JsValue> {
    let combo = from_js::<Box<[ComboStep]>>(combo)?;

    Frame::new(frame, combo, consume_components).map(|frame| Realtime(Rc::new(frame)))
}

/// A realtime result with the frame and text it borrows. Fields drop in order,
/// each before what it borrows
pub(crate) struct Frame {
    realtime: model::Realtime<'static>,
    _request: Owned<RealtimeRequest<'static>>,
    _text: Owned<str>,
}

impl Frame {
    fn new(
        text: String,
        combo: Box<[ComboStep]>,
        consume_components: bool,
    ) -> Result<Self, JsValue> {
        let text = Owned::new(text.into_boxed_str());
        // SAFETY: the text is only freed when `Frame` drops, after everything
        // that borrows it, and it is never written
        let source: &'static str = unsafe { text.0.as_ref() };

        let frame = serde_json::from_str(source).map_err(|e| JsValue::from_str(&e.to_string()))?;
        let request = Owned::new(Box::new(RealtimeRequest {
            frame,
            combo,
            consume_components,
        }));

        // SAFETY: as `source`, the request is freed after `realtime`
        let request_ref: &'static RealtimeRequest<'static> = unsafe { request.0.as_ref() };
        let realtime = request_ref
            .eval()
            .map_err(|e| JsValue::from_str(&e.to_string()))?;

        Ok(Self {
            realtime,
            _request: request,
            _text: text,
        })
    }

    /// The result, borrowing no longer than `self`
    pub(crate) fn get(&self) -> &model::Realtime<'_> {
        &self.realtime
    }

    /// The frame the result was evaluated from
    pub(crate) fn request(&self) -> &RealtimeRequest<'_> {
        // SAFETY: the request lives as long as `self`, see `Frame::new`
        unsafe { self._request.0.as_ref() }
    }
}

/// A [`RealtimeEvent`] with its kind as a tagged union, as JavaScript reads it.
/// The serde form of [`RealtimeEvent`] is Riot's flat shape, which the frame
/// is read from
#[derive(serde::Serialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
pub struct RiotEvent<'a> {
    pub event_id: u32,
    pub event_time: f32,
    pub kind: &'a RiotEventKind<'a>,
}

impl<'a> From<&'a RealtimeEvent<'a>> for RiotEvent<'a> {
    fn from(event: &'a RealtimeEvent<'a>) -> Self {
        Self {
            event_id: event.event_id,
            event_time: event.event_time,
            kind: &event.kind,
        }
    }
}

/// A heap value freed on drop. Unlike a `Box`, moving it doesn't assert that it
/// is the only reference, so the borrows of [`Frame`] stay valid as it moves
struct Owned<T: ?Sized>(NonNull<T>);

impl<T: ?Sized> Owned<T> {
    fn new(value: Box<T>) -> Self {
        Self(NonNull::from(Box::leak(value)))
    }
}

impl<T: ?Sized> Drop for Owned<T> {
    fn drop(&mut self) {
        // SAFETY: made from a `Box` in `Owned::new`, and freed only here
        drop(unsafe { Box::from_raw(self.0.as_ptr()) });
    }
}
