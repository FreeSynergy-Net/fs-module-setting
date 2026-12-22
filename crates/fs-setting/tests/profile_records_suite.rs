//! The suite `profile-records` of fs-settings over [`DbProfileRecords`]: 10 of 10 rules conformant. Feature `conformance` only.
//!
//! Pattern: Template Method (the suite's list of rules; the fixture fills in the database adapter).
#![cfg(feature = "conformance")]

use std::sync::Arc;

use fs_kernel_interfaces::module::{Actor, Caller, Context};
use fs_kernel_types::{PersonArt, PersonRef};
use fs_kernel_types_conformance::{Options, run};
use fs_setting::DbProfileRecords;
use fs_settings::ProfileRecords;
use fs_settings::suite::{ProfileRecordsFixture, ProfileRecordsSuite};

mod support;
use support::{db_file, iri, open_instance};

struct DbFixture {
    dir: tempfile::TempDir,
    made: usize,
}

impl ProfileRecordsFixture for DbFixture {
    fn fresh(&mut self) -> Arc<dyn ProfileRecords> {
        let dir = self.dir.path().join(format!("r{}", self.made));
        self.made += 1;
        std::fs::create_dir_all(&dir).unwrap();
        let store = Arc::new(open_instance(&db_file(&dir), 1));
        Arc::new(DbProfileRecords::new(store).expect("an instance store"))
    }

    fn person(&self) -> Context {
        let caller = Caller::Connection {
            system_id: "1000".into(),
            system_name: None,
        };
        let person = PersonRef {
            id: iri("https://example.org/ada"),
            art: PersonArt::Person,
            abzug: None,
        };
        Context::from_connection(caller, Actor::Person, person)
    }
}

/// 10 rules, conformant, none skipped. Driven by a plain executor, as the suite `store`: the adapter starts its own runtime and
/// must not be called from inside one.
#[test]
fn profile_records_suite_over_the_database() {
    let mut fixture = DbFixture {
        dir: tempfile::tempdir().unwrap(),
        made: 0,
    };
    let report =
        futures::executor::block_on(run(&ProfileRecordsSuite, &mut fixture, &Options::default()));
    assert!(report.is_conformant(), "{:?}", report.failures);
    assert_eq!((report.checked, report.skipped.len()), (10, 0));
}
