//! The rights of the settings module: a key declared `human_only` exists only for a person.
//!
//! Pattern: Strategy - `SettingsRules` is the `RightsRules` of ONE data kind (settings); the wrapper `fs_rpc::Guarded` asks it before
//! every read and every change, the module (`SettingsCore`) never checks a right itself. Fail closed: everything that is not a
//! person outside a run (a bot, a run, every actor added later) is restricted.

use std::collections::BTreeSet;

use fs_kernel_decision::{Decide, Ruling};
use fs_kernel_interfaces::module::{
    Allowed, Ask, Context, Denied, HiddenReason, Initiator, RightsRules,
};
use fs_kernel_interfaces::object::refuse_profile_write;
use fs_kernel_settings::Catalog;

/// The reason code of a refusal by these rules (a code, never a sentence).
pub const HUMAN_ONLY: &str = "human-only";

/// Pattern: Strategy (`RightsRules`) - the rights of the settings of one catalog.
///
/// `human_only` record and an actor that is not a person: `Deny` for EVERY command and read (fail closed per record: a command
/// added later is shut too; the record is struck out, it does not exist for that actor); a question without that record is `Allow`
/// (a command the module does not know ends in `unknown-command`, not in a right). No `Default`: an empty rule would allow everything.
#[derive(Clone, Debug)]
pub struct SettingsRules {
    human_only: BTreeSet<String>,
}

impl SettingsRules {
    /// The rules of `catalog`: the keys it declares `human_only`.
    #[must_use]
    pub fn of(catalog: &Catalog) -> Self {
        Self {
            human_only: catalog
                .iter()
                .filter(|d| d.human_only)
                .map(|d| d.key.as_str().to_owned())
                .collect(),
        }
    }

    fn restricted(who: &Context, record: &str) -> bool {
        // The contract's rule: a person outside a run; a bot, a run and an actor added later are restricted. And an AI seat: a context
        // that the door stamped `Ai` is no person even where its actor says person (`Context::in_person` does not look at the stamp), so
        // it is restricted too (stricter yes, weaker never; the same sentence as the object host's `Reading::in_person`).
        (refuse_profile_write(who).is_err() || who.initiator() != Initiator::Person)
            && !record.is_empty()
    }
}

impl Decide<Ask<'_>> for SettingsRules {
    type Yes = Allowed;
    type No = Denied;

    fn decide(&self, ask: &Ask<'_>) -> Ruling<Allowed, Denied> {
        let record = ask.record.unwrap_or_default();
        if self.human_only.contains(record) && Self::restricted(ask.who, record) {
            return Ruling::No(Denied::fixed(HUMAN_ONLY));
        }
        Ruling::Yes(Allowed::new())
    }
}

impl RightsRules for SettingsRules {
    fn hidden(&self, who: &Context, record: &str, _field: &str) -> Option<HiddenReason> {
        (self.human_only.contains(record) && Self::restricted(who, record))
            .then_some(HiddenReason::NoRight)
    }
}
