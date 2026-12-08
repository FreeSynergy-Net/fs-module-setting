//! The rules of the key declarations (SM-2, security point 2 of the cut): foreign key refused, unknown program empty, two
//! sources for one key refused, `human_only` cannot be weakened, anything unclear refuses.

use std::fs;
use std::path::Path;

use fs_kernel_registry::{Keyed, Refused};
use fs_setting_service::{
    Declarations, Declared, INSTALLED_FILE, MAX_FILE_BYTES, Packages, Refusal,
};
use fs_settings::{
    Catalog, Declaration, GroupId, Kind, Place, ProgramName, SettingCode, SettingKey, Value,
};

fn program(name: &str) -> ProgramName {
    ProgramName::new(name).unwrap()
}

fn key(text: &str) -> SettingKey {
    SettingKey::parse(text).unwrap()
}

fn entry(owner: &str, key: &str, human_only: bool) -> String {
    format!(
        r#"{{"owner":"{owner}","key":"{key}","group":"look","human-only":{human_only},"schema":{{"type":"boolean","default":false}}}}"#
    )
}

fn file(entries: &[String]) -> String {
    format!(r#"{{"version":"0.1","setting":[{}]}}"#, entries.join(","))
}

fn install(root: &Path, name: &str, text: &str) {
    let path = root.join(name).join(INSTALLED_FILE);
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    fs::write(path, text).unwrap();
}

fn packages(root: &Path) -> Declarations {
    let mut all = Declarations::new();
    all.register(Box::new(Packages::new(root))).unwrap();
    all
}

/// A source with whatever it was told to say, whoever is asked.
struct Says(&'static str, Vec<(&'static str, bool)>);

impl Keyed for Says {
    fn key(&self) -> &str {
        self.0
    }
}

impl Declared for Says {
    fn declared(&self, _: &ProgramName) -> Result<Catalog, Refusal> {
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

fn code(result: Result<Catalog, Refusal>) -> SettingCode {
    result.expect_err("refused").code()
}

fn count(catalog: &Catalog) -> usize {
    catalog.iter().count()
}

#[test]
fn an_unknown_program_is_the_empty_catalog() {
    let dir = tempfile::tempdir().unwrap();
    let ask = program("tasks");
    assert_eq!(count(&Declarations::new().declared(&ask).unwrap()), 0);
    assert_eq!(count(&packages(dir.path()).declared(&ask).unwrap()), 0);
    assert_eq!(
        count(&packages(&dir.path().join("none")).declared(&ask).unwrap()),
        0
    );
    fs::create_dir(dir.path().join("tasks")).unwrap();
    assert_eq!(count(&packages(dir.path()).declared(&ask).unwrap()), 0);
}

#[test]
fn a_package_declares_its_own_keys() {
    let dir = tempfile::tempdir().unwrap();
    let text = r#"{"version":"0.1","setting":[
        {"owner":"program.tasks","key":"program.tasks.hide","group":"look","human-only":true,"place":"device",
         "schema":{"type":"boolean","default":false}},
        {"owner":"program.tasks","key":"program.tasks.days","group":"look",
         "schema":{"type":"integer","minimum":1,"maximum":9,"default":3}}]}"#;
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
fn a_source_that_answers_a_foreign_key_is_refused() {
    let mut all = Declarations::new();
    all.register(Box::new(Says("built-in", vec![("program.notes.x", false)])))
        .unwrap();
    assert_eq!(
        code(all.declared(&program("tasks"))),
        SettingCode::CatalogInvalid
    );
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
fn a_second_source_under_one_name_is_not_registered() {
    let mut all = Declarations::new();
    all.register(Box::new(Packages::new("a"))).unwrap();
    let again = all.register(Box::new(Packages::new("b"))).err();
    assert_eq!(again, Some(Refused::Taken("packages".to_owned())));
}

#[test]
fn what_is_unclear_is_refused() {
    let own = entry("program.tasks", "program.tasks.x", true);
    let cases = [
        ("no json", "version = \"0.1\"".to_owned(), SettingCode::CatalogInvalid),
        ("null", r#"{"version":"0.1","setting":null}"#.to_owned(), SettingCode::CatalogInvalid),
        (
            "a member twice",
            file(&[own.replace(r#""human-only":true"#, r#""human-only":true,"human-only":false"#)]),
            SettingCode::CatalogInvalid,
        ),
        (
            "an unknown field",
            file(&[own.replace(r#""group""#, r#""lock":true,"group""#)]),
            SettingCode::CatalogInvalid,
        ),
        (
            "a key twice, once weaker",
            file(&[own.clone(), entry("program.tasks", "program.tasks.x", false)]),
            SettingCode::DuplicateKey,
        ),
        (
            "choices nobody fills yet",
            file(&[r#"{"owner":"program.tasks","key":"program.tasks.x","group":"look","enum-from":"installed:frontends","schema":{"type":"string","default":"a"}}"#.to_owned()]),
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

#[test]
fn only_a_regular_file_is_read() {
    let dir = tempfile::tempdir().unwrap();
    fs::create_dir_all(dir.path().join("tasks").join(INSTALLED_FILE)).unwrap();
    let got = packages(dir.path()).declared(&program("tasks"));
    assert_eq!(code(got), SettingCode::NotRegular);
}

#[cfg(unix)]
#[test]
fn a_link_on_the_way_is_refused() {
    use std::os::unix::fs::symlink;
    let dir = tempfile::tempdir().unwrap();
    install(dir.path(), "notes", &file(&[]));
    symlink(dir.path().join("notes"), dir.path().join("tasks")).unwrap();
    let got = packages(dir.path()).declared(&program("tasks"));
    assert_eq!(code(got), SettingCode::NotRegular);
    let own = dir.path().join("mail").join("catalog");
    fs::create_dir_all(&own).unwrap();
    symlink(
        dir.path().join("notes").join(INSTALLED_FILE),
        own.join("settings.json"),
    )
    .unwrap();
    let got = packages(dir.path()).declared(&program("mail"));
    assert_eq!(code(got), SettingCode::NotRegular);
}
