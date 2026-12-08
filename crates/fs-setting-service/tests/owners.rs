//! Every kind of owner declares (SN-10), not only programs.
#![cfg(unix)]

#[allow(dead_code)] // this binary uses its part
mod common;

use std::fs;

use common::{file, install};

fn entry(owner: &str, key: &str) -> String {
    format!(
        "[[setting]]\nowner = \"{owner}\"\nkey = \"{key}\"\ngroup = \"look\"\n\
         schema = {{ type = \"boolean\", default = false }}\n"
    )
}

/// The framework is one file with an owner per area; a module has its folder; a file naming a foreign kind or owner adds
/// nothing and takes nothing else with it. `enum-from` of the framework's look is filled, so the theme is there.
#[test]
fn the_framework_and_modules_declare_too() {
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
    let theme = "[[setting]]\nowner = \"fs.look\"\nkey = \"fs.look.theme\"\ngroup = \"look\"\n\
                 enum-from = \"resource:theme\"\nschema = { type = \"string\", default = \"admin\" }\n";
    // `install` writes `<root>/<name>/catalog/…`: with the name `.` the file of the framework's root.
    install(&scaffold, ".", &file(&[theme.to_owned()]));
    common::mode(&scaffold.join("catalog"), 0o755);
    install(
        &modules,
        "person",
        &file(&[entry("module.person", "module.person.a")]),
    );
    install(
        &modules,
        "mail",
        &file(&[entry("module.person", "module.person.b")]),
    );
    let source = common::source_in(dir.path(), &programs)
        .unwrap()
        .with_root(fs_settings::OwnerKind::Framework, &scaffold)
        .unwrap()
        .with_root(fs_settings::OwnerKind::Module, &modules)
        .unwrap();
    let mut all = fs_setting_service::Declarations::new();
    all.register(Box::new(source)).unwrap();
    let log = fs_setting_service::Log::to(|_| {});
    let keys: Vec<String> = all
        .by_owner(&log)
        .iter()
        .flat_map(|(_, own)| own.iter())
        .map(|d| d.key.as_str().to_owned())
        .collect();
    assert_eq!(keys, ["fs.look.theme", "module.person.a"]);
}
