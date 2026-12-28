use crate::{FORMULA_DOCS_ENV, MayFail};
use rayon::prelude::*;
use std::{
    collections::BTreeSet,
    path::{Path, PathBuf},
    process::Command,
};

/// The repository containing this build dependency, independent of the launch directory.
pub fn project_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .ancestors()
        .nth(2)
        .unwrap()
        .to_owned()
}

#[derive(Debug, Clone)]
pub struct BuildContext {
    pub root: PathBuf,
    pub out: PathBuf,
    pub docs: bool,
    pub export_json: bool,
}

impl BuildContext {
    pub fn new(root: impl AsRef<Path>, out: impl AsRef<Path>, docs: bool) -> MayFail<Self> {
        let root = root
            .as_ref()
            .canonicalize()
            .map_err(|e| format!("Invalid build root {:?}: {e}", root.as_ref()))?;

        let out = root.join(out);

        Ok(Self {
            root,
            out,
            docs,
            export_json: false,
        })
    }

    pub fn from_env() -> MayFail<Self> {
        let out = std::env::var_os("OUT_DIR").ok_or("OUT_DIR is required for a Cargo build")?;

        Self::new(
            project_root(),
            out,
            std::env::var_os(FORMULA_DOCS_ENV).is_some(),
        )
    }

    /// Inputs the build can't run without. Folders stand for every file in them
    const REQUIRED: [&str; 16] = [
        "crates/build/src/generators/champions",
        "crates/build/src/generators/items",
        "crates/build/src/generators/runes",
        "cache/wiki/champions/full.json",
        "cache/wiki/champions/model.json",
        "cache/wiki/items/full.json",
        "cache/wiki/items/data.lua",
        "cache/wiki/runes/full.json",
        "cache/wiki/runes",
        "cache/wiki/spells/full.json",
        "cache/wiki/gold_value/full.json",
        "cache/wiki/monsters/full.json",
        "cache/wiki/rules/full.json",
        "cache/riot/items.json",
        "cache/riot/runes.json",
        "cache/riot/champion_languages.json",
    ];

    /// Inputs the build runs without
    const OPTIONAL: [&str; 4] = [
        "cache/wiki/map_changes/full.json",
        "cache/riot/item_languages.json",
        "cache/riot/rune_languages.json",
        "cache/app/recommendations.json",
    ];

    pub fn inputs(&self) -> Vec<PathBuf> {
        let required = Self::REQUIRED.into_iter().map(|path| self.root.join(path));

        // Cargo repeatedly rebuilds for nonexistent paths. Watch the nearest
        // existing parent until the optional files appear.
        let optional = Self::OPTIONAL.into_iter().map(|path| {
            let mut path = self.root.join(path);

            while !path.exists() && path != self.root {
                path.pop();
            }

            path
        });

        required.chain(optional).collect()
    }

    /// Packs the game data this build reads into `out`, so that a machine without
    /// the cache can build `math`: `.github/workflows/performance.yml` downloads it.
    /// It has the parsed files, unlike the bundles of `wiki bundle create`, which
    /// hold the downloads they are parsed from
    pub fn bundle(&self, version: &str, out: &Path) -> MayFail {
        let optional = Self::OPTIONAL
            .into_iter()
            .filter(|path| self.root.join(path).exists());

        let mut files = BTreeSet::new();

        for path in Self::REQUIRED
            .into_iter()
            .chain(optional)
            .map(Path::new)
            .filter(|path| path.starts_with("cache"))
        {
            match self.root.join(path).is_dir() {
                true => files.extend(wiki::bundle::files(&self.root, path)?),
                false => {
                    files.insert(path.to_owned());
                }
            }
        }

        wiki::bundle::pack(&self.root, &files, &BTreeSet::new(), version, out)
    }
}

pub fn run_formatter(command: &mut Command) -> MayFail {
    // rustfmt formats each file on its own, so batches run in parallel: one process
    // formats ~800 generated files in seconds, mostly on a single core. Windows has
    // a small command-line budget and generated files have long UNC paths, so a
    // batch never takes more than 32 files.
    const MAX_BATCH: usize = 32;

    let args = command
        .get_args()
        .map(std::ffi::OsStr::to_owned)
        .collect::<Vec<_>>();

    let first_file = args
        .iter()
        .position(|arg| Path::new(arg).extension().is_some_and(|ext| ext == "rs"));

    let Some(first_file) = first_file else {
        return run_formatter_once(command);
    };

    let files = &args[first_file..];
    let batch_size = files
        .len()
        .div_ceil(rayon::current_num_threads())
        .clamp(1, MAX_BATCH);

    files.par_chunks(batch_size).try_for_each(|files| {
        let mut batch = Command::new(command.get_program());

        batch.args(&args[..first_file]).args(files);

        if let Some(dir) = command.get_current_dir() {
            batch.current_dir(dir);
        }

        for (key, value) in command.get_envs() {
            if let Some(value) = value {
                batch.env(key, value);
            } else {
                batch.env_remove(key);
            }
        }

        run_formatter_once(&mut batch)
    })
}

fn run_formatter_once(command: &mut Command) -> MayFail {
    let output = command
        .output()
        .map_err(|e| format!("Failed to start rustfmt: {e}"))?;

    if !output.status.success() {
        return Err(format!(
            "rustfmt failed ({}): {}",
            output.status,
            String::from_utf8_lossy(&output.stderr)
        )
        .into());
    }

    Ok(())
}
