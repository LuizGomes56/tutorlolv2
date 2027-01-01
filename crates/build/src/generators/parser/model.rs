use crate::MayFail;
use heck::ToPascalCase;
use lazy_regex::regex;
use regex::Regex;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::{
    collections::{BTreeMap, HashMap},
    sync::LazyLock,
};
use types::StatName;

#[derive(Deserialize)]
pub struct RiotCdnItemGold {
    pub total: u32,
    pub purchasable: bool,
}

#[derive(Deserialize)]
pub struct RiotCdnItem {
    pub name: String,
    pub description: String,
    pub gold: RiotCdnItemGold,
    pub maps: HashMap<u16, bool>,
    #[serde(default)]
    pub from: Vec<String>,

    #[serde(default)]
    pub into: Vec<String>,
}

#[derive(Serialize, Deserialize)]
pub struct RiotCdn<T: core::hash::Hash + Eq = String, U = Value> {
    pub data: HashMap<T, U>,
}

#[derive(Deserialize)]
pub struct RiotCdnRuneTree {
    pub name: String,
    pub id: u32,
}

#[derive(Deserialize)]
pub struct RiotCdnRuneSlot {
    pub runes: Vec<RiotCdnRuneTree>,
}

#[derive(Deserialize)]
pub struct RiotCdnRune {
    pub name: String,
    pub id: u32,
    pub slots: Vec<RiotCdnRuneSlot>,
}

impl RiotCdnItem {
    /// Returns the value that will be added to key `prettified_stats` for each item.
    /// Depends on Riot API `item.json` and requires manual maintainance if a new XML tag is added
    pub fn pretiffy_stats(&self) -> MayFail<BTreeMap<StatName, u16>> {
        static TAGS: [&str; 4] = ["buffedStat", "nerfedStat", "attention", "ornnBonus"];
        static RE_TAG: LazyLock<Regex> = LazyLock::new(|| {
            let tags = TAGS.join("|");
            Regex::new(&format!(r#"<({tags})>(.*?)<\/({tags})>"#)).unwrap()
        });

        let mut result = BTreeMap::<_, _>::default();

        let lines = regex!(r"(.*?)<br>")
            .captures_iter(&self.description)
            .collect::<Vec<_>>();
        let mut line_index = 0usize;

        for caps in RE_TAG.captures_iter(&self.description) {
            let t = &caps[1];
            let v = caps[2].replace('%', "");
            let mut n = None;

            if line_index < lines.len() {
                let tag_strip = regex!(r"<\/?[^>]+(>|$)").replace_all(&lines[line_index][1], "");
                let cleaned = tag_strip.trim();

                if !cleaned.is_empty() {
                    n = Some(cleaned.to_string());
                }

                line_index += 1;
            }

            if TAGS.contains(&t)
                && let Some(n_val) = &n
            {
                let percent_prefix = regex!(r"^\s*\d+\s*%?\s*").replace(n_val, "");
                let j = percent_prefix.trim();

                if let Ok(num) = v.parse::<u16>()
                    && !j.is_empty()
                {
                    // These two have a flat stat of the same name
                    let stat = match j.to_pascal_case() {
                        stat if matches!(&stat[..], "MoveSpeed" | "MagicPenetration")
                            && caps[2].contains('%') =>
                        {
                            stat + "Percent"
                        }
                        stat => stat,
                    };

                    result.insert(stat, num);
                }
            }
        }

        let json = result
            .into_iter()
            .filter_map(|(stat, value)| {
                let variant = format!("{stat:?}")
                    .replace("CriticalStrikeChance", "CritChance")
                    .replace("CriticalStrikeDamage", "CritDamage");
                let key = serde_json::from_str(&variant).ok()?;
                Some((key, value))
            })
            .collect();

        Ok(json)
    }
}
