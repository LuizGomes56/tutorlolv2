//! Mirrors [`crate::realtime`]
//!
//! A [`crate::model::Realtime`] borrows the frame it was evaluated from, and the
//! frame borrows its strings from the JSON text. [`Frame`] owns all three, so a
//! frame is passed as the text of `https://127.0.0.1:2999/liveclientdata/allgamedata`
use super::error::Error;
use super::{from_js, model::Realtime, to_js};
use crate::{
    model::{self, ComboStep, KnownGame},
    riot::{RealtimeEvent, RealtimeRequest, RiotAllPlayers, RiotEventKind},
};
use alloc::{boxed::Box, rc::Rc, string::String, vec::Vec};
use core::ptr::NonNull;
use wasm_bindgen::prelude::*;

/// See [`crate::realtime::realtime`]. `frame` is the text, the bytes or the
/// parsed JSON of `https://127.0.0.1:2999/liveclientdata/allgamedata`
#[wasm_bindgen(js_namespace = realtime)]
pub fn realtime(
    #[wasm_bindgen(unchecked_param_type = "string | Uint8Array | RiotRealtime")] frame: JsValue,
) -> Result<Realtime, Error> {
    RealtimeBuilder::new(frame)?.eval()
}

/// See [`crate::realtime::RealtimeBuilder`]. Each `with_` method takes the
/// builder and returns a new one, so the builder it was called on can't be
/// used again
#[wasm_bindgen(js_namespace = realtime)]
pub struct RealtimeBuilder {
    text: String,
    combo: Box<[ComboStep]>,
    consume_components: bool,
    purchases: bool,
    known: KnownGame,
}

#[wasm_bindgen(js_class = RealtimeBuilder, js_namespace = realtime)]
impl RealtimeBuilder {
    /// `frame` is the text, the bytes or the parsed JSON of
    /// `https://127.0.0.1:2999/liveclientdata/allgamedata`. Parsed JSON is
    /// written back to text, which the frame borrows its strings from
    #[wasm_bindgen(constructor)]
    pub fn new(
        #[wasm_bindgen(unchecked_param_type = "string | Uint8Array | RiotRealtime")] frame: JsValue,
    ) -> Result<RealtimeBuilder, Error> {
        Ok(Self {
            text: Self::text(frame)?,
            combo: Box::default(),
            consume_components: false,
            purchases: false,
            known: KnownGame::default(),
        })
    }

    /// See [`crate::realtime::RealtimeBuilder::with_combo`]
    pub fn with_combo(
        mut self,
        #[wasm_bindgen(unchecked_param_type = "ComboStep[]")] combo: JsValue,
    ) -> Result<RealtimeBuilder, Error> {
        self.combo = from_js(combo)?;
        Ok(self)
    }

    /// See [`crate::realtime::RealtimeBuilder::with_consume_components`]
    pub fn with_consume_components(mut self, consume_components: bool) -> RealtimeBuilder {
        self.consume_components = consume_components;
        self
    }

    /// See [`crate::realtime::RealtimeBuilder::with_purchases`]
    pub fn with_purchases(mut self, purchases: bool) -> RealtimeBuilder {
        self.purchases = purchases;
        self
    }

    /// See [`crate::realtime::RealtimeBuilder::with_known`]
    pub fn with_known(
        mut self,
        #[wasm_bindgen(unchecked_param_type = "KnownGame")] known: JsValue,
    ) -> Result<RealtimeBuilder, Error> {
        self.known = from_js(known)?;
        Ok(self)
    }

    /// See [`crate::realtime::RealtimeBuilder::eval`]
    pub fn eval(self) -> Result<Realtime, Error> {
        Frame::new(self).map(|frame| Realtime(Rc::new(frame)))
    }
}

impl RealtimeBuilder {
    fn text(frame: JsValue) -> Result<String, Error> {
        use wasm_bindgen::JsCast;

        if let Some(text) = frame.as_string() {
            return Ok(text);
        }

        if let Some(bytes) = frame.dyn_ref::<js_sys::Uint8Array>() {
            return String::from_utf8(bytes.to_vec()).map_err(Error::invalid_frame);
        }

        match frame.is_object() {
            true => js_sys::JSON::stringify(&frame)
                .map(String::from)
                .map_err(|_| Error::invalid_frame("the frame can't be written as JSON")),
            false => Err(Error::invalid_frame(
                "a frame is a string, a Uint8Array or an object",
            )),
        }
    }
}

/// See [`crate::realtime::get_dragons`]. `events` and `players` are the fields
/// of a frame, `frame.events.Events` and `frame.allPlayers`
#[wasm_bindgen(js_namespace = realtime, unchecked_return_type = "Dragons")]
pub fn get_dragons(
    #[wasm_bindgen(unchecked_param_type = "RealtimeEvent[]")] events: JsValue,
    #[wasm_bindgen(unchecked_param_type = "RiotAllPlayers[]")] players: JsValue,
    #[wasm_bindgen(unchecked_param_type = "Team")] team: JsValue,
) -> Result<JsValue, Error> {
    // Both borrow their strings, which a JavaScript value can't lend, so they
    // are read from their JSON text, as a frame is
    let events = RealtimeBuilder::text(events)?;
    let players = RealtimeBuilder::text(players)?;
    let events =
        serde_json::from_str::<Vec<RealtimeEvent>>(&events).map_err(Error::invalid_input)?;

    let players =
        serde_json::from_str::<Vec<RiotAllPlayers>>(&players).map_err(Error::invalid_input)?;

    to_js(&crate::realtime::get_dragons(
        &events,
        &players,
        from_js(team)?,
    ))
}

/// A realtime result with the frame and text it borrows. Fields drop in order,
/// each before what it borrows
pub(crate) struct Frame {
    realtime: model::Realtime<'static>,
    _request: Owned<RealtimeRequest<'static>>,
    _text: Owned<str>,
}

impl Frame {
    fn new(builder: RealtimeBuilder) -> Result<Self, Error> {
        let RealtimeBuilder {
            text,
            combo,
            consume_components,
            purchases,
            known,
        } = builder;

        let text = Owned::new(text.into_boxed_str());
        // SAFETY: the text is only freed when `Frame` drops, after everything
        // that borrows it, and it is never written
        let source: &'static str = unsafe { text.0.as_ref() };

        let frame = serde_json::from_str(source).map_err(Error::invalid_frame)?;
        let request = Owned::new(Box::new(RealtimeRequest {
            frame,
            combo,
            consume_components,
            purchases,
            known,
        }));

        // SAFETY: as `source`, the request is freed after `realtime`
        let request_ref: &'static RealtimeRequest<'static> = unsafe { request.0.as_ref() };
        let realtime = request_ref.eval()?;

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
