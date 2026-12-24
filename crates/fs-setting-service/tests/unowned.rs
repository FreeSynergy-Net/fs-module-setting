//! The service while the module person does not know "me" (SECURITY, the rows of `DoorStart`): reading works, EVERY change is
//! refused with the reason and changes nothing, the form source reads only, and a connection that is not the person gets
//! nothing. A run has no door here at all.
#![cfg(unix)]

mod served;

use capnp::capability::FromClientHook;
use fs_kernel_settings::{
    Coded, InstanceStore, LockChange, Place, ProfileSet, Raw, Scope, SettingCode, SettingsStore,
    Stampd,
};
use fs_kernel_types::{BasicValue, Reference, Utc};
use fs_kernel_way::Caller;
use fs_rpc::{OsUserIsPerson, PerConnection, Start};
use fs_setting_service::Layer;
use fs_settings_rpc::{OWNER_UNKNOWN, RpcInstanceAdmin, RpcSettingsStore, settings_capnp};
use served::{THEME, admin, cause, form, key, local, module, served, store};

type Way = fn(&RpcSettingsStore, &RpcInstanceAdmin) -> Result<(), Coded<SettingCode>>;

fn stamp() -> Stampd {
    Stampd {
        by: Reference::parse("https://example.net/nobody").unwrap(),
        at: Utc::from_millis(0),
    }
}

/// Every way the contract `settings` changes something.
const CHANGES: &[(&str, Way)] = &[
    ("write before the owner is known", |s, _| {
        s.write(
            &Scope::General,
            Place::Profile,
            0,
            &key(),
            Some(&Raw::Bool(true)),
        )
    }),
    ("remove", |s, _| {
        s.write(&Scope::General, Place::Profile, 0, &key(), None)
    }),
    ("clear a profile", |s, _| s.clear(&Scope::General, 7)),
    ("replace the index", |s, _| {
        s.update_index(&mut |_: &mut ProfileSet<u64>| Ok(()))
            .map(drop)
    }),
    ("instance set", |_, a| {
        a.write_instance(&key(), Some(&Raw::Bool(true)), &stamp())
            .map(drop)
    }),
    ("instance unset", |_, a| {
        a.write_instance(&key(), None, &stamp()).map(drop)
    }),
    ("lock", |_, a| {
        let change = LockChange::Lock {
            value: Raw::Bool(true),
            reason: "kept".into(),
        };
        a.write_lock(&key(), &change, &stamp()).map(drop)
    }),
    ("unlock", |_, a| {
        let change = LockChange::Unlock {
            reason: "free".into(),
        };
        a.write_lock(&key(), &change, &stamp()).map(drop)
    }),
];

#[test]
fn every_change_is_refused_with_the_reason_and_reading_works() {
    served(Layer::INSTANCE, None, |socket| {
        let (store, admin) = (store(socket), admin(socket));
        let before = store.stamp();
        for (row, way) in CHANGES {
            let refused = way(&store, &admin).expect_err(row);
            assert_eq!(refused.code(), SettingCode::NoRight, "{row}");
            assert_eq!(cause(&refused).as_deref(), Some(OWNER_UNKNOWN), "{row}");
        }
        assert_eq!(store.stamp(), before);
        assert_eq!(store.instance().locks.len(), 0);
        assert_eq!(store.instance().values.values.len(), 0);
        assert_eq!(admin.instance_log(None, 10).len(), 0);
        let read = store.profile(&Scope::General, Place::Profile, 0);
        assert_eq!(read.problems.len(), 0, "{:?}", read.problems);
    });
}

#[test]
fn the_form_source_reads_and_refuses_every_other_way_to_change() {
    served(Layer::PERSON, None, |socket| {
        form(socket, async |source| {
            source.hello_request().send().promise.await.unwrap();
            let mut ask = source.page_request();
            ask.get().set_form("fields-in-groups@1.0.0");
            assert!(ask.send().promise.await.is_ok());
            // Whatever the way and however empty the call: it never succeeds.
            macro_rules! never {
                ($ask:expr) => {{
                    if let Ok(answer) = $ask.send().promise.await {
                        assert!(answer.get().unwrap().get_failed());
                    }
                }};
            }
            let mut invoke = source.invoke_request();
            invoke.get().set_command("value.reset");
            invoke.get().set_record(THEME);
            never!(invoke);
            never!(source.invoke_if_request());
            never!(source.invoke_by_request());
            never!(source.revert_request());
        });
    });
}

/// The doors without a socket, for a caller the transport would not even admit: it is not the person, so it is a bot.
#[test]
fn a_connection_that_is_not_the_person_gets_nothing() {
    let dir = tempfile::tempdir().unwrap();
    let start = Start::new(
        fs_rpc::PrivateDataDir::prepare(&dir.path().join("data")).unwrap(),
        OsUserIsPerson,
    );
    local(async {
        let mut doors = module(Layer::PERSON, fs_setting_service::Log::stderr())
            .build(&start)
            .await
            .unwrap();
        let hub: settings_capnp::settings_hub::Client =
            FromClientHook::new(doors.bootstrap(&Caller::made_up("4294967000", None)).hook);
        let opened = hub.manage_request().send().promise.await.unwrap();
        let store = opened.get().unwrap().get_store().unwrap();
        assert!(store.stamp_request().send().promise.await.is_err());
        assert!(store.index_request().send().promise.await.is_err());
        assert!(hub.instance_request().send().promise.await.is_err());
        assert!(store.clear_request().send().promise.await.is_err());
    });
}

/// The empty settings window of 24.12.2026: while "me" is not set up the window listed NOTHING, because the program started with the
/// start that waits for its owner (the empty door `not-set-up-yet`). A module whose owner is optional lists every key it knows.
#[test]
fn without_me_every_declared_key_is_listed_read_only() {
    served(Layer::PERSON, None, |socket| {
        form(socket, async |source| {
            let rows = served::page(&source, "rows@1.0.0", "").await.unwrap();
            let ids: Vec<&str> = rows.iter().map(|r| r.0.as_str()).collect();
            assert_eq!(
                ids,
                [served::MODE, served::LOOK, served::THEME, served::TASKS]
            );
        });
    });
}

/// The program must not come back to the start that answers every read with `not-set-up-yet`: the one place that chooses the start is
/// `main.rs`, and it is pinned here by its words (the process itself needs the installed system).
#[test]
fn the_program_starts_with_the_start_that_reads_without_an_owner() {
    let main = include_str!("../src/main.rs");
    assert!(main.contains("serve("), "main starts through `serve`");
    assert!(
        !main.contains("serve_late(") && !main.contains("serve_late}"),
        "`serve_late` answers every read with `not-set-up-yet`"
    );
}
