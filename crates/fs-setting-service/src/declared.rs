//! The port of the key declarations and the one rule about names.
//!
//! Pattern: Strategy in a Registry (the trait) and Specification (`own_prefix`: "this key belongs to this owner").

use fs_kernel_registry::Keyed;
use fs_kernel_settings::{Catalog, Coded, Owner, SettingCode};

/// Why declarations were refused: a code of `fs-settings` with its parameters, never a sentence.
pub type Refusal = Coded<SettingCode>;

/// Pattern: Strategy in a Registry - ONE source of key declarations ([`Keyed::key`] = where they come from: `packages`, `built-in`).
/// A source answers only keys under the name of the owner asked for; a key under another owner's name is refused, never merged.
pub trait Declared: Keyed + Send + Sync {
    /// What `owner` declares. Unknown owner: the empty catalog (then nothing of it can be set: closed).
    ///
    /// # Errors
    /// A [`Refusal`] when what the source holds for `owner` cannot be read, does not fit, or names another owner.
    fn declared(&self, owner: &Owner) -> Result<Catalog, Refusal>;

    /// The owners this source declares keys for: what a service reads its catalog from.
    ///
    /// # Errors
    /// A [`Refusal`] when the source cannot be listed; then it adds no owner.
    fn owners(&self) -> Result<Vec<Owner>, Refusal>;
}

/// The start of every key `owner` may declare: `<kind>.<name>.`.
pub(crate) fn own_prefix(owner: &Owner) -> String {
    format!("{}.{}.", owner.kind().prefix(), owner.name())
}
