//! `fs-setting-service`: the service of the module setting. Its ONE responsibility: start the module (database, owner, key
//! declarations) and put its doors on a connection: the contract `settings` and the form source, both on ONE seat.
//!
//! Rules: the owner comes from the module person, and while it is unknown nobody writes (the answer says why). An owner declares only keys under
//! its own prefix; the same key from two sources is refused; what cannot be read declares nothing. No door for a run.
//!
//! Not here: storage (`fs-setting`), what a setting is (`fs-settings`), the wire and who may write (`fs-settings-rpc`).
//!
//! Pattern: Facade - this file only declares modules and re-exports.

#![deny(missing_docs)]
#![warn(clippy::pedantic)]

mod choices;
mod declarations;
mod declared;
mod desk;
mod doors;
mod layer;
mod lock_commands;
mod log;
mod log_page;
#[cfg(feature = "maker")]
mod maker;
mod module;
mod open;
mod packages;
mod page_cut;
mod parts;
mod rights;
mod scope;
mod start;
mod views;

pub use declarations::Declarations;
pub use declared::{Declared, Refusal};
pub use doors::SettingService;
pub use layer::Layer;
pub use log::Log;
#[cfg(feature = "maker")]
pub use maker::{SettingMaker, maker};
pub use module::SettingModule;
pub use packages::{MAX_FILE_BYTES, Packages};
