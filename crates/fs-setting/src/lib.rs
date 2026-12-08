//! `fs-setting`: keeps the settings and profiles of one person (or of one instance) in the database. That is its ONE responsibility:
//! the ports `SettingsStore` and `InstanceStore` of `fs-settings` over the rows of `fs-objects` `v5::setting` ([`DbSettingsStore`]), and
//! its port `ProfileRecords` over the record rows of the instance database ([`DbProfileRecords`]).
//!
//! Rules: a broken or newer file is never opened, changed or deleted (emergency mode says why, openly); the only new file after a
//! broken one comes from [`repair`], run by the person; time and OS user of the log are set by the store, never by the caller.
//!
//! Not here: what a setting or a profile is and its rules (`fs-settings`), exchange formats, sockets and doors, key declarations,
//! command words.
//!
//! Pattern: Repository (the store ports over the database).

#![deny(missing_docs)]
#![warn(clippy::pedantic)]

mod clock;
mod db_batch;
mod db_index;
mod db_instance;
mod db_port;
mod db_records;
mod db_store;
mod error_map;
mod instance_source;
mod ops;
mod paths;
mod ports;
mod prim;
mod record_tree;
mod repair;

#[cfg(unix)]
pub use clock::user_of;
pub use clock::{Clock, OsUser, fixed_clock, system_clock, system_os_user};
pub use db_index::{changes, to_set};
pub use db_records::DbProfileRecords;
pub use db_store::DbSettingsStore;
pub use instance_source::{InstanceSource, NoInstance};
pub use ops::{Op, Target};
pub use paths::{DB_NAME, DbPlace, Env, Os, resolve, resolve_in};
pub use ports::{Coded, SettingCode};
pub use repair::{RepairReport, repair};
