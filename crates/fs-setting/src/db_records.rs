//! `DbProfileRecords`: the port `ProfileRecords` of `fs-settings` over the record rows of the INSTANCE database. Plain keeping, as
//! `MemoryRecords`: no shipped check, no name folding, no subject check, no lock right (all of that is `ProfileStore`). A blank
//! lock reason is refused (`bad-arguments`), as the port asks.
//!
//! Sync over the store's own runtime: a call on a thread that drives a tokio runtime is refused as `unavailable`
//! (`called-from-async`). Async callers run the whole `ProfileStore` call on a blocking thread (`spawn_blocking`).
//!
//! Pattern: Adapter (port <- rows).

// `Refusal` is the one refusal type of the contract
#![allow(clippy::result_large_err)]

use std::sync::Arc;

use fs_kernel_interfaces::module::kinds;

use crate::db_store::DbSettingsStore;
use crate::error_map::map;
use crate::ports::{
    Coded, Node, ProfileRecords, Refusal, RowsError, SettingCode, SettingRows, Store,
};
use crate::record_tree::{to_node, to_rows, unavailable};

/// The records of the kind `Profile` in the instance database. Build with [`DbProfileRecords::new`].
pub struct DbProfileRecords {
    db: Arc<DbSettingsStore>,
}

impl DbProfileRecords {
    /// The records of `db`; `None` when `db` is not the instance store (the record tables of a person file stay empty). An instance
    /// store in emergency mode is taken, and every call then answers `unavailable`.
    #[must_use]
    pub fn new(db: Arc<DbSettingsStore>) -> Option<Self> {
        db.instance_mode.then_some(Self { db })
    }

    /// One call of the rows; every failure is `unavailable` with the code of the store as detail.
    fn rows<T>(
        &self,
        call: impl AsyncFnOnce(SettingRows<'_>) -> Result<T, RowsError>,
    ) -> Result<T, Refusal> {
        if !self.db.callable_here() {
            return Err(unavailable("called-from-async"));
        }
        let store: &Store = self.db.writable("instance").map_err(refusal)?;
        self.db
            .run(async {
                let rows = self.db.rows(store).await?;
                call(rows).await.map_err(|e| map(&e, &self.db.file, None))
            })
            .map_err(refusal)
    }
}

/// `bad-arguments`: nothing changed.
fn bad_arguments(detail: &str) -> Refusal {
    Refusal::saying(&kinds::BAD_ARGUMENTS, detail)
}

fn refusal(code: Coded<SettingCode>) -> Refusal {
    unavailable(code.erase().name)
}

impl ProfileRecords for DbProfileRecords {
    fn list(&self, subject: &str) -> Result<Vec<Node>, Refusal> {
        let all = self.rows(async |r| r.records(subject).await)?;
        all.into_iter().map(to_node).collect()
    }

    fn earlier(&self, subject: &str, name: &str) -> Result<Option<Node>, Refusal> {
        let found = self.rows(async |r| r.record_earlier(subject, name).await)?;
        found.map(to_node).transpose()
    }

    fn put(&self, subject: &str, profile: Node) -> Result<(), Refusal> {
        let nodes = to_rows(&profile)?;
        let at = (self.db.now)();
        self.rows(async |r| r.put_record(subject, &nodes, at).await)?;
        Ok(())
    }

    fn remove(&self, subject: &str, name: &str) -> Result<(), Refusal> {
        self.rows(async |r| r.remove_record(subject, name).await)?;
        Ok(())
    }

    fn lock_of(&self, subject: &str, name: &str) -> Result<Option<String>, Refusal> {
        self.rows(async |r| r.record_lock(subject, name).await)
    }

    fn set_lock(&self, subject: &str, name: &str, reason: Option<&str>) -> Result<(), Refusal> {
        // The table's `trim` strips spaces only: a reason of newlines or tabs is as blank as an empty one.
        if reason.is_some_and(|r| r.trim().is_empty()) {
            return Err(bad_arguments("lock-reason-blank"));
        }
        self.rows(async |r| r.set_record_lock(subject, name, reason).await)?;
        Ok(())
    }
}
