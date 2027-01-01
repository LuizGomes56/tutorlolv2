use crate::generators::parser::{
    model::{RiotCdnItem, RiotCdnItemGold},
    plain_name,
};
use heck::ToPascalCase;
use lazy_regex::regex;
use std::collections::BTreeMap;
use types::{MapMode, NameKey, StatName};
use wiki::items::{ItemRaw, item_parser::WikiItem};

/// Riot gives an item one id per game mode: its own four digits after a prefix, as 3078,
/// 223078 and 773078 for Trinity Force
pub const MODE_IDS: u32 = 10_000;

/// Prefix of the copies of Arena
const ARENA: u32 = 22;

/// Prefix of the copies of the classic mode, which has the items of old seasons. It isn't
/// supported, so an item takes nothing from them
const CLASSIC: u32 = 77;

/// Riot's number of the maps whose mode changes items
const MODE_MAPS: [(u16, MapMode); 2] = [(12, MapMode::Aram), (30, MapMode::Arena)];

/// What the wiki writes for the items whose id it doesn't know
const UNKNOWN_IDS: [u32; 2] = [9999, 999_999];

/// Every stat of an item on each mode that changes them
pub type ModeStats = Vec<(MapMode, Vec<(StatName, u16)>)>;

/// The items of the wiki and those only Riot lists, one of each. What changes on a mode is
/// in the formulas and stats of the item, see `map_damages` and [`Catalog::mode_stats`]
pub struct Catalog {
    pub items: BTreeMap<String, WikiItem>,
    /// The item of each id of Riot, and of those that only the wiki lists so far
    pub riot_ids: BTreeMap<u32, String>,
    /// Stats of the copies that Riot sells on each mode
    pub mode_stats: BTreeMap<String, ModeStats>,
}

impl Catalog {
    pub fn new(wiki: impl IntoIterator<Item = ItemRaw>, riot: &BTreeMap<u32, RiotCdnItem>) -> Self {
        let mut catalog = Self {
            items: BTreeMap::new(),
            riot_ids: BTreeMap::new(),
            mode_stats: BTreeMap::new(),
        };

        catalog.add_wiki(wiki);

        let mut names = catalog
            .items
            .iter()
            .map(|(key, item)| (Self::name_key(&item.name), key.clone()))
            .collect::<BTreeMap<_, _>>();

        // The names Riot gives to the wiki's items come first: `Kalista's Black Spear` is
        // the wiki's `Black Spear`, and so is every other item of that name
        let wiki_ids = catalog
            .items
            .iter()
            .map(|(key, item)| (item.id, key))
            .collect::<BTreeMap<_, _>>();

        for (id, key) in wiki_ids {
            if let Some(cdn_item) = riot.get(&id) {
                catalog.riot_ids.insert(id, key.clone());
                names
                    .entry(Self::name_key(&cdn_item.name))
                    .or_insert_with(|| key.clone());
            }
        }

        // In the order of their ids, so an item comes before its copies
        for (&id, cdn_item) in riot {
            let name = Self::name_key(&cdn_item.name);

            if name.is_empty() || catalog.riot_ids.contains_key(&id) {
                continue;
            }

            let arena_copy = || {
                (id / MODE_IDS == ARENA)
                    .then(|| catalog.riot_ids.get(&(id % MODE_IDS)))
                    .flatten()
            };

            let key = names
                .get(&name)
                .or_else(arena_copy)
                .cloned()
                .unwrap_or_else(|| Self::key(&plain_name(&cdn_item.name)));

            names.entry(name).or_insert_with(|| key.clone());
            catalog.riot_ids.insert(id, key);
        }

        catalog.add_riot(riot);

        // The wiki may list an item before Riot's data does
        for (key, item) in &catalog.items {
            if !UNKNOWN_IDS.contains(&item.id) {
                catalog
                    .riot_ids
                    .entry(item.id)
                    .or_insert_with(|| key.clone());
            }
        }

        catalog
    }

    /// Name of the variant, as [`ItemRaw::into_native`] writes it
    fn key(name: &str) -> String {
        name.replace("'s", "s").to_pascal_case()
    }

    /// What two names of one item share: `The Black Cleaver` is `Black Cleaver`
    fn name_key(name: &str) -> String {
        let name = plain_name(name);
        let name = name.strip_prefix("The ").unwrap_or(&name);

        NameKey::<1024>::new(name)
            .expect("a name over 1024 bytes")
            .as_str()
            .to_owned()
    }

    fn add_wiki(&mut self, wiki: impl IntoIterator<Item = ItemRaw>) {
        for mut raw in wiki {
            // `Stat Bonus (Arena)` and `Stat Bonus (ARAM: Mayhem)`
            raw.name = regex!(r" \((?:Arena|ARAM|ARAM: Mayhem)\)$")
                .replace(&raw.name, "")
                .into_owned();

            let item = raw.into_native();

            match self.items.get_mut(&item.item_id) {
                Some(known) => known.modes.extend(item.modes),
                None => {
                    self.items.insert(item.item_id.clone(), item);
                }
            }
        }
    }

    /// Completes the wiki's items with Riot's data, and adds the ones it doesn't have
    fn add_riot(&mut self, riot: &BTreeMap<u32, RiotCdnItem>) {
        let mut copies = BTreeMap::<&str, Vec<u32>>::new();

        for (&id, key) in &self.riot_ids {
            copies.entry(key).or_default().push(id);
        }

        for (key, mut ids) in copies {
            // An item that only the classic mode has keeps its ids
            if ids.iter().any(|id| id / MODE_IDS != CLASSIC) {
                ids.retain(|id| id / MODE_IDS != CLASSIC);
            }

            if let Some(item) = self.items.get_mut(key) {
                // See `UNKNOWN_IDS`
                if !ids.contains(&item.id) {
                    item.id = ids[0];
                }

                item.purchasable = riot[&item.id].gold.purchasable;

                let mode_stats = Self::stats_of_modes(item.id, &ids, riot);

                self.mode_stats.insert(key.into(), mode_stats);
                continue;
            }

            let id = ids[0];
            let cdn_item = &riot[&id];
            let RiotCdnItemGold {
                total, purchasable, ..
            } = cdn_item.gold;

            let mut modes = BTreeMap::new();

            for (map, &on) in ids.iter().flat_map(|id| &riot[id].maps) {
                *modes.entry(map.to_string()).or_default() |= on;
            }

            let item = WikiItem {
                id,
                name: plain_name(&cdn_item.name),
                item_id: key.into(),
                tier: Some(match total {
                    0..750 => 1,
                    750..2000 => 2,
                    _ => 3,
                }),
                modes,
                stats: cdn_item
                    .pretiffy_stats()
                    .unwrap_or_default()
                    .into_iter()
                    .map(|(stat, value)| ((stat as u8).to_string(), value as _))
                    .collect(),
                effects: Default::default(),
                recipe: cdn_item.from.clone(),
                buy: Some(total as _),
                purchasable,
                custom: true,
            };

            let mode_stats = Self::stats_of_modes(id, &ids, riot);

            self.mode_stats.insert(key.into(), mode_stats);
            self.items.insert(key.into(), item);
        }
    }

    /// Stats that the copies in `ids` give to the item `id`. Riot tells the maps each one
    /// is sold on: a mode that doesn't sell `id` sells one of its copies instead
    fn stats_of_modes(id: u32, ids: &[u32], riot: &BTreeMap<u32, RiotCdnItem>) -> ModeStats {
        let stats = |id| riot[&id].pretiffy_stats().unwrap_or_default();
        let own = stats(id);

        MODE_MAPS
            .into_iter()
            .filter_map(|(map, mode)| {
                let sold = |id: &u32| riot[id].maps.get(&map) == Some(&true);

                if sold(&id) {
                    return None;
                }

                let copy = stats(ids.iter().copied().find(sold)?);

                (copy != own).then(|| (mode, copy.into_iter().collect()))
            })
            .collect()
    }
}
