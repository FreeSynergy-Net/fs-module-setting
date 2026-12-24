//! The scaffold's declaration file, the one `fs-settings` ships (a package installs it as it is): every source it names is
//! known here, so its keys are filled with what is installed. The file is read from the source of the crate this build
//! uses, never copied.
//!
//! Pattern: none (tests).
#![cfg(unix)]

#[allow(dead_code)] // this binary uses its part
mod common;

use std::fs;
use std::path::PathBuf;
use std::process::Command;

use fs_kernel_settings::{CatalogPlace, OwnerKind};

/// The text of `catalog/settings.toml` of the `fs-settings` in the graph of this workspace.
fn shipped() -> String {
    let out = Command::new(env!("CARGO"))
        .args(["metadata", "--format-version", "1"])
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .output()
        .unwrap();
    assert!(out.status.success(), "cargo metadata");
    let graph: serde_json::Value = serde_json::from_slice(&out.stdout).unwrap();
    let manifest = graph["packages"]
        .as_array()
        .unwrap()
        .iter()
        .find(|p| p["name"] == "fs-kernel-settings")
        .and_then(|p| p["manifest_path"].as_str())
        .unwrap();
    let file = PathBuf::from(manifest).with_file_name(CatalogPlace::FILE);
    fs::read_to_string(file).unwrap()
}

#[test]
fn the_scaffold_file_fills_its_keys_with_what_is_installed() {
    let dir = tempfile::tempdir().unwrap();
    let (programs, scaffold, frontends, themes) = (
        dir.path().join("programs"),
        dir.path().join("scaffold"),
        dir.path().join("frontends"),
        dir.path().join("themes"),
    );
    for root in [
        &programs,
        &scaffold,
        &frontends,
        &frontends.join("tasks"),
        &themes,
        &themes.join("calm"),
    ] {
        fs::create_dir_all(root).unwrap();
        common::mode(root, 0o755);
    }
    common::mode(dir.path(), 0o755);
    let manifest = frontends.join("tasks/board.metainfo.xml");
    fs::write(&manifest, "").unwrap();
    common::mode(&manifest, 0o644);
    // `install` writes `<root>/<name>/catalog/…`: with the name `.` the file of the framework's root.
    common::install(&scaffold, ".", &shipped());
    common::mode(&scaffold.join("catalog"), 0o755);
    let source = common::source_in(dir.path(), &programs)
        .unwrap()
        .with_root(OwnerKind::Framework, &scaffold)
        .unwrap()
        .with_root(OwnerKind::Frontend, &frontends)
        .unwrap()
        .with_root(OwnerKind::Theme, &themes)
        .unwrap();
    let mut all = fs_setting_service::Declarations::new();
    all.register(Box::new(source)).unwrap();
    let declared = all.by_owner(&fs_setting_service::Log::to(|_| {}));
    let offered = |key: &str| -> Vec<String> {
        declared
            .iter()
            .flat_map(|(_, own)| own.iter())
            .filter(|d| d.key.as_str() == key)
            .flat_map(|d| d.kind.choices().unwrap_or_default().to_vec())
            .collect()
    };
    assert_eq!(offered("fs.shell.frontend"), ["standard", "board"]);
    assert_eq!(offered("fs.look.style"), ["standard", "calm"]);
    assert!(offered("fs.shell.week-start").contains(&"mon".to_owned()));
}

/// The scaffold file as fs-starter 0.0.19 installs it (`/usr/share/freesynergy/scaffold/catalog/settings.toml`, copied
/// unchanged from the release package): it names text objects (`label`, `about`, `choice-texts`, `choice-prefix`; the
/// format of fs-settings 0.6.1+). The module must read it; a refused scaffold file empties the whole page
/// (settings-empty diagnosis, 09.12.2026: "Keine Pakete haben Einstellungen angemeldet").
#[test]
fn the_scaffold_file_of_the_released_starter_is_read() {
    let dir = tempfile::tempdir().unwrap();
    let (programs, scaffold) = (dir.path().join("programs"), dir.path().join("scaffold"));
    for root in [&programs, &scaffold] {
        fs::create_dir_all(root).unwrap();
        common::mode(root, 0o755);
    }
    common::mode(dir.path(), 0o755);
    common::install(
        &scaffold,
        ".",
        include_str!("fixtures/scaffold-of-starter-0.0.19.toml"),
    );
    common::mode(&scaffold.join("catalog"), 0o755);
    let source = common::source_in(dir.path(), &programs)
        .unwrap()
        .with_root(OwnerKind::Framework, &scaffold)
        .unwrap();
    let mut all = fs_setting_service::Declarations::new();
    all.register(Box::new(source)).unwrap();
    let notes = std::sync::Arc::new(std::sync::Mutex::new(Vec::<String>::new()));
    let seen = std::sync::Arc::clone(&notes);
    let log = fs_setting_service::Log::to(move |line| seen.lock().unwrap().push(line.to_owned()));
    let keys: Vec<String> = all
        .by_owner(&log)
        .iter()
        .flat_map(|(_, own)| {
            own.iter()
                .map(|d| d.key.as_str().to_owned())
                .collect::<Vec<_>>()
        })
        .collect();
    assert!(
        notes.lock().unwrap().is_empty(),
        "refused: {:?}",
        notes.lock().unwrap()
    );
    for key in [
        "fs.shell.frontend",
        "fs.shell.language",
        "fs.look.style",
        "fs.shell.refresh-ms",
        "fs.shell.week-start",
        "fs.look.scheme",
    ] {
        assert!(keys.iter().any(|k| k == key), "{key} missing in {keys:?}");
    }
}
