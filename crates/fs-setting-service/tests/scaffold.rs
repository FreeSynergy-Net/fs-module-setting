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

use fs_settings::{CatalogPlace, OwnerKind};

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
        .find(|p| p["name"] == "fs-settings")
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
