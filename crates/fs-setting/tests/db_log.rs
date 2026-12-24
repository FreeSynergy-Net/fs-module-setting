//! The rules of the audit log and of the atomic batch, asked of the store directly (mutants MC9, MC10, MC13).

use fs_kernel_settings::{
    InstanceStore, LockChange, Place, Scope, SettingCode, SettingsStore, Stampd,
};
use fs_setting::{Op, Target};

mod support;
use support::{at, db_file, iri, key, open, open_instance, raw_str};

fn admin() -> Stampd {
    Stampd {
        by: iri("https://example.org/admin"),
        at: at(1),
    }
}

/// MC9: the time of a log row is the store's clock, never the time the caller brings.
#[test]
fn the_log_time_is_the_stores_own() {
    let dir = tempfile::tempdir().unwrap();
    let store = open_instance(&db_file(dir.path()), 5);
    let who = admin();
    let style = key("fs.shell.style");
    assert!(
        store
            .write_instance(&style, Some(&raw_str("calm")), &who)
            .unwrap()
    );
    let lock = LockChange::Lock {
        value: raw_str("calm"),
        reason: "policy".to_owned(),
    };
    assert!(store.write_lock(&style, &lock, &who).unwrap());

    let times: Vec<_> = store.instance_log(None, 10).iter().map(|e| e.at).collect();
    assert_eq!(times, [at(5), at(5)]);
}

/// MC10: writing the value that is already there reports no change and adds no log row.
#[test]
fn an_unchanged_value_reports_no_change() {
    let dir = tempfile::tempdir().unwrap();
    let store = open_instance(&db_file(dir.path()), 5);
    let who = admin();
    let style = key("fs.shell.style");
    let calm = raw_str("calm");
    assert!(store.write_instance(&style, Some(&calm), &who).unwrap());

    assert!(!store.write_instance(&style, Some(&calm), &who).unwrap());
    assert_eq!(store.instance_log(None, 10).len(), 1);
}

/// MC13: a batch is ONE transaction: when the second operation fails, the first is not applied.
#[test]
fn a_failing_second_operation_leaves_the_first_unapplied() {
    let dir = tempfile::tempdir().unwrap();
    let store = open(&db_file(dir.path()));
    let stamp = store.stamp();
    let ops = [
        Op::Value {
            target: Target::Base,
            scope: Scope::General,
            place: Place::Profile,
            key: key("fs.shell.language"),
            raw: raw_str("en"),
        },
        // An instance operation without an actor is refused.
        Op::Instance {
            key: key("fs.shell.style"),
            raw: raw_str("calm"),
        },
    ];
    let refused = store.apply_ops(&ops, None).unwrap_err();
    assert_eq!(refused.code(), SettingCode::NoRight, "{refused:?}");

    let values = store.profile(&Scope::General, Place::Profile, 0).values;
    assert!(values.is_empty(), "{values:?}");
    assert_eq!(store.stamp(), stamp);
}
