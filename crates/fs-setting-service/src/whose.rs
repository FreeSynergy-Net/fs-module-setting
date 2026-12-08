//! Whose settings these are.
//!
//! Pattern: Null Object that fails closed - an unknown owner still lets a connection READ (it acts for the person of its OS
//! user), but nobody is the owner, so nobody writes.

use fs_rpc::{Caller, PersonOfConnection};
use fs_types::PersonRef;

/// The owner of this device, or nobody.
#[derive(Clone, Debug)]
pub(crate) struct Whose(Option<PersonRef>);

impl Whose {
    pub(crate) fn new(owner: Option<&PersonRef>) -> Self {
        Self(owner.cloned())
    }

    /// The one who may write; `None`: nobody.
    pub(crate) fn owner(&self) -> Option<&PersonRef> {
        self.0.as_ref()
    }
}

impl PersonOfConnection for Whose {
    fn person(&self, caller: &Caller) -> Option<PersonRef> {
        self.0
            .clone()
            .or_else(|| Some(fs_settings_rpc::person_of(caller)))
    }
}
