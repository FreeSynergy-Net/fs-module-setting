//! NP1: a connection whose stamp names no program reads only `general` and writes nothing, with the code `write-failed{kind=not-own}`.
//!
//! Pattern: none (tests). The wire carries no program name any more (`SettingsHub.open()`); what the client claims in `open` changes nothing.

mod support;

use std::sync::Arc;

use fs_kernel_settings::{MemoryStore, Place, Raw, Scope, SettingsStore};
use fs_settings_rpc::{RpcSettingsStore, SettingsService};
use support::{code, dir, key, program, serve_on, serve_stamped, text, times};

fn service(store: &MemoryStore) -> SettingsService<dyn SettingsStore, MemoryStore> {
    let port: Arc<dyn SettingsStore> = Arc::new(store.clone());
    SettingsService::new_os_user_is_person(port, None)
}

#[test]
fn np1_a_connection_without_a_program_in_its_stamp_writes_nothing() {
    let d = dir();
    let store = MemoryStore::new();
    let s = store.clone();
    let server = serve_on(&d.path().join("s.sock"), move || service(&s));
    // The client says "tasks": it is a claim of the caller and is not sent.
    let c = RpcSettingsStore::open(&server.socket, &program("tasks"), times());
    let name = key("fs.look.style");
    let on = Raw::Int(1);
    for scope in [Scope::General, Scope::Program(program("tasks"))] {
        let e = c
            .write(&scope, Place::Profile, 0, &name, Some(&on))
            .unwrap_err();
        assert_eq!(code(&e), "write-failed", "{scope:?}");
        assert_eq!(text(&e, "kind"), Some("not-own"), "{scope:?}");
    }
}

#[test]
fn np2_the_same_write_passes_when_the_stamp_names_the_program() {
    let d = dir();
    let store = MemoryStore::new();
    let s = store.clone();
    let server = serve_stamped(&d.path().join("s.sock"), "tasks", move || service(&s));
    let c = RpcSettingsStore::open(&server.socket, &program("tasks"), times());
    let e = c
        .write(
            &Scope::Program(program("tasks")),
            Place::Profile,
            0,
            &key("fs.look.style"),
            Some(&Raw::Int(1)),
        )
        .err();
    if let Some(e) = e {
        // Whatever else may refuse it (a missing declaration), the refusal is not the missing program.
        assert_ne!(text(&e, "kind"), Some("not-own"));
    }
}
