//! Columns of the damage tables the user hid, saved with the app's records
//! (`components/tables/columns.rs`). See [`math::model::ColumnFilter`]
use crate::storage;
use gpui::{App, Global};
use math::model::{Column, ColumnFilter, ColumnSet};

const KIND: u8 = 4;
const FILE: &str = "columns.bin";

/// Views that show damage tables observe it, so hiding a column redraws them
#[derive(Default)]
pub struct HiddenColumns(ColumnSet);

impl Global for HiddenColumns {}

impl HiddenColumns {
    /// Loads the saved columns, once at startup
    pub fn init(cx: &mut App) {
        cx.set_global(Self(
            storage::read_record::<ColumnSet>(FILE, KIND).unwrap_or_default(),
        ));
    }

    fn get(cx: &App) -> ColumnSet {
        cx.try_global::<Self>()
            .map_or(ColumnSet::EMPTY, |hidden| hidden.0)
    }

    pub fn count(cx: &App) -> usize {
        Self::get(cx).len()
    }

    /// `filter` with the columns the user hid
    pub fn filter(filter: ColumnFilter, cx: &App) -> ColumnFilter {
        filter.with_hidden(Self::get(cx))
    }

    fn set(hidden: ColumnSet, cx: &mut App) {
        // A failed save only loses the change at the next start
        let _ = storage::write_record(FILE, KIND, &hidden);
        cx.set_global(Self(hidden));
    }

    pub fn hide(column: Column, cx: &mut App) {
        let mut hidden = Self::get(cx);

        if hidden.insert(column) {
            Self::set(hidden, cx);
        }
    }

    pub fn show_all(cx: &mut App) {
        Self::set(ColumnSet::EMPTY, cx);
    }
}
