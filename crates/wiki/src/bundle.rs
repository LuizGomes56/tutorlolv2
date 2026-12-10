//! Offline update bundles: every file the update downloads from the internet to
//! build the app (the wiki, Riot's CDN data and ranked matches), packed in one `tar.zst` archive
//! with a [`Manifest`]. Images are left out: the app compiles without them and
//! they are most of the size. Everything else the update does (parsing, the build) only
//! reads these files, so a machine without network access, or a CI job, can run
//! it from the bundle alone, see [`create`] and [`extract`].
//!
//! Downloads are skipped when their file exists, so the update finds every file of
//! an extracted bundle and requests nothing. [`go_offline`] makes any request that
//! would still happen fail, naming the missing file, rather than reach the network

use crate::{HTTP_CLIENT, MayFail};
use serde::{Deserialize, Serialize};
use std::{
    collections::BTreeSet,
    path::{Component, Path, PathBuf},
    sync::{
        Mutex,
        atomic::{AtomicBool, Ordering},
    },
    time::{SystemTime, UNIX_EPOCH},
};

/// Where [`create`] saves bundles by default, as `bundles/16.24.1.tar.zst`
pub const DIR: &str = "bundles";

/// Name of the [`Manifest`] inside a bundle
pub const MANIFEST: &str = "bundle.json";

/// Zstandard level. Images are most of a bundle and already compressed, so a higher
/// level costs minutes for little gain
const LEVEL: i32 = 9;

/// Ranked matches, kept apart from the recorded downloads: they are a pool shared
/// by every patch, so the whole folder is bundled, without its parsed output
const STATS: &str = "cache/stats";

/// Files downloaded since [`start_recording`], `None` while not recording
static RECORDED: Mutex<Option<BTreeSet<PathBuf>>> = Mutex::new(None);

static OFFLINE: AtomicBool = AtomicBool::new(false);

/// [`Manifest::missing`] of the bundle the offline update runs from
static MISSING: Mutex<BTreeSet<PathBuf>> = Mutex::new(BTreeSet::new());

/// Whether `path` failed to download when the bundle was created, see
/// [`Manifest::missing`]
pub fn was_missing(path: impl AsRef<Path>) -> bool {
    MISSING
        .lock()
        .is_ok_and(|missing| missing.contains(path.as_ref()))
}

/// What a bundle holds
#[derive(Clone, Debug, Deserialize, Serialize, PartialEq)]
pub struct Manifest {
    /// Game version of the data, as `16.24.1`, which the update uses
    pub version: String,
    /// Unix time of the creation, in seconds
    pub created: u64,
    /// Every file of the bundle, relative to the repository root
    pub files: Vec<PathBuf>,
    /// Downloads that failed when the bundle was created, as pages missing on the
    /// wiki. Offline, they fail the same way rather than as absent from the bundle
    #[serde(default)]
    pub missing: Vec<PathBuf>,
}

/// Records every file downloaded from now on, including the ones skipped because
/// they exist, which belong to the bundle as well
pub fn start_recording() {
    if let Ok(mut recorded) = RECORDED.lock() {
        *recorded = Some(BTreeSet::new());
    }
}

/// Stops recording, returning the files recorded since [`start_recording`]
pub fn stop_recording() -> BTreeSet<PathBuf> {
    RECORDED
        .lock()
        .ok()
        .and_then(|mut recorded| recorded.take())
        .unwrap_or_default()
}

/// Called by every download with the file it saves to, or reads if it exists
pub fn record(path: impl AsRef<Path>) {
    if let Ok(mut recorded) = RECORDED.lock()
        && let Some(recorded) = recorded.as_mut()
    {
        recorded.insert(path.as_ref().to_path_buf());
    }
}

/// Makes every later request fail, see [`require_online`]
pub fn go_offline() {
    OFFLINE.store(true, Ordering::Relaxed);
}

pub fn is_offline() -> bool {
    OFFLINE.load(Ordering::Relaxed)
}

/// Called before every request, with what it would download. Offline, the file
/// should have come with the bundle, so its absence is an error
pub fn require_online(what: impl std::fmt::Display) -> MayFail {
    match is_offline() {
        true => Err(format!("[bundle] Offline, but {what} is not in the bundle").into()),
        false => Ok(()),
    }
}

/// Every file under `dir`, relative to `root`, that `keep` accepts
fn walk(root: &Path, dir: &Path, keep: &dyn Fn(&Path) -> bool, out: &mut Vec<PathBuf>) -> MayFail {
    let Ok(entries) = std::fs::read_dir(root.join(dir)) else {
        return Ok(());
    };

    for entry in entries {
        let entry = entry?;
        let path = dir.join(entry.file_name());

        match entry.file_type()?.is_dir() {
            true => walk(root, &path, keep, out)?,
            false if keep(&path) => out.push(path),
            false => {}
        }
    }

    Ok(())
}

/// Files of `cache/stats` that come from Riot's API: its JSON but the parsed
/// recommendations (backups are left out)
fn stats_files(root: &Path) -> MayFail<Vec<PathBuf>> {
    let output = crate::stats::output();
    let keep = |path: &Path| path.extension().is_some_and(|ext| ext == "json") && path != output;
    let mut files = Vec::new();

    walk(root, Path::new(STATS), &keep, &mut files)?;

    Ok(files)
}

/// Packs the archived cache `cache/{version}` whole, generated files included, into
/// `bundles/cache-{version}.tar.zst`. Extracting it restores the folder. Returns
/// where it was saved
pub fn archive(version: &str) -> MayFail<PathBuf> {
    if !crate::version::is_version(version) {
        return Err(format!("[bundle] {version:?} is not a game version").into());
    }

    let root = Path::new("");
    let dir = Path::new("cache").join(version);

    if !dir.is_dir() {
        return Err(format!("[bundle] {dir:?} does not exist").into());
    }

    let mut files = Vec::new();

    walk(root, &dir, &|_| true, &mut files)?;

    let out = Path::new(DIR).join(format!("{version}.tar.zst"));

    pack(
        root,
        &files.into_iter().collect(),
        &BTreeSet::new(),
        version,
        &out,
    )?;

    Ok(out)
}

/// Downloads everything the update needs, and only parses what a later download
/// depends on (the wiki's pages name the ones to download next). Ranked matches
/// are only downloaded with `RIOT_API_KEY`; the ones already cached are bundled
pub async fn download() -> MayFail {
    crate::version::check().await?;
    crate::run().await?;

    // Images are not needed to build the app, so they stay out of bundles
    HTTP_CLIENT.update_riot_cache().await?;

    match crate::env_var("RIOT_API_KEY") {
        Ok(_) => crate::stats::StatsConfig::default().download().await?,
        Err(e) => println!("[bundle] Ranked matches not downloaded, bundling the cached ones: {e}"),
    }

    Ok(())
}

/// Runs [`download`] and packs what it downloaded into `out`, by default
/// `bundles/{version}.tar.zst`. Returns where the bundle was saved
pub async fn create(out: Option<PathBuf>) -> MayFail<PathBuf> {
    println!("[fn] bundle::create");

    start_recording();

    let downloaded = download().await;
    let recorded = stop_recording();

    downloaded?;

    let root = Path::new("");

    // A download that failed (as a page missing on the wiki) is recorded but has no
    // file: the update handles its absence the same way offline
    let (mut files, missing): (BTreeSet<_>, BTreeSet<_>) = recorded
        .into_iter()
        .partition(|path| root.join(path).is_file());

    if !missing.is_empty() {
        println!(
            "[bundle] {} failed downloads have no file: {missing:?}",
            missing.len()
        );
    }

    files.extend(stats_files(root)?);

    let version = crate::lol_version().to_string();
    let out = out.unwrap_or_else(|| Path::new(DIR).join(format!("{version}.tar.zst")));

    pack(root, &files, &missing, &version, &out)?;

    Ok(out)
}

/// Packs `files`, relative to `root`, into the bundle `out`, with their manifest
pub fn pack(
    root: &Path,
    files: &BTreeSet<PathBuf>,
    missing: &BTreeSet<PathBuf>,
    version: &str,
    out: &Path,
) -> MayFail {
    let manifest = Manifest {
        version: version.to_string(),
        created: SystemTime::now().duration_since(UNIX_EPOCH)?.as_secs(),
        files: files.iter().cloned().collect(),
        missing: missing.iter().cloned().collect(),
    };

    if let Some(parent) = out.parent()
        && !parent.as_os_str().is_empty()
    {
        std::fs::create_dir_all(parent)?;
    }

    // Written aside and renamed, so an interrupted run leaves no partial bundle
    let partial = out.with_extension("partial");
    let mut encoder = zstd::Encoder::new(std::fs::File::create(&partial)?, LEVEL)?;
    let threads = std::thread::available_parallelism().map_or(1, |n| n.get() as u32);

    encoder.multithread(threads)?;

    let mut archive = tar::Builder::new(encoder);
    let json = serde_json::to_vec_pretty(&manifest)?;
    let mut header = tar::Header::new_gnu();

    header.set_size(json.len() as u64);
    header.set_mode(0o644);
    header.set_mtime(manifest.created);
    header.set_cksum();
    archive.append_data(&mut header, MANIFEST, json.as_slice())?;

    let packed = files.iter().try_for_each(|file| -> MayFail {
        check_relative(file)?;

        archive
            .append_path_with_name(root.join(file), file)
            .map_err(|e| format!("[bundle] Packing {file:?}: {e}"))?;

        Ok(())
    });

    if let Err(e) = packed {
        drop(archive);

        let _ = std::fs::remove_file(&partial);

        return Err(e);
    }

    archive.into_inner()?.finish()?;
    std::fs::rename(&partial, out)?;

    println!("[bundle] {} files of {version} -> {out:?}", files.len());

    Ok(())
}

/// Bundle paths are relative and stay inside the repository
fn check_relative(path: &Path) -> MayFail {
    match path
        .components()
        .all(|component| matches!(component, Component::Normal(_)))
    {
        true => Ok(()),
        false => {
            Err(format!("[bundle] {path:?} is not a relative path inside the repository").into())
        }
    }
}

/// Unpacks `bundle` into `root`, overwriting the files it holds, and returns its
/// manifest. Files of the cache that are not in the bundle are kept
pub fn extract(bundle: &Path, root: &Path) -> MayFail<Manifest> {
    println!("[fn] bundle::extract {bundle:?}");

    // `unpack_in` canonicalizes the root, which an empty path can't be
    let root = match root.as_os_str().is_empty() {
        true => Path::new("."),
        false => root,
    };

    let decoder = zstd::Decoder::new(std::fs::File::open(bundle)?)?;
    let mut archive = tar::Archive::new(decoder);
    let mut manifest = None;

    for entry in archive.entries()? {
        let mut entry = entry?;
        let path = entry.path()?.into_owned();

        check_relative(&path)?;

        match path == Path::new(MANIFEST) {
            true => manifest = Some(serde_json::from_reader::<_, Manifest>(&mut entry)?),
            // `unpack_in` refuses paths that leave `root`
            false => {
                entry.unpack_in(root)?;
            }
        }
    }

    let manifest = manifest.ok_or("[bundle] The bundle has no manifest")?;

    println!(
        "[bundle] {} files of {} extracted",
        manifest.files.len(),
        manifest.version
    );

    Ok(manifest)
}

/// Prepares an offline update from `bundle`: extracts it, uses its game version and
/// forbids requests, see [`go_offline`]
pub fn prepare_offline(bundle: &Path) -> MayFail<Manifest> {
    let manifest = extract(bundle, Path::new(""))?;

    crate::version::use_version(&manifest.version)?;

    if let Ok(mut missing) = MISSING.lock() {
        *missing = manifest.missing.iter().cloned().collect();
    }

    go_offline();

    Ok(manifest)
}

/// The manifest of `bundle`, without extracting it
pub fn read_manifest(bundle: &Path) -> MayFail<Manifest> {
    let decoder = zstd::Decoder::new(std::fs::File::open(bundle)?)?;
    let mut archive = tar::Archive::new(decoder);

    for entry in archive.entries()? {
        let mut entry = entry?;

        if entry.path()? == Path::new(MANIFEST) {
            return Ok(serde_json::from_reader(&mut entry)?);
        }
    }

    Err("[bundle] The bundle has no manifest".into())
}
