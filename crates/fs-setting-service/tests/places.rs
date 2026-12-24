//! The checked open and the place rules of `Packages`: no link on the way, judged on what was opened; nothing somebody else can
//! write. Unix only.
#![cfg(unix)]

mod common;

use std::fs;
use std::os::unix::fs::symlink;

use common::{code, file, install, mode, packages, program, source};
use fs_kernel_settings::{CatalogPlace, SettingCode};

#[test]
fn only_a_regular_file_is_read() {
    let dir = tempfile::tempdir().unwrap();
    fs::create_dir_all(dir.path().join("tasks").join(CatalogPlace::FILE)).unwrap();
    let got = packages(dir.path()).declared(&program("tasks"));
    assert_eq!(code(got), SettingCode::NotRegular);
}

/// The link points at a good file of the system, so only the open itself can refuse it (`not-regular`, not a place border).
#[test]
fn a_link_on_the_way_is_refused() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path();
    install(root, "notes", &file(&[]));
    let good = root.join("notes");
    // the program folder, the catalog folder, the file
    symlink(&good, root.join("tasks")).unwrap();
    fs::create_dir(root.join("mail")).unwrap();
    symlink(good.join("catalog"), root.join("mail").join("catalog")).unwrap();
    fs::create_dir_all(root.join("chat").join("catalog")).unwrap();
    symlink(
        good.join(CatalogPlace::FILE),
        root.join("chat").join(CatalogPlace::FILE),
    )
    .unwrap();
    for name in ["tasks", "mail", "chat"] {
        let got = packages(root).declared(&program(name));
        assert_eq!(code(got), SettingCode::NotRegular, "{name}");
    }
}

#[test]
fn a_root_somebody_else_can_write_is_refused_at_construction() {
    for rights in [0o777, 0o775, 0o757] {
        let dir = tempfile::tempdir().unwrap();
        mode(dir.path(), rights);
        let got = source(dir.path()).expect_err("refused");
        assert_eq!(got.code(), SettingCode::FileUnreadable, "{rights:o}");
    }
    let dir = tempfile::tempdir().unwrap();
    assert!(source(&dir.path().join("none")).is_err());
    symlink(dir.path(), dir.path().join("link")).unwrap();
    assert!(source(&dir.path().join("link")).is_err());
}

#[test]
fn what_somebody_else_can_write_below_the_root_is_refused() {
    for part in ["tasks", "tasks/catalog", "tasks/catalog/settings.toml"] {
        let dir = tempfile::tempdir().unwrap();
        install(dir.path(), "tasks", &file(&[]));
        mode(&dir.path().join(part), 0o777);
        let got = packages(dir.path()).declared(&program("tasks"));
        assert_eq!(code(got), SettingCode::FileUnreadable, "{part}");
    }
}
