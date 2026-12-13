use std::{collections::BTreeSet, path::PathBuf};
use wiki::bundle;

/// A new empty folder for one test
fn scratch(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("tutorlolv2-bundle-{name}-{}", std::process::id()));

    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

#[test]
fn bundles_restore_their_files_and_version() {
    let source = scratch("source");
    let target = scratch("target");
    let files = ["cache/wiki/spells/data.lua", "cache/riot/items/1001.json"]
        .map(PathBuf::from)
        .into_iter()
        .collect::<BTreeSet<_>>();

    for (i, file) in files.iter().enumerate() {
        std::fs::create_dir_all(source.join(file).parent().unwrap()).unwrap();
        std::fs::write(source.join(file), format!("file {i}")).unwrap();
    }

    let out = source.join("bundles/16.24.1.tar.zst");
    bundle::pack(&source, &files, &BTreeSet::new(), "16.24.1", &out).unwrap();

    let manifest = bundle::read_manifest(&out).unwrap();
    assert_eq!(manifest.version, "16.24.1");
    assert_eq!(manifest.files, files.iter().cloned().collect::<Vec<_>>());

    // Files of the target that are not in the bundle are kept
    std::fs::write(target.join("kept.txt"), "kept").unwrap();
    assert_eq!(bundle::extract(&out, &target).unwrap(), manifest);

    for (i, file) in files.iter().enumerate() {
        assert_eq!(
            std::fs::read_to_string(target.join(file)).unwrap(),
            format!("file {i}")
        );
    }

    assert!(target.join("kept.txt").exists());
    assert!(!target.join(bundle::MANIFEST).exists());
}

#[test]
fn paths_outside_the_repository_are_refused() {
    let source = scratch("outside");
    let files = BTreeSet::from([PathBuf::from("../escape.txt")]);

    assert!(
        bundle::pack(
            &source,
            &files,
            &BTreeSet::new(),
            "16.24.1",
            &source.join("out.tar.zst")
        )
        .is_err()
    );
    // No partial bundle is left behind
    assert!(!source.join("out.partial").exists());
}

#[test]
fn downloads_are_recorded_and_refused_offline() {
    bundle::start_recording();
    bundle::record("cache/wiki/spells/data.lua");
    assert_eq!(
        bundle::stop_recording(),
        BTreeSet::from([PathBuf::from("cache/wiki/spells/data.lua")])
    );

    // Not recording anymore
    bundle::record("cache/riot/items.json");
    assert!(bundle::stop_recording().is_empty());

    assert!(bundle::require_online("a page").is_ok());
    bundle::go_offline();
    assert!(bundle::require_online("a page").is_err());
}

#[test]
fn an_empty_root_is_the_current_folder() {
    let source = scratch("empty-root");
    let files = BTreeSet::from([PathBuf::from("data.txt")]);

    std::fs::write(source.join("data.txt"), "data").unwrap();

    let out = source.join("out.tar.zst");
    bundle::pack(&source, &files, &BTreeSet::new(), "16.24.1", &out).unwrap();

    let target = scratch("empty-root-target");
    std::env::set_current_dir(&target).unwrap();
    bundle::extract(&out, std::path::Path::new("")).unwrap();

    assert_eq!(
        std::fs::read_to_string(target.join("data.txt")).unwrap(),
        "data"
    );
}
