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
        .with_root(fs_kernel_settings::OwnerKind::Framework, &scaffold)
        .unwrap()
        .with_root(fs_kernel_settings::OwnerKind::Module, &modules)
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

/// The framework's data file as `fs-settings` ships it (the keys the settings program changes first): every source it
/// names is known here, the installed manifests and themes are offered, and a view is never a frontend.
#[test]
fn a_view_is_never_offered_as_a_frontend() {
    let dir = tempfile::tempdir().unwrap();
    let (programs, scaffold, frontends, themes) = (
        dir.path().join("programs"),
        dir.path().join("scaffold"),
        dir.path().join("frontends"),
        dir.path().join("themes"),
    );
    for root in [&programs, &scaffold, &frontends, &themes] {
        fs::create_dir_all(root).unwrap();
        common::mode(root, 0o755);
    }
    common::mode(dir.path(), 0o755);
    let choice = |owner: &str, key: &str, from: &str, default: &str| {
        format!(
            "[[setting]]\nowner = \"{owner}\"\nkey = \"{key}\"\nenum-from = \"{from}\"\n\
             group = \"look\"\nschema = {{ type = \"string\", default = \"{default}\" }}\n"
        )
    };
    let shipped = [
        choice(
            "fs.shell",
            "fs.shell.frontend",
            "installed:frontend",
            "standard",
        ),
        choice("fs.look", "fs.look.style", "installed:style", "standard"),
        choice(
            "fs.shell",
            "fs.shell.week-start",
            "words:week-start",
            "auto",
        ),
    ];
    install(&scaffold, ".", &file(&shipped));
    common::mode(&scaffold.join("catalog"), 0o755);
    let put = |path: &str| {
        let path = dir.path().join(path);
        let folder = path.parent().unwrap();
        fs::create_dir_all(folder).unwrap();
        fs::write(&path, "").unwrap();
        for step in folder.ancestors().take_while(|a| *a != dir.path()) {
            common::mode(step, 0o755);
        }
        common::mode(&path, 0o644);
    };
    put("frontends/calendars/calendar.metainfo.xml");
    put("frontends/tasks/board.metainfo.xml");
    // Views: layouts of a frontend package and of a program, none of them a manifest.
    put("frontends/calendars/forms/calendar-week.toml");
    put("programs/calendars/forms/calendar-agenda.toml");
    put("themes/calm/theme.css");
    let source = common::source_in(dir.path(), &programs)
        .unwrap()
        .with_root(fs_kernel_settings::OwnerKind::Framework, &scaffold)
        .unwrap()
        .with_root(fs_kernel_settings::OwnerKind::Frontend, &frontends)
        .unwrap()
        .with_root(fs_kernel_settings::OwnerKind::Theme, &themes)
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
    assert_eq!(
        offered("fs.shell.frontend"),
        ["standard", "board", "calendar"]
    );
    assert_eq!(offered("fs.look.style"), ["standard", "calm"]);
    assert_eq!(offered("fs.shell.week-start").first().unwrap(), "auto");
    assert!(offered("fs.shell.week-start").contains(&"mon".to_owned()));
}
