//! Everything this crate takes from the libraries below it, in ONE place (Facade). The three libraries (fs-objects part A,
//! fs-settings part B1, fs-settings-rpc part B2) were not compiled when this was written: a path that differs at the probe compile is
//! fixed here and nowhere else.
//! Pattern: Facade (all imports from the libraries below in one place).

pub use fs_kernel_interfaces::module::{Refusal, Value};
pub use fs_kernel_interfaces::object::Node;
pub use fs_kernel_settings::{
    Coded, Health, Instance, InstanceLogEntry, InstanceStore, KnownRules, Lock, LockChange, Place,
    ProfileCode, ProfileName, ProfileRecords, ProfileRef, ProfileSet, ProgramName, ProgramRules,
    Raw, Scope, SettingCode, SettingKey, SettingsStore, Snapshot, Stamp, Stampd, index_step_ok,
    keys,
};
pub use fs_kernel_types::coded::Param;
pub use fs_kernel_types::{BasicValue, ObjectId, Reference, Utc};
pub use fs_objects::v5::setting::{
    Actor, DOMAIN, IndexChange, IndexRows, Outcome, PlaceRow, Prim, RecordNode, ScopeRow,
    SettingOp, SettingRows, Writer,
};
pub use fs_objects::v5::{Error as RowsError, Inspect, Store};

/// `key=value` text parameters, `kind=...`: the names of the parameters of the codes (one spelling).
pub mod params {
    pub use fs_kernel_settings::keys::{BY, CAUSE, FILE, KEY, REASON, WHICH};
    /// Found / known step counts of `store-newer`.
    pub const FOUND: &str = "found";
    /// See `FOUND`.
    pub const KNOWN: &str = "known";
}
