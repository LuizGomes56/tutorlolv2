//! Gold value of one point of each stat, from `Module:Gold_value/data`: the price
//! of the stat on the cheapest item that gives only it, as Long Sword's attack damage

use crate::{HTTP_CLIENT, JsonWrite, MayFail};
use mlua::{Lua, Table};
use serde::{Deserialize, Serialize};
use std::{collections::BTreeMap, str::FromStr};
use types::StatName;

pub const RAW_PATH: &str = "cache/wiki/gold_value/data.lua";
pub const FULL_PATH: &str = "cache/wiki/gold_value/full.json";
const MODULE: &str = "Module:Gold_value/data?action=raw";

/// Gold per point of each stat the module lists. Its historical stats, which no
/// [`StatName`] stands for (as cooldown reduction), are left out
#[derive(Clone, Debug, Default, Deserialize, Serialize, PartialEq)]
pub struct GoldValues(pub BTreeMap<StatName, f64>);

impl GoldValues {
    pub fn from_lua(src: &str) -> MayFail<Self> {
        let lua = Lua::new();
        let module: Table = lua.load(src).eval().map_err(|e| e.to_string())?;
        // Whether the value comes from an item still in the game, see below
        let mut values = BTreeMap::<StatName, (bool, f64)>::new();

        for pair in module.pairs::<String, Table>() {
            let (key, entry) = pair.map_err(|e| e.to_string())?;
            let value: f64 = entry
                .get("val")
                .map_err(|e| format!("[gold_value] {key}: {e}"))?;

            let current = entry
                .get::<Option<String>>("item")
                .map_err(|e| format!("[gold_value] {key}: {e}"))?
                .is_some();

            // Historical keys may name the same stat (`hp5flat` and `hp5`). The entry
            // with an item is the current one; Lua's order of pairs is not stable
            if let Ok(stat) = StatName::from_str(&key)
                && values.get(&stat).is_none_or(|&(old, _)| current && !old)
            {
                values.insert(stat, (current, value));
            }
        }

        let values = values
            .into_iter()
            .map(|(stat, (_, value))| (stat, value))
            .collect::<BTreeMap<_, _>>();

        // The module is only useful if it still prices the main stats
        for stat in [
            StatName::AttackDamage,
            StatName::AbilityPower,
            StatName::Health,
        ] {
            if !values.contains_key(&stat) {
                return Err(format!("[gold_value] {stat:?} has no gold value").into());
            }
        }

        Ok(Self(values))
    }
}

pub async fn download() -> MayFail {
    println!("[fn] gold_value::download");

    HTTP_CLIENT
        .fetch_raw(std::path::Path::new(RAW_PATH), MODULE)
        .await
}

pub fn parse() -> MayFail {
    println!("[fn] gold_value::parse");
    GoldValues::from_lua(&crate::read_to_string(RAW_PATH)?)?.write_file(FULL_PATH)
}

pub async fn run() -> MayFail {
    download().await?;
    parse()
}
