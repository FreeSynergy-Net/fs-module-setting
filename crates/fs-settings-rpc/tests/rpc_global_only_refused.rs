//! The person's program rules and the floors of the declarations are held at the door of the contract `settings`, which cannot carry them to the client.
//!
//! Pattern: none (tests).

mod support;

use std::sync::Arc;

use fs_kernel_settings::{
    Catalog, Declaration, GroupId, Kind, MemoryStore, Place, ProgramRule, ProgramRules, Raw, Scope,
    SettingsStore, Value,
};
use fs_settings_rpc::{RpcSettingsStore, SettingsService};
use support::{code, dir, key, person, program, serve_stamped, times};

#[test]
fn a_floor_global_key_is_refused_for_a_program_without_any_rule_of_the_person() {
    let d = dir();
    let store = MemoryStore::new();
    let k = key("fs.sync.server");
    let declared = Declaration::new(
        k.clone(),
        Kind::Flag,
        Value::Flag(false),
        GroupId::new("sync").unwrap(),
    )
    .global_by_nature();
    let catalog = Catalog::of(vec![declared]).unwrap();
    let s = store.clone();
    let server = serve_stamped(&d.path().join("s.sock"), "tasks", move || {
        let port: Arc<dyn SettingsStore> = Arc::new(s);
        let mut service = SettingsService::<_, MemoryStore>::new_os_user_is_person(port, None);
        service.catalog = catalog;
        service
    });
    let c = RpcSettingsStore::open(&server.socket, &program("tasks"), times());
    let own = Scope::Program(program("tasks"));
    let on = Raw::Bool(true);
    let refused = c.write(&own, Place::Profile, 0, &k, Some(&on)).unwrap_err();
    assert_eq!(code(&refused), "global-only");
    assert!(store.profile(&own, Place::Profile, 0).values.is_empty());
    // a value that is stored all the same is not handed to the program
    store.write(&own, Place::Profile, 0, &k, Some(&on)).unwrap();
    c.stamp();
    assert!(c.profile(&own, Place::Profile, 0).values.is_empty());
    // for everybody it may be changed
    c.write(&Scope::General, Place::Profile, 0, &k, Some(&on))
        .unwrap();
}

#[test]
fn a_program_neither_writes_nor_counts_a_global_only_value() {
    let d = dir();
    let store = MemoryStore::new();
    let server = person(&d.path().join("s.sock"), &store, false);
    let c = RpcSettingsStore::open(&server.socket, &program("tasks"), times());
    let (own, k) = (
        Scope::Program(program("tasks")),
        key("program.tasks.week-start"),
    );
    let three = Raw::Int(3);
    let read = |scope: &Scope| {
        c.stamp();
        c.profile(scope, Place::Profile, 0).values.get(&k).cloned()
    };
    c.write(&own, Place::Profile, 0, &k, Some(&three)).unwrap();
    assert_eq!(read(&own), Some(three.clone()));

    store.set_program_rules(ProgramRules::default().with(k.clone(), ProgramRule::GlobalOnly));
    assert_eq!(read(&own), None, "stored, but not handed to the program");
    assert_eq!(
        store.profile(&own, Place::Profile, 0).values.get(&k),
        Some(&three),
        "kept"
    );
    let refused = c
        .write(&own, Place::Profile, 0, &k, Some(&Raw::Int(5)))
        .unwrap_err();
    assert_eq!(code(&refused), "global-only");
    assert_eq!(
        store.profile(&own, Place::Profile, 0).values.get(&k),
        Some(&three)
    );
    // for everybody it may be changed, and the program's own value may be taken away
    c.write(&Scope::General, Place::Profile, 0, &k, Some(&Raw::Int(5)))
        .unwrap();
    assert_eq!(read(&Scope::General), Some(Raw::Int(5)));
    c.write(&own, Place::Profile, 0, &k, None).unwrap();
    assert!(store.profile(&own, Place::Profile, 0).values.is_empty());

    store.set_program_rules(ProgramRules::default());
    c.write(&own, Place::Profile, 0, &k, Some(&three)).unwrap();
    assert_eq!(read(&own), Some(three));
}
