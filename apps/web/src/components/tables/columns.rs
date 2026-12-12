//! Columns of the damage tables the user hid, saved in the browser. See
//! [`math::model::ColumnFilter`]
use crate::utils::storage::{RecordStorage, encode_record, local_storage, read_record};
use math::model::{Column, ColumnSet};
use yew::prelude::*;

const COLUMNS_KIND: u8 = 4;
const COLUMNS_KEY: &str = "hidden-columns";

fn load() -> ColumnSet {
    local_storage()
        .and_then(|mut storage| read_record(&mut storage, COLUMNS_KEY, COLUMNS_KIND))
        .unwrap_or_default()
}

fn save(hidden: &ColumnSet) {
    if let Some(mut storage) = local_storage()
        && let Some(record) = encode_record(COLUMNS_KIND, hidden)
    {
        storage.put(COLUMNS_KEY, &record);
    }
}

/// The hidden columns, and callbacks that change and save them
#[derive(Clone, PartialEq)]
pub struct HiddenColumns {
    pub hidden: ColumnSet,
    pub hide: Callback<Column>,
    pub show_all: Callback<()>,
}

#[hook]
pub fn use_hidden_columns() -> HiddenColumns {
    let hidden = use_state(load);

    let hide = {
        let hidden = hidden.clone();

        use_callback(hidden.clone(), move |column: Column, hidden| {
            let mut next = **hidden;

            if next.insert(column) {
                save(&next);
                hidden.set(next);
            }
        })
    };

    let show_all = {
        let hidden = hidden.clone();

        use_callback(hidden.clone(), move |(), hidden| {
            save(&ColumnSet::EMPTY);
            hidden.set(ColumnSet::EMPTY);
        })
    };

    HiddenColumns {
        hidden: *hidden,
        hide,
        show_all,
    }
}
