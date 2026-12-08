//! The port of the key declarations and the one rule about names.
//!
//! Pattern: Strategy in a Registry (the trait) and Specification (`own_prefix`: "this key belongs to this program").

use fs_kernel_registry::Keyed;
use fs_settings::{Catalog, Coded, OwnerKind, ProgramName, SettingCode};

/// Why declarations were refused: a code of `fs-settings` with its parameters, never a sentence.
pub type Refusal = Coded<SettingCode>;

/// Pattern: Strategy in a Registry - ONE source of key declarations ([`Keyed::key`] = where they come from: `packages`, `built-in`).
/// A source answers only keys under the name of the program asked for; a key under another program's name is refused, never merged.
pub trait Declared: Keyed + Send + Sync {
    /// What `program` declares. Unknown program: the empty catalog (then nothing of it can be set: closed).
    ///
    /// # Errors
    /// A [`Refusal`] when what the source holds for `program` cannot be read, does not fit, or names another owner.
    fn declared(&self, program: &ProgramName) -> Result<Catalog, Refusal>;

    /// The programs this source declares keys for: what a service reads its catalog from.
    ///
    /// # Errors
    /// A [`Refusal`] when the source cannot be listed; then it adds no program.
    fn programs(&self) -> Result<Vec<ProgramName>, Refusal>;
}

/// The start of every key `program` may declare: `program.<name>.`.
pub(crate) fn own_prefix(program: &ProgramName) -> String {
    format!("{}.{}.", OwnerKind::Program.prefix(), program.as_str())
}
