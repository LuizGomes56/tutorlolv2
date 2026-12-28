use build::BuildContext;
use std::path::{Path, PathBuf};

const REQUIRED: [&str; 14] = [
    "cache/riot/champion_languages.json",
    "cache/riot/items.json",
    "cache/riot/runes.json",
    "cache/wiki/champions/full.json",
    "cache/wiki/champions/model.json",
    "cache/wiki/gold_value/full.json",
    "cache/wiki/items/data.lua",
    "cache/wiki/items/full.json",
    "cache/wiki/monsters/full.json",
    "cache/wiki/rules/full.json",
    "cache/wiki/runes/Electrocute/data.lua",
    "cache/wiki/runes/full.json",
    "cache/wiki/spells/full.json",
    "crates/build/src/generators/champions/aatrox.rs",
];

/// A repository in a new folder, with every file the build can't run without
fn repository(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!(
        "tutorlolv2-build-bundle-{name}-{}",
        std::process::id()
    ));

    let _ = std::fs::remove_dir_all(&dir);

    for file in REQUIRED {
        wiki::write(dir.join(file), file).unwrap();
    }

    dir
}

fn bundled(root: &Path) -> Vec<String> {
    let out = root.join("bundles/16.24.1-math.tar.zst");
    let context = BuildContext::new(root, "out", false).unwrap();

    context.bundle("16.24.1", &out).unwrap();

    let manifest = wiki::bundle::read_manifest(&out).unwrap();

    assert_eq!(manifest.version, "16.24.1");

    manifest
        .files
        .iter()
        .map(|file| file.to_str().unwrap().replace('\\', "/"))
        .collect()
}

#[test]
fn bundles_hold_the_game_data_of_the_build_and_nothing_else() {
    let root = repository("only-inputs");

    // Neither is read by the build, although their folders are watched while the
    // optional files are missing
    wiki::write(root.join("cache/riot/items_lang/pt_BR.json"), "{}").unwrap();
    wiki::write(root.join("cache/app/items.json"), "{}").unwrap();

    let expected = REQUIRED
        .into_iter()
        .filter(|file| file.starts_with("cache/"))
        .collect::<Vec<_>>();

    assert_eq!(bundled(&root), expected);

    std::fs::remove_dir_all(root).unwrap();
}

#[test]
fn optional_files_are_bundled_when_they_exist() {
    let root = repository("optional");
    let optional = [
        "cache/app/recommendations.json",
        "cache/riot/item_languages.json",
        "cache/riot/rune_languages.json",
        "cache/wiki/map_changes/full.json",
    ];

    for file in optional {
        wiki::write(root.join(file), "{}").unwrap();
    }

    let files = bundled(&root);

    for file in optional {
        assert!(files.iter().any(|bundled| bundled == file), "{file}");
    }

    std::fs::remove_dir_all(root).unwrap();
}

#[test]
fn a_missing_file_is_an_error() {
    let root = repository("missing");
    let context = BuildContext::new(&root, "out", false).unwrap();
    let out = root.join("bundles/16.24.1-math.tar.zst");

    std::fs::remove_file(root.join("cache/wiki/rules/full.json")).unwrap();

    let error = context.bundle("16.24.1", &out).unwrap_err().to_string();

    assert!(error.contains("cache/wiki/rules/full.json"), "{error}");
    assert!(!out.exists());

    std::fs::remove_dir_all(root).unwrap();
}
