use {
    crate::{
        MayFail,
        generators::{GeneratorExt, utils::SaveTo},
    },
    heck::{ToShoutySnakeCase, ToSnakeCase},
    lazy_regex::regex,
    rayon::iter::{IntoParallelRefIterator, ParallelIterator},
    serde::{Deserialize, Serialize, de::DeserializeOwned},
    serde_json::Value,
    std::{
        collections::{BTreeMap, BTreeSet},
        ops::{Index, IndexMut},
        path::Path,
        sync::OnceLock,
    },
    types::{AttackType, DamageIndex, GameMap, MapMode, NameKey, Tag},
    wiki::{
        JsonRead, JsonWrite,
        champions::WikiChampion,
        items::item_parser::WikiItem,
        map_changes::{self, ChangeTarget, MapChanges, change::Amount},
        runes::WikiRune,
        wikitext::Formula,
    },
};

pub mod champions;
pub mod items;
pub mod model;
pub mod monster_caps;
pub mod native_maps;
pub mod runes;

/// Text of a formula that is 0 everywhere
pub use wiki::ZERO;

/// Changes of every game mode, by the code of its module. Loaded once from the
/// cache by whichever parser runs first, and empty when the cache has none, as
/// in tests
static MAP_CHANGES: OnceLock<BTreeMap<String, MapChanges>> = OnceLock::new();

/// Loads [`MAP_CHANGES`] from `root`, once
pub fn load_map_changes(root: &Path) -> MayFail {
    if MAP_CHANGES.get().is_some() {
        return Ok(());
    }

    let map_changes = match root.join(map_changes::full_path()) {
        path if path.exists() => BTreeMap::from_file(path)?,
        _ => {
            println!("cargo:warning=No map changes in the cache, every map uses the same formulas");
            BTreeMap::new()
        }
    };

    let _ = MAP_CHANGES.set(map_changes);

    Ok(())
}

/// Every mode's changes, empty until [`load_map_changes`] runs
pub fn map_changes() -> impl Iterator<Item = &'static MapChanges> {
    MAP_CHANGES.get().into_iter().flat_map(BTreeMap::values)
}

/// The mode that every map of a module shares, which closures branch on
pub fn single_mode(maps: &[GameMap], id: &str) -> MayFail<MapMode> {
    match maps
        .iter()
        .map(|map| map.mode())
        .collect::<BTreeSet<_>>()
        .into_iter()
        .collect::<Vec<_>>()[..]
    {
        [MapMode::Default] => Err(format!("[{id}] Maps {maps:?} have no mode").into()),
        [mode] => Ok(mode),
        _ => Err(format!("[{id}] Maps {maps:?} have different modes").into()),
    }
}

/// Entities whose generators read the changes of game modes, to give constants
/// their values on each mode
pub trait WithMapChanges {
    /// Whether a change of `target` is a change of this entity
    fn is_map_target(&self, target: &ChangeTarget) -> bool;

    fn mapped_formula(&self, effect: &str, attack: AttackType, formula: Formula) -> MayFail<Formula>
    where
        Self: Sized,
    {
        native_maps::map_formula(self, effect, attack, formula)
    }

    fn mapped_formula_with(
        &self,
        effect: &str,
        attack: AttackType,
        formula: Formula,
        options: native_maps::MapOptions<'_>,
    ) -> MayFail<Formula>
    where
        Self: Sized,
    {
        native_maps::map_formula_with(self, effect, attack, formula, options)
    }

    /// Values of the changes of this entity named `part` on each mode, as the
    /// "Eminence base bonus attack" of "Eminence base bonus attack damage changed
    /// to {{rd|15|10}}". Fails when the modes no longer name it, as the wiki
    /// changed, unless there are no changes at all, as in tests
    fn map_values(&self, part: &str) -> MayFail<Vec<(MapMode, Amount)>> {
        let mut result = Vec::new();
        let mut any = false;

        for changes in map_changes() {
            any = true;

            for entry in changes
                .entries
                .values()
                .filter(|e| self.is_map_target(&e.target))
            {
                for change in &entry.changes {
                    if let Some((name, amount)) = change.kind.part_amount()
                        && name.eq_ignore_ascii_case(part)
                    {
                        result.push((single_mode(&changes.maps, part)?, amount.clone()));
                    }
                }
            }
        }

        if any && result.is_empty() {
            return Err(format!("No game mode changes {part:?} anymore").into());
        }

        Ok(result)
    }

    /// Changes of this entity on each mode whose text matches `pattern`, to
    /// capture values from as from descriptions. Fails like [`Self::map_values`]
    fn map_texts(&self, pattern: &lazy_regex::Regex) -> MayFail<Vec<(MapMode, String)>> {
        let mut result = Vec::new();
        let mut any = false;

        for changes in map_changes() {
            any = true;

            for entry in changes
                .entries
                .values()
                .filter(|e| self.is_map_target(&e.target))
            {
                for change in entry.changes.iter().filter(|c| pattern.is_match(&c.text)) {
                    let mode = single_mode(&changes.maps, pattern.as_str())?;
                    result.push((mode, change.text.clone()));
                }
            }
        }

        if any && result.is_empty() {
            return Err(
                format!("No game mode change matches {:?} anymore", pattern.as_str()).into(),
            );
        }

        Ok(result)
    }
}

/// Whether an item or rune has no formula that game modes change
pub fn no_map_damages(map_damages: &[Vec<(MapMode, String)>; 4]) -> bool {
    map_damages.iter().all(Vec::is_empty)
}

pub trait MapValueExt {
    fn riot_id(&self) -> u32;
    fn name(&self) -> &str;
}

impl MapValueExt for WikiChampion {
    fn riot_id(&self) -> u32 {
        panic!("Champions can't have riot_id fields")
    }

    fn name(&self) -> &str {
        &self.name
    }
}

impl MapValueExt for WikiItem {
    fn riot_id(&self) -> u32 {
        self.id
    }

    fn name(&self) -> &str {
        &self.name
    }
}

impl MapValueExt for WikiRune {
    fn riot_id(&self) -> u32 {
        self.riot_id as _
    }

    fn name(&self) -> &str {
        &self.name
    }
}

pub type GeneratorFnSig<T, U> = fn(T) -> MayFail<Box<dyn GeneratorExt<U>>>;

/// Riot's name as the game shows it. A few carry markup and a price after the name:
/// `<rarityLegendary>Fire at Will</rarityLegendary><br><subtitleLeft>…`
pub fn plain_name(name: &str) -> String {
    let name = name.split("<br>").next().unwrap_or_default();

    regex!("<[^>]*>").replace_all(name, "").into_owned()
}

#[allow(dead_code)]
pub trait Parser<T, U>
where
    Self: Sized + Sync,
    T: Clone + DeserializeOwned + MapValueExt + Send + Sync + 'static,
    U: TryFrom<T, Error = Box<dyn core::error::Error + Send + Sync>> + Serialize,
{
    const TAG: Tag;
    const FN: fn(&str) -> Option<GeneratorFnSig<T, U>>;

    fn from_root(root: &Path) -> MayFail<Self>;

    fn new() -> MayFail<Self> {
        Self::from_root(&crate::project_root())
    }

    fn map(&self) -> &BTreeMap<String, T>;
    fn create_methods(&self, result: &mut String, id: &str) -> MayFail<bool>;

    fn generator_trait() -> &'static str {
        "Generator"
    }

    fn generator_declarations(modules: &str) -> String {
        let tag = Self::TAG.as_ref();
        format!("use crate::generators::imports::{tag}::*;\ncrate::decl_{tag}!(\n{modules}\n);")
    }

    /// Attach catalog-wide metadata after the entity's custom generator has run.
    fn prepare(&self, _id: &str, _value: &mut U) {}

    fn tag(&self) -> Tag {
        Self::TAG
    }

    fn len(&self) -> usize {
        self.map().len()
    }

    fn is_empty(&self) -> bool {
        self.len() == 0
    }

    /// File of the names of each entity in every language the game client uses,
    /// written by the wiki crate and keyed as [`Parser::language_keys`]
    const LANGUAGES: &str;

    /// Every id of Riot, in order, with the entity it belongs to
    fn riot_ids(&self) -> Vec<(u32, &str)> {
        let mut ids = self
            .map()
            .iter()
            .map(|(key, value)| (value.riot_id(), key.as_str()))
            .collect::<Vec<_>>();

        // Stable, so the first entity of a repeated id keeps it
        ids.sort_by_key(|(id, _)| *id);
        ids.dedup_by_key(|(id, _)| *id);
        ids
    }

    /// The number of ids that each game mode has, if an entity has one per mode. They
    /// all are the same modulo it
    fn riot_id_modes() -> Option<u32> {
        None
    }

    /// The entity of each key of [`Parser::LANGUAGES`]: Riot's data of each language
    /// names items and runes by their ids
    fn language_keys(&self) -> Vec<(String, &str)> {
        self.riot_ids()
            .into_iter()
            .map(|(id, key)| (id.to_string(), key))
            .collect()
    }

    /// Names of an entity that no language of Riot's data holds
    fn more_aliases(key: &str) -> &'static [&'static str] {
        let _ = key;
        &[]
    }

    /// Names of each entity in every language the game client uses, extra
    /// aliases of [`Parser::name_lookup`]. A missing [`Parser::LANGUAGES`], as in
    /// bundles made before it was downloaded, keeps the English names only
    fn language_aliases(&self, root: &Path) -> MayFail<Option<BTreeMap<String, Vec<String>>>> {
        let path = root.join(Self::LANGUAGES);
        let names = match std::fs::read(&path) {
            Ok(bytes) => serde_json::from_slice::<BTreeMap<String, Vec<String>>>(&bytes)
                .map_err(|e| format!("Invalid languages {path:?}: {e}"))?,
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => {
                println!(
                    "[{}] {path:?} is missing: names are English only",
                    Self::TAG.as_ref()
                );
                return Ok(None);
            }
            Err(e) => return Err(format!("Reading languages {path:?}: {e}").into()),
        };

        let mut aliases = self
            .keys()
            .map(|key| {
                let more = Self::more_aliases(key);
                (key.to_owned(), more.iter().map(|&a| a.into()).collect())
            })
            .collect::<BTreeMap<_, Vec<_>>>();

        for (language_key, key) in self.language_keys() {
            let names = names.get(&language_key).into_iter().flatten();

            aliases
                .get_mut(key)
                .ok_or_else(|| format!("{language_key} belongs to {key}, which isn't listed"))?
                .extend(names.map(|name| plain_name(name)));
        }

        Ok(Some(aliases))
    }

    fn name_lookup(&self, extras: Option<BTreeMap<String, Vec<String>>>) -> String {
        let enum_name = Self::TAG.enum_name();

        let aliases_by_key = self
            .map()
            .iter()
            .map(|(key, value)| {
                let extras = extras
                    .as_ref()
                    .and_then(|extras| extras.get(key))
                    .into_iter()
                    .flatten()
                    .map(String::as_str);

                let aliases = [key, value.name()]
                    .into_iter()
                    .chain(extras)
                    .map(|name| NameKey::<1024>::new(name).expect("a name over 1024 bytes"))
                    .map(|alias| alias.as_str().to_owned())
                    .filter(|alias| !alias.is_empty())
                    .collect::<BTreeSet<_>>();

                (key.as_str(), value, aliases)
            })
            .collect::<Vec<_>>();

        // Two items may have the same name in some language. It goes to the variant with
        // the lowest riot id, so `FromStr` resolves the same way on every build
        let mut owners = BTreeMap::<&str, (&str, u32)>::new();

        for (key, value, aliases) in &aliases_by_key {
            let rank = match Self::TAG {
                Tag::Champions => 0,
                _ => value.riot_id(),
            };

            for alias in aliases {
                owners
                    .entry(alias)
                    .and_modify(|owner| {
                        if rank < owner.1 {
                            *owner = (key, rank);
                        }
                    })
                    .or_insert((key, rank));
            }
        }

        let longest = owners.keys().map(|alias| alias.len()).max().unwrap_or(0);
        let owners = &owners;
        let arguments = aliases_by_key
            .iter()
            .flat_map(|(key, _, aliases)| {
                aliases
                    .iter()
                    .filter(move |alias| owners[alias.as_str()].0 == *key)
                    .map(move |alias| format!("{alias:?} => {enum_name}::{key}"))
            })
            .collect::<Vec<_>>()
            .join(",");

        // `hashify` builds a perfect hash table at macro expansion, which benchmarks
        // around 3x faster than `phf` and over 5x faster than a `match` on these aliases
        format!(
            "impl {enum_name} {{
                /// Resolves a name in any supported language to its variant. Case, spaces
                /// and punctuation don't matter, see [`types::NameKey`]
                pub fn from_name(name: &str) -> Option<Self> {{
                    let get = |name: &[u8]| {{
                        hashify::map_ignore_case!(name, {enum_name}, {arguments}).copied()
                    }};

                    // Most names are their own key once the case of `A` to `Z` is ignored,
                    // and `realtime` reads ten on each call
                    get(name.as_bytes())
                        .or_else(|| get(types::NameKey::<{longest}>::new(name)?.as_bytes()))
                }}
            }}"
        )
    }

    fn id_enum(&self) -> String {
        let enum_name = Self::TAG.enum_name();

        let riot_id_conv = if !matches!(Self::TAG, Tag::Champions) {
            // Sorted by riot id so `from_riot_id` is a binary search over a table instead
            // of a jump table with one arm per variant
            let all = self.riot_ids();
            let owners = all.iter().copied().collect::<BTreeMap<_, _>>();

            // The copies of a mode are found by their last digits, so only the ones that
            // belong to another item are listed
            let riot_ids = all
                .iter()
                .filter(|(id, key)| {
                    Self::riot_id_modes()
                        .is_none_or(|modes| *id < modes || owners.get(&(id % modes)) != Some(key))
                })
                .collect::<Vec<_>>();

            let (doc, other_modes) = match Self::riot_id_modes() {
                Some(modes) => (
                    "The variant of an id of Riot, which has one per game mode",
                    format!("None if id >= {modes} => Self::find_riot_id(id % {modes}),"),
                ),
                None => ("The variant of an id of Riot", String::new()),
            };

            format!(
                "impl {enum_name} {{
                    const SORTED_RIOT_IDS: [u32; {len}] = [{ids}];
                    const SORTED_RIOT_ID_VARIANTS: [Self; {len}] = [{variants}];

                    /// {doc}
                    pub const fn from_riot_id(id: u32) -> Option<Self> {{
                        match Self::find_riot_id(id) {{
                            {other_modes}
                            found => found,
                        }}
                    }}

                    const fn find_riot_id(id: u32) -> Option<Self> {{
                        let (mut lo, mut hi) = (0, Self::SORTED_RIOT_IDS.len());
                        while lo < hi {{
                            let mid = lo + (hi - lo) / 2;
                            let key = Self::SORTED_RIOT_IDS[mid];
                            if key == id {{
                                return Some(Self::SORTED_RIOT_ID_VARIANTS[mid]);
                            }}
                            if key < id {{ lo = mid + 1 }} else {{ hi = mid }}
                        }}
                        None
                    }}
                }}",
                len = riot_ids.len(),
                ids = riot_ids
                    .iter()
                    .map(|(riot_id, _)| riot_id.to_string())
                    .collect::<Vec<_>>()
                    .join(","),
                variants = riot_ids
                    .iter()
                    .map(|(_, key)| format!("Self::{key}"))
                    .collect::<Vec<_>>()
                    .join(","),
            )
        } else {
            String::new()
        };

        format!(
            "#[derive(
                Clone,
                Copy,
                Debug,
                Eq,
                Hash,
                Ord,
                PartialEq,
                PartialOrd,
                strum::EnumCount,
                strum::VariantArray,
                strum::VariantNames,
                strum::FromRepr
            )]
            #[repr({repr})]
            pub enum {enum_name} {{{variants}}}
            {riot_id_conv}",
            repr = Self::TAG.repr(),
            variants = self.keys().collect::<Vec<_>>().join(","),
        )
    }

    fn data_variable(&self) -> String {
        let vtype = Self::TAG.enum_name().trim_end_matches("Id");
        let var = format!("{}S_DATA", vtype.to_uppercase());

        let enum_name = Self::TAG.enum_name();
        let folder = Self::TAG.as_ref();

        let mut data = format!(
            "pub static {var}: [&crate::libgen::globals::{vtype}; <{enum_name} as strum::EnumCount>::COUNT] = ["
        );

        for id in self.keys() {
            let upper_id = id.to_shouty_snake_case();
            let lower_id = id.to_snake_case();

            data.push_str(&format!(
                "&crate::libgen::{folder}::{lower_id}::{upper_id},"
            ));
        }

        data.push_str("];");
        data
    }

    fn keys(&self) -> impl Iterator<Item = &str> + Send + Sync {
        self.map().keys().map(String::as_str)
    }

    fn run_fn(&self, id: &str) -> MayFail<U> {
        let mut value = self
            .map()
            .get(id)
            .map(|data| {
                let data = data.clone();

                match Self::FN(id) {
                    Some(f) => f(data)?.call(),
                    None => U::try_from(data),
                }
            })
            .ok_or_else(|| format!("[WikiFactory::run] {id} not found"))??;

        self.prepare(id, &mut value);

        Ok(value)
    }

    fn run_all(&self) -> MayFail {
        self.run_all_in(&crate::project_root())
    }

    fn run_all_in(&self, root: &Path) -> MayFail {
        self.map()
            .keys()
            .collect::<Vec<_>>()
            .par_iter()
            .map(|id| {
                let data = self.run_fn(id)?;
                Ok(((*id).clone(), self.export(id, &data, root)?))
            })
            .collect::<MayFail<BTreeMap<_, _>>>()?
            .write_file(
                root.join("cache/app")
                    .join(Self::TAG.as_ref())
                    .with_extension("json"),
            )
    }

    fn export(&self, id: &str, data: &U, root: &Path) -> MayFail<Value> {
        #[derive(Serialize)]
        struct TaskResult<D> {
            #[serde(flatten)]
            data: D,
            stable: bool,
        }

        let generator_path = root
            .join("crates/build/src/generators/impls")
            .join(Self::TAG.as_ref())
            .join(id.to_snake_case())
            .with_extension("rs");

        let stable = match std::fs::read_to_string(&generator_path) {
            Ok(source) => !source.contains("#[warn(unstable_features)]"),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => false,
            Err(e) => {
                return Err(format!("Reading generator status {generator_path:?}: {e}").into());
            }
        };

        let value = serde_json::to_value(TaskResult { data, stable })?;

        value.write_file(
            root.join("cache/app")
                .join(Self::TAG.as_ref())
                .join(id)
                .with_extension("json"),
        )?;

        Ok(value)
    }

    fn run(&self, id: &str) -> MayFail {
        let data = self
            .run_fn(id)
            .map_err(|e| format!("Generating {} {id}: {e}", Self::TAG.as_ref()))?;

        self.export(id, &data, &crate::project_root())?;

        Ok(())
    }

    fn is_generator(id: &str) -> bool {
        wiki::read_to_string(SaveTo::GeneratorRaw(Self::TAG, id).path()).is_ok()
    }

    fn is_stable(id: &str) -> bool {
        if let Ok(data) = wiki::read_to_string(SaveTo::GeneratorRaw(Self::TAG, id).path())
            && !data.contains("#[warn(unstable_features)]")
        {
            return true;
        }

        false
    }

    fn progress(&self) {
        let mut stables = 0;
        let mut unstables = 0;

        for name in self.map().keys() {
            if !Self::is_generator(name) {
                continue;
            }

            if Self::is_stable(name) {
                stables += 1;
                continue;
            }

            unstables += 1;
        }

        let total = stables + unstables;
        let length = self.len();

        let print = |a, b, tag| {
            println!(
                "{a:>3} / {b:>3} {tag:<10} ({ratio:.1}%)",
                ratio = a as f32 / b as f32 * 100.0
            );
        };

        print(stables, total, "stable");
        print(unstables, total, "unstable");
        print(total, length, "generators");
    }

    fn create(&self, id: &str) -> MayFail {
        if !self.map().keys().any(|k| k == id) {
            return Err(format!("[WikiFactory::create] {id} not found").into());
        }

        if Self::is_stable(id) {
            println!("[stable] Skipping generator for {id:?}");
            return Ok(());
        }

        let mut result = format!(
            "use super::*;

            impl {generator_trait} for {id} {{
                #[warn(unstable_features)]
                fn generate(&mut self) -> MayFail {{ self",
            generator_trait = Self::generator_trait(),
        );

        let path = SaveTo::GeneratorRaw(Self::TAG, id).path();

        match self.create_methods(&mut result, id)? {
            true => {
                result.push_str(".end()}}");
                wiki::write(&path, result)
            }
            false => {
                wiki::remove_file(&path);
                Ok(())
            }
        }
    }

    fn create_all(&self) -> MayFail {
        let keys = self.map().keys().map(String::as_str).collect::<Vec<_>>();
        let tag = Self::TAG;

        let dir_loc = SaveTo::GeneratorDir(tag).path();
        let dir = Path::new(&dir_loc);

        let decl = dir.join("mod").with_extension("rs");

        keys.par_iter().try_for_each(|key| self.create(key))?;

        let modules = keys
            .iter()
            .copied()
            .filter(|key| {
                let loc = SaveTo::GeneratorRaw(Self::TAG, key).path();
                Path::new(&loc).exists()
            })
            .collect::<Vec<_>>()
            .join(",\n\t");

        let decl_content = Self::generator_declarations(&modules);

        wiki::write(&decl, decl_content)?;

        Ok(())
    }
}

pub fn likely_damages(text: &str) -> bool {
    let mut isad = false;

    for word in text.split(|c: char| !c.is_ascii_alphabetic()) {
        if word.is_empty() {
            continue;
        }

        if word.eq_ignore_ascii_case("damage") {
            return !isad;
        }

        isad = word.eq_ignore_ascii_case("attack");
    }

    false
}

pub fn infer_damage_type(result: &mut String, description: &str) {
    if let Some(dtype) = ["physical", "magic", "true"]
        .into_iter()
        .find(|d| description.to_lowercase().contains(d))
    {
        let alias = dtype
            .chars()
            .next()
            .map(|c| c.to_uppercase().collect::<String>() + &dtype[1..])
            .unwrap_or(dtype.to_string());

        result.push_str(&format!(".damage_type({alias})"));
    }
}

#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct DamageRange {
    pub min_dmg: String,
    pub max_dmg: String,
}

impl DamageRange {
    pub fn deals_damage(&self) -> [bool; 2] {
        [self.min_dmg != ZERO, self.max_dmg != ZERO]
    }
}

impl Index<DamageIndex> for DamageRange {
    type Output = String;

    fn index(&self, index: DamageIndex) -> &Self::Output {
        match index {
            DamageIndex::Min => &self.min_dmg,
            DamageIndex::Max => &self.max_dmg,
        }
    }
}

impl IndexMut<DamageIndex> for DamageRange {
    fn index_mut(&mut self, index: DamageIndex) -> &mut Self::Output {
        match index {
            DamageIndex::Min => &mut self.min_dmg,
            DamageIndex::Max => &mut self.max_dmg,
        }
    }
}

impl Default for DamageRange {
    fn default() -> Self {
        Self {
            min_dmg: ZERO.into(),
            max_dmg: ZERO.into(),
        }
    }
}
