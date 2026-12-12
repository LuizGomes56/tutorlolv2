use crate::{
    components::image::{Image, ImageType},
    model::AbilityKind,
};
use math::{
    CastId, ChampionId, ItemId, RuneId, TypeMetadata,
    model::{Column, ColumnFilter},
};
use std::rc::Rc;
use yew::prelude::*;

#[derive(PartialEq, Properties)]
pub struct TableHeaderProps {
    #[prop_or(1)]
    pub skip: usize,
    pub champion_id: ChampionId,
    pub items_meta: Rc<[TypeMetadata<ItemId>]>,
    pub runes_meta: Rc<[TypeMetadata<RuneId>]>,
    /// Columns that can't happen or that the user hid, see [`ColumnFilter`]
    #[prop_or_default]
    pub columns: ColumnFilter,
    /// Clicking a header hides its column
    #[prop_or_default]
    pub on_hide: Option<Callback<Column>>,
    /// Shows every column the user hid, from a button in the first skipped cell
    #[prop_or_default]
    pub on_show_all: Option<Callback<()>>,
}

#[component]
pub fn TableHeader(props: &TableHeaderProps) -> Html {
    let TableHeaderProps {
        skip,
        champion_id,
        ref items_meta,
        ref runes_meta,
        ref columns,
        ref on_hide,
        ref on_show_all,
    } = *props;

    let abilities_meta = champion_id.abilities();
    let abilities_to_merge = champion_id.merge_data();

    let mut headers = Vec::with_capacity(
        3 + abilities_meta.len() - abilities_to_merge.len() + items_meta.len() + runes_meta.len(),
    );

    headers.extend([
        (Column::BasicAttack, ImageType::BasicAttack),
        (Column::CriticalStrike, ImageType::CritStrike),
        (Column::Onhit, ImageType::OnhitAttack),
    ]);

    {
        let meta_len = abilities_meta.len();
        let merge_len = abilities_to_merge.len();
        let mut i = 0;

        'outer: while i < meta_len {
            let metadata = abilities_meta[i];
            let kind = metadata.kind;

            let mut ability_kind = AbilityKind::Normal(kind);
            let mut j = 0;

            'inner: while j < merge_len {
                let merge = abilities_to_merge[j];
                j += 1;

                if merge.max == i as u8 {
                    i += 1;
                    continue 'outer;
                }

                if merge.min == i as u8 {
                    ability_kind = AbilityKind::Alias(merge);
                    break 'inner;
                }
            }

            headers.push((
                Column::Ability(kind),
                ImageType::Ability(champion_id, ability_kind),
            ));
            i += 1;
        }
    }

    fn header<T: Copy + Into<ImageType> + CastId>(
        headers: &mut Vec<(Column, ImageType)>,
        slice: &Rc<[TypeMetadata<T>]>,
        column: fn(T) -> Column,
    ) {
        for metadata in slice.iter() {
            let kind = metadata.kind;

            headers.push((column(kind), kind.into()));
        }
    }

    header(&mut headers, items_meta, Column::Item);
    header(&mut headers, runes_meta, Column::Rune);

    headers.retain(|&(column, _)| columns.shows(column));

    let hidden = columns.hidden.len();
    let show_all = on_show_all.clone().filter(|_| hidden > 0).map(|on_show_all| {
        html! {
            <button
                class={classes!("text-xs", "text-std-400", "cursor-pointer", "whitespace-nowrap")}
                title={"Show the columns you hid"}
                onclick={on_show_all.reform(|_| ())}
            >
                {format!("+{hidden}")}
            </button>
        }
    });

    html! {
        <thead>
            <tr>
                for i in 0..skip {
                    <th>
                        if i == 0 {
                            {show_all.clone().unwrap_or_default()}
                        }
                    </th>
                }
                for (column, src) in headers {
                    <th
                        data_docs={src.docs()}
                        title={on_hide.as_ref().map(|_| "Click to hide this column")}
                        class={classes!(on_hide.as_ref().map(|_| "cursor-pointer"))}
                        onclick={on_hide.clone().map(|on_hide| on_hide.reform(move |_| column))}
                    >
                        <Image
                            {src}
                            class={classes!(
                                "flex", "items-center",
                                "justify-center",
                                "place-self-center",
                                "w-8", "h-8"
                            )}
                        />
                    </th>
                }
            </tr>
        </thead>
    }
}
