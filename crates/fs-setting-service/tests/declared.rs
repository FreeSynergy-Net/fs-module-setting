//! The rules of the key declarations that need no installed package (SM-2): they run on every system. What `Packages` reads
//! is in `packages.rs`.

use fs_kernel_registry::{Keyed, Refused};
use fs_kernel_settings::{
    Catalog, Declaration, GroupId, Kind, ProgramName, SettingCode, SettingKey, Value,
};
use fs_setting_service::{Declarations, Declared, Packages, Refusal};

fn program(name: &str) -> fs_kernel_settings::Owner {
    let short = ProgramName::new(name).unwrap();
    fs_kernel_settings::Owner::new(fs_kernel_settings::OwnerKind::Program, short.as_str()).unwrap()
}

fn key(text: &str) -> SettingKey {
    SettingKey::parse(text).unwrap()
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

/// A second source under the name `packages`.
fn named_packages() -> Says {
    Says("packages", Vec::new())
}

#[test]
fn without_a_source_the_catalog_is_empty() {
    let got = Declarations::new().declared(&program("tasks")).unwrap();
    assert_eq!(got.iter().count(), 0);
}

#[test]
fn a_source_that_answers_a_foreign_key_is_refused() {
    let mut all = Declarations::new();
    all.register(Box::new(Says("built-in", vec![("program.notes.x", false)])))
        .unwrap();
    assert_eq!(
        all.declared(&program("tasks")).expect_err("refused").code(),
        SettingCode::CatalogInvalid
    );
}

#[test]
fn a_second_source_under_one_name_is_not_registered() {
    let mut all = Declarations::new();
    all.register(Box::new(named_packages())).unwrap();
    let again = all.register(Box::new(named_packages())).err();
    assert_eq!(again, Some(Refused::Taken("packages".to_owned())));
}

/// A folder the user can write (here: his own temporary folder) is never a source.
#[test]
fn a_folder_of_the_user_is_refused_at_construction() {
    let dir = tempfile::tempdir().unwrap();
    let got = Packages::new(dir.path()).expect_err("refused");
    assert_eq!(got.code(), SettingCode::FileUnreadable);
}
