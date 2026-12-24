//! A refused source is named in the log, and it leaves out only itself.
//!
//! Pattern: none (tests).
#![cfg(unix)]

#[allow(dead_code)] // this binary uses its part
mod common;

use std::fs;
use std::sync::{Arc, Mutex};

use common::{file, install};
use fs_kernel_settings::OwnerKind;

fn entry(owner: &str, key: &str) -> String {
    format!(
        "[[setting]]\nowner = \"{owner}\"\nkey = \"{key}\"\ngroup = \"look\"\n\
         schema = {{ type = \"boolean\", default = false }}\n"
    )
}

fn collector() -> (fs_setting_service::Log, Arc<Mutex<Vec<String>>>) {
    let notes = Arc::new(Mutex::new(Vec::<String>::new()));
    let seen = Arc::clone(&notes);
    (
        fs_setting_service::Log::to(move |line| seen.lock().unwrap().push(line.to_owned())),
        notes,
    )
}

/// The framework's file is invalid; the modules are fine. The modules are still served, the refusal is reported with the
/// code and the file, and no value of the refused file is written.
#[test]
fn a_refused_root_leaves_out_only_itself() {
    let dir = tempfile::tempdir().unwrap();
    let (programs, scaffold, modules) = (
        dir.path().join("programs"),
        dir.path().join("scaffold"),
        dir.path().join("modules"),
    );
    for root in [&programs, &scaffold, &modules] {
        fs::create_dir_all(root).unwrap();
        common::mode(root, 0o755);
    }
    common::mode(dir.path(), 0o755);
    install(
        &scaffold,
        ".",
        "version = \"0.1\"\nsecret-value = \"hunter2\"\nnonsense = [\n",
    );
    common::mode(&scaffold.join("catalog"), 0o755);
    install(
        &modules,
        "person",
        &file(&[entry("module.person", "module.person.a")]),
    );
    let source = common::source_in(dir.path(), &programs)
        .unwrap()
        .with_root(OwnerKind::Framework, &scaffold)
        .unwrap()
        .with_root(OwnerKind::Module, &modules)
        .unwrap();
    let (log, notes) = collector();
    let source = source.with_log(&log);
    let mut all = fs_setting_service::Declarations::new();
    all.register(Box::new(source)).unwrap();
    let keys: Vec<String> = all
        .by_owner(&log)
        .iter()
        .flat_map(|(_, own)| {
            own.iter()
                .map(|d| d.key.as_str().to_owned())
                .collect::<Vec<_>>()
        })
        .collect();
    assert_eq!(keys, ["module.person.a"]);
    let notes = notes.lock().unwrap();
    assert!(
        notes.iter().any(|n| n.contains("catalog-invalid")
            && n.contains("file=")
            && n.contains("settings.toml")),
        "{notes:?}"
    );
    assert!(notes.iter().all(|n| !n.contains("hunter2")), "{notes:?}");
}
