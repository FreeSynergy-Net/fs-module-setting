//! `Store.programRules` (@8) over a real socket: `NotKnown` until the door has said `known`, never `Known` from silence.
//! Pattern: Specification of the rule "not knowing is never a yes" for the client.

mod support;

use fs_kernel_settings::{KnownRules, MemoryStore, ProgramRules, SettingsStore};
use fs_settings_rpc::RpcSettingsStore;
use support::{dir, person, program, times};

#[test]
fn a_door_that_knows_the_empty_set_says_known() {
    let d = dir();
    let store = MemoryStore::new();
    let server = person(&d.path().join("s.sock"), &store, false);
    let c = RpcSettingsStore::open(&server.socket, &program("tasks"), times());
    assert_eq!(c.known_rules(), KnownRules::Known(ProgramRules::default()));
}

#[test]
fn nobody_answering_is_not_known() {
    let d = dir();
    let c = RpcSettingsStore::open(&d.path().join("none.sock"), &program("tasks"), times());
    assert_eq!(c.known_rules(), KnownRules::NotKnown);
}

/// A person store that cannot say its rules, behind a real door.
fn silent_door(d: &tempfile::TempDir) -> (support::Server, RpcSettingsStore) {
    let mute = support::Mute::new(MemoryStore::new(), true);
    let server = support::serve_on(&d.path().join("m.sock"), move || {
        let port: std::sync::Arc<dyn SettingsStore> = std::sync::Arc::new(mute);
        fs_settings_rpc::SettingsService::<_, MemoryStore>::new_os_user_is_person(port, None)
    });
    let c = RpcSettingsStore::open(&server.socket, &program("tasks"), times());
    (server, c)
}

#[test]
fn a_door_that_answers_unknown_is_not_known_for_the_client() {
    let d = dir();
    let (_server, c) = silent_door(&d);
    assert_eq!(c.known_rules(), KnownRules::NotKnown);
    // and it is asked again, never kept as "known"
    assert_eq!(c.known_rules(), KnownRules::NotKnown);
}

#[test]
fn a_program_write_over_rpc_is_refused_while_the_rules_are_not_known() {
    use fs_kernel_settings::{NoSystem, STYLE, Settings, ShellSettings, Target};
    let d = dir();
    let (_server, c) = silent_door(&d);
    let styles: Vec<String> = ["calm", "dark", "light"].map(String::from).to_vec();
    let shell = ShellSettings::new(styles, "calm".into(), vec!["main".into()], "main".into());
    let catalog = fs_kernel_settings::Catalog::of(
        fs_kernel_settings::Declares::declarations(&shell).unwrap(),
    )
    .unwrap();
    let settings = Settings::open(
        program("tasks"),
        catalog,
        std::sync::Arc::new(c),
        std::sync::Arc::new(NoSystem),
    );
    let style = ShellSettings::key(STYLE).unwrap();
    let refused = settings
        .save(&style, None, Target::ThisProgram)
        .unwrap_err();
    assert_eq!(support::code(&refused), "rules-not-known");
}
