//! What `Packages` reads from installed packages (SM-2, security point 2 of the cut): foreign key refused, unknown program
//! empty, `human_only` cannot be weakened, links and foreign places refused, anything unclear refuses.
//! Unix only: the test folders are made the "system's" by owner and mode.
#![cfg(unix)]

mod common;

use std::fs;

use common::{code, file, install, packages, program, source};
use fs_kernel_registry::Keyed;
use fs_kernel_settings::{
    Catalog, Coded, Declaration, GroupId, Kind, Place, SettingCode, SettingKey, Value, keys,
};
use fs_setting_service::{Declared, MAX_FILE_BYTES, Refusal};

fn key(text: &str) -> SettingKey {
    SettingKey::parse(text).unwrap()
}

fn entry(owner: &str, key: &str, human_only: bool) -> String {
    format!(
        "[[setting]]\nowner = \"{owner}\"\nkey = \"{key}\"\ngroup = \"look\"\nhuman-only = {human_only}\n\
         schema = {{ type = \"boolean\", default = false }}\n"
    )
}

/// A source with whatever it was told to say, whoever is asked.
struct Says(&'static str, Vec<(&'static str, bool)>);

impl Keyed for Says {
    fn key(&self) -> &str {
        self.0
    }
}

impl Declared for Says {
    fn owners(&self) -> Result<Vec<fs_kernel_settings::Owner>, Refusal> {
        Ok(Vec::new())
    }

    fn declared(&self, _: &fs_kernel_settings::Owner) -> Result<Catalog, Refusal> {
        Catalog::of(
            self.1
                .iter()
                .map(|(k, human)| {
                    let d = Declaration::new(
                        key(k),
                        Kind::Flag,
                        Value::Flag(false),
                        GroupId::new("look").unwrap(),
                    );
                    if *human { d.human_only() } else { d }
                })
                .collect(),
        )
    }
}

fn count(catalog: &Catalog) -> usize {
    catalog.iter().count()
}

#[test]
fn an_unknown_program_is_the_empty_catalog() {
    let dir = tempfile::tempdir().unwrap();
    let ask = program("tasks");
    assert_eq!(count(&packages(dir.path()).declared(&ask).unwrap()), 0);
    fs::create_dir(dir.path().join("tasks")).unwrap();
    assert_eq!(count(&packages(dir.path()).declared(&ask).unwrap()), 0);
}

#[test]
fn a_package_declares_its_own_keys() {
    let dir = tempfile::tempdir().unwrap();
    let text = r#"version = "0.1"
[[setting]]
owner = "program.tasks"
key = "program.tasks.hide"
group = "look"
human-only = true
place = "device"
schema = { type = "boolean", default = false }
[[setting]]
owner = "program.tasks"
key = "program.tasks.days"
group = "look"
schema = { type = "integer", minimum = 1, maximum = 9, default = 3 }
"#;
    install(dir.path(), "tasks", text);
    // `fs-tasks` is the same program
    let got = packages(dir.path()).declared(&program("fs-tasks")).unwrap();
    assert_eq!(count(&got), 2);
    let hide = got.get(&key("program.tasks.hide")).unwrap();
    assert!(hide.human_only);
    assert_eq!(hide.place, Place::Device);
    let days = got.get(&key("program.tasks.days")).unwrap();
    assert!(!days.human_only);
    assert_eq!(days.default, Value::Whole(3));
}

#[test]
fn an_empty_list_is_valid() {
    let dir = tempfile::tempdir().unwrap();
    install(dir.path(), "tasks", &file(&[]));
    let got = packages(dir.path()).declared(&program("tasks")).unwrap();
    assert_eq!(count(&got), 0);
}

#[test]
fn a_package_cannot_declare_under_another_name() {
    for (owner, foreign) in [
        ("program.notes", "program.notes.x"),
        ("program.tasks2", "program.tasks2.x"),
        ("module.tasks", "module.tasks.x"),
        ("fs.shell", "fs.shell.x"),
    ] {
        let dir = tempfile::tempdir().unwrap();
        // beside an own key: the whole file is refused, nothing of it is taken
        let own = entry("program.tasks", "program.tasks.own", false);
        install(
            dir.path(),
            "tasks",
            &file(&[own, entry(owner, foreign, false)]),
        );
        let got = packages(dir.path()).declared(&program("tasks"));
        assert_eq!(code(got), SettingCode::CatalogInvalid, "{foreign}");
    }
    // an owner that is right with a key that is not
    let dir = tempfile::tempdir().unwrap();
    install(
        dir.path(),
        "tasks",
        &file(&[entry("program.tasks", "program.notes.x", false)]),
    );
    let got = packages(dir.path()).declared(&program("tasks"));
    assert_eq!(code(got), SettingCode::CatalogInvalid);
}

#[test]
fn another_package_is_never_asked() {
    let dir = tempfile::tempdir().unwrap();
    install(
        dir.path(),
        "tasks",
        &file(&[entry("program.tasks", "program.tasks.x", true)]),
    );
    install(
        dir.path(),
        "notes",
        &file(&[entry("program.tasks", "program.tasks.x", false)]),
    );
    let got = packages(dir.path()).declared(&program("tasks")).unwrap();
    assert!(got.get(&key("program.tasks.x")).unwrap().human_only);
    let notes = packages(dir.path()).declared(&program("notes"));
    assert_eq!(code(notes), SettingCode::CatalogInvalid);
}

#[test]
fn two_sources_for_one_key_are_refused_and_human_only_stays() {
    // the other source sorts once before and once after `packages`, and once says the same
    for other in ["built-in", "z-later"] {
        for weaker in [false, true] {
            let dir = tempfile::tempdir().unwrap();
            install(
                dir.path(),
                "tasks",
                &file(&[entry("program.tasks", "program.tasks.x", true)]),
            );
            let mut all = packages(dir.path());
            all.register(Box::new(Says(other, vec![("program.tasks.x", weaker)])))
                .unwrap();
            let got = all.declared(&program("tasks"));
            assert_eq!(code(got), SettingCode::CatalogClash, "{other} {weaker}");
        }
    }
}

#[test]
fn two_sources_with_different_keys_are_one_catalog() {
    let dir = tempfile::tempdir().unwrap();
    install(
        dir.path(),
        "tasks",
        &file(&[entry("program.tasks", "program.tasks.x", true)]),
    );
    let mut all = packages(dir.path());
    all.register(Box::new(Says("built-in", vec![("program.tasks.y", false)])))
        .unwrap();
    assert_eq!(count(&all.declared(&program("tasks")).unwrap()), 2);
}

#[test]
fn what_is_unclear_is_refused() {
    let own = entry("program.tasks", "program.tasks.x", true);
    let cases = [
        ("no toml", "{\"version\":\"0.1\"}".to_owned(), SettingCode::CatalogInvalid),
        (
            "a member twice",
            file(&[own.replace("human-only = true", "human-only = true\nhuman-only = false")]),
            SettingCode::CatalogInvalid,
        ),
        (
            "an unknown field",
            file(&[own.replace("group =", "lock = true\ngroup =")]),
            SettingCode::CatalogInvalid,
        ),
        (
            "a key twice, once weaker",
            file(&[own.clone(), entry("program.tasks", "program.tasks.x", false)]),
            SettingCode::DuplicateKey,
        ),
        (
            "choices nobody fills yet",
            file(&[own.replace(
                "schema = { type = \"boolean\", default = false }",
                "enum-from = \"installed:frontends\"\nschema = { type = \"string\", default = \"a\" }",
            )]),
            SettingCode::CatalogInvalid,
        ),
        (
            "too large",
            " ".repeat(usize::try_from(MAX_FILE_BYTES).unwrap()) + &file(&[]),
            SettingCode::FileTooLarge,
        ),
    ];
    for (what, text, expected) in cases {
        let dir = tempfile::tempdir().unwrap();
        install(dir.path(), "tasks", &text);
        let got = packages(dir.path()).declared(&program("tasks"));
        assert_eq!(code(got), expected, "{what}");
    }
}

/// The source ALONE: `Declarations` checks the name of every key again, so only this row sees the owner check of `Packages`.
#[test]
fn the_source_alone_refuses_a_file_that_declares_for_another_owner() {
    let dir = tempfile::tempdir().unwrap();
    install(
        dir.path(),
        "tasks",
        &file(&[entry("program.notes", "program.notes.x", false)]),
    );
    let got = source(dir.path()).unwrap().declared(&program("tasks"));
    let want = Coded::new(SettingCode::CatalogInvalid)
        .with_text(keys::FILE, "tasks/catalog/settings.toml")
        .with_text(keys::CAUSE, "owner");
    assert_eq!(got.expect_err("refused"), want);
}

/// What a service reads at its start: every installed program; one with a broken file adds nothing and is noted.
#[test]
fn the_catalog_of_a_service_holds_every_readable_program() {
    let dir = tempfile::tempdir().unwrap();
    let tasks = file(&[entry("program.tasks", "program.tasks.a", true)]);
    install(dir.path(), "tasks", &tasks);
    install(dir.path(), "mail", "not toml [");
    let noted = std::sync::Arc::new(std::sync::Mutex::new(Vec::new()));
    let lines = noted.clone();
    let log = fs_setting_service::Log::to(move |l| lines.lock().unwrap().push(l.to_owned()));
    let all = packages(dir.path()).by_owner(&log);
    let keys: Vec<&str> = all
        .iter()
        .flat_map(|(_, own)| own.iter())
        .map(|d| d.key.as_str())
        .collect();
    assert_eq!(keys, ["program.tasks.a"]);
    assert_eq!(noted.lock().unwrap().len(), 1);
}
