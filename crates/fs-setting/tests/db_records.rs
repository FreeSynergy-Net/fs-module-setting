//! Cut case 13: the records over the instance file. They survive a reopen; a part of a record is refused; a person file gets no
//! adapter and keeps its record tables empty.

// `Refusal` is the one refusal type of the contract
#![allow(clippy::result_large_err)]

use std::sync::Arc;

use fs_kernel_interfaces::module::{HiddenField, HiddenReason, Value};
use fs_kernel_interfaces::object::Keyed;
use fs_kernel_interfaces::object::Node;
use fs_kernel_settings::ProfileRecords;
use fs_setting::DbProfileRecords;

mod support;
use support::{db_file, open, open_instance};

fn records(file: &std::path::Path) -> DbProfileRecords {
    DbProfileRecords::new(Arc::new(open_instance(file, 1))).unwrap()
}

/// A tree of depth 2 with two children and two grandchildren, in an order that is not the alphabet's.
fn tree(name: &str, mark: &str) -> Node {
    let node = |id: &str, role: &str, children: Vec<Node>| {
        let mut n = Node::new("profile", id);
        n.role = role.into();
        n.values = vec![Value::new("z", mark), Value::new("a", "")];
        n.children = children;
        n
    };
    let first = node(
        "z",
        "part",
        vec![node("y", "", vec![]), node("b", "", vec![])],
    );
    node(name, "", vec![first, node("c", "child", vec![])])
}

#[test]
fn case13_records_earlier_and_locks_survive_a_reopen() {
    let dir = tempfile::tempdir().unwrap();
    let file = db_file(dir.path());
    let r = records(&file);
    r.put("settings", tree("p", "1")).unwrap();
    r.put("settings", tree("p", "2")).unwrap();
    r.put("settings", tree("gone", "3")).unwrap();
    r.remove("settings", "gone").unwrap();
    r.set_lock("settings", "p", Some("why")).unwrap();
    drop(r);
    let r = records(&file);
    assert_eq!(r.list("settings").unwrap(), vec![tree("p", "2")]);
    assert_eq!(r.list("run").unwrap(), Vec::<Node>::new());
    assert_eq!(r.earlier("settings", "p").unwrap(), Some(tree("p", "1")));
    let gone = r.earlier("settings", "gone").unwrap();
    assert_eq!(gone, Some(tree("gone", "3")));
    assert_eq!(r.lock_of("settings", "p").unwrap().as_deref(), Some("why"));
    r.set_lock("settings", "p", None).unwrap();
    assert_eq!(r.lock_of("settings", "p").unwrap(), None);
}

#[test]
fn case13_a_part_of_a_record_is_refused_and_nothing_is_kept() {
    let dir = tempfile::tempdir().unwrap();
    let r = records(&db_file(dir.path()));
    r.put("settings", tree("p", "1")).unwrap();
    let mut more = tree("p", "2");
    more.children[0].children[1].more = "cursor".into();
    let mut hidden = tree("p", "2");
    hidden.children[1].hidden = vec![HiddenField::new("z", HiddenReason::NoRight)];
    for part in [more, hidden] {
        assert_eq!(
            r.put("settings", part).unwrap_err().kind().key(),
            "unavailable"
        );
    }
    assert_eq!(r.list("settings").unwrap(), vec![tree("p", "1")]);
    assert_eq!(r.earlier("settings", "p").unwrap(), None);
}

#[test]
fn case13_a_person_file_gets_no_adapter_and_no_rows() {
    let dir = tempfile::tempdir().unwrap();
    let file = db_file(dir.path());
    assert!(DbProfileRecords::new(Arc::new(open(&file))).is_none());
    // The same file read as instance: the tables are there and empty.
    let r = records(&file);
    assert_eq!(r.list("settings").unwrap(), Vec::<Node>::new());
}

#[test]
fn case13_a_store_in_emergency_mode_answers_unavailable() {
    let dir = tempfile::tempdir().unwrap();
    let file = db_file(dir.path());
    std::fs::write(&file, b"not a database").unwrap();
    let r = records(&file);
    assert_eq!(r.list("settings").unwrap_err().kind().key(), "unavailable");
    let kept = r.put("settings", tree("p", "1"));
    assert_eq!(kept.unwrap_err().kind().key(), "unavailable");
}

#[test]
fn a_put_after_a_remove_keeps_earlier() {
    let dir = tempfile::tempdir().unwrap();
    let r = records(&db_file(dir.path()));
    r.put("settings", tree("p", "1")).unwrap();
    r.remove("settings", "p").unwrap();
    r.put("settings", tree("p", "2")).unwrap();
    assert_eq!(r.list("settings").unwrap(), vec![tree("p", "2")]);
    assert_eq!(r.earlier("settings", "p").unwrap(), Some(tree("p", "1")));
}

#[test]
fn a_blank_lock_reason_is_bad_arguments_and_the_lock_stays() {
    let dir = tempfile::tempdir().unwrap();
    let r = records(&db_file(dir.path()));
    r.set_lock("settings", "p", Some("why")).unwrap();
    for blank in ["", "   ", "\n", "\r\n", "\t \n"] {
        let refused = r.set_lock("settings", "p", Some(blank)).unwrap_err();
        assert_eq!(refused.kind().key(), "bad-arguments", "{blank:?}");
    }
    assert_eq!(r.lock_of("settings", "p").unwrap().as_deref(), Some("why"));
}

/// A call on a thread that drives a runtime is refused, never a panic; on a blocking thread it works, and the last handle may
/// be dropped in async.
#[test]
fn a_call_from_async_is_refused_and_a_blocking_one_works() {
    let dir = tempfile::tempdir().unwrap();
    let r = Arc::new(records(&db_file(dir.path())));
    let rt = tokio::runtime::Builder::new_current_thread()
        .build()
        .unwrap();
    rt.block_on(async move {
        let refused = r.list("settings").unwrap_err();
        assert_eq!(refused.kind().key(), "unavailable");
        let again = r.clone();
        let listed = tokio::task::spawn_blocking(move || again.list("settings"));
        assert_eq!(listed.await.unwrap().unwrap(), Vec::<Node>::new());
        drop(r);
    });
}
