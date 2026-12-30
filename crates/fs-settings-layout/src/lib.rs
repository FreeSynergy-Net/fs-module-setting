//! The natives of the record `grid-layout` (the sheet is `sheet/commands.toml`): what a sheet cannot say is here.
//!
//! Pattern: Facade - this file only declares modules and re-exports.

#![warn(clippy::pedantic)]

mod fields;
mod refusal;

pub use fields::{create_fields, read_layout, update_fields};
pub use refusal::LayoutRefusal;
