//! The natives of the record `grid-layout` (the sheet is `commands.toml`): what a sheet cannot say is here.
//!
//! Pattern: Facade - this file only declares modules and re-exports.

#![warn(clippy::pedantic)]

mod fields;
mod place;
mod refusal;

pub use fields::{create_fields, read_layout, update_fields};
pub use place::{PLACE_PART_MOST, key_of};
pub use refusal::LayoutRefusal;
