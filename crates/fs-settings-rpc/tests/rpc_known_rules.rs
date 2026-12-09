//! `Store.programRules` (@8) over a real socket: `NotKnown` until the door has said `known`, never `Known` from silence.
//! Pattern: Specification of the rule "not knowing is never a yes" for the client.

mod support;

use fs_settings::{KnownRules, MemoryStore, ProgramRules, SettingsStore};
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
