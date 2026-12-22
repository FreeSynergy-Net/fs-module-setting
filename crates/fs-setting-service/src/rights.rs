//! Who may read and change settings through the form door.
//!
//! Pattern: State - the owner is known (`OwnerOnly` of the module kit with [`HumanOnlyKeys`] as its difference) or not yet
//! ([`NotYetOwned`]: the person reads, every change is refused with the reason). The door asks; no handler checks a right.
//! Extends: `fs_kernel_rights::OwnerOnly`.

use std::collections::BTreeSet;

use fs_kernel_decision::{Decide, Ruling};
use fs_kernel_interfaces::module::{
    Actor, Allowed, Ask, Caller, Context, Denied, HiddenReason, READ_COMMAND, RightsRules, Verdict,
};
use fs_kernel_interfaces::object::refuse_profile_write;
use fs_kernel_rights::{FieldRef, NO_CONNECTION, NOT_A_PERSON, OwnerExtra, OwnerOnly, RefusalCode};
use fs_kernel_types::PersonRef;
use fs_settings::Catalog;

/// The reason of a change while the module person does not know "me": the word of the contract `settings`.
pub(crate) const OWNER_NOT_KNOWN: RefusalCode =
    match RefusalCode::parse(fs_settings_rpc::OWNER_UNKNOWN) {
        Some(code) => code,
        None => panic!("a refusal code"),
    };

const HUMAN_ONLY: RefusalCode = match RefusalCode::parse(fs_settings_rpc::HUMAN_ONLY) {
    Some(code) => code,
    None => panic!("a refusal code"),
};

/// Pattern: Template Method hook - a key declared `human-only` does not exist for anything but a person outside a run.
#[derive(Clone, Debug)]
pub(crate) struct HumanOnlyKeys(BTreeSet<String>);

impl HumanOnlyKeys {
    pub(crate) fn of(catalog: &Catalog) -> Self {
        Self(
            catalog
                .iter()
                .filter(|d| d.human_only)
                .map(|d| d.key.as_str().to_owned())
                .collect(),
        )
    }
}

impl OwnerExtra for HumanOnlyKeys {
    fn refuse(&self, ask: &Ask<'_>) -> Option<RefusalCode> {
        let held = ask.record.is_some_and(|r| self.0.contains(r));
        (held && refuse_profile_write(ask.who).is_err()).then_some(HUMAN_ONLY)
    }

    fn hide(&self, who: &Context, at: &FieldRef<'_>) -> Option<HiddenReason> {
        (refuse_profile_write(who).is_err() && self.0.iter().any(|k| at.is_on(k)))
            .then_some(HiddenReason::NoRight)
    }
}

/// Pattern: Null Object (State "no owner yet") - reading for a person on a living connection, never a change.
struct NotYetOwned(HumanOnlyKeys);

impl NotYetOwned {
    fn stranger(who: &Context) -> Option<RefusalCode> {
        if who.actor() != Actor::Person {
            return Some(NOT_A_PERSON);
        }
        (!(matches!(who.caller(), Caller::Connection { .. }) && who.link().living()))
            .then_some(NO_CONNECTION)
    }

    /// A bot or a run is told "not a person" first: it never learns whether an owner is known.
    fn change(ask: &Ask<'_>) -> Option<RefusalCode> {
        (ask.command != READ_COMMAND).then(|| {
            if refuse_profile_write(ask.who).is_err() {
                NOT_A_PERSON
            } else {
                OWNER_NOT_KNOWN
            }
        })
    }
}

impl<'a> Decide<Ask<'a>> for NotYetOwned {
    type Yes = Allowed;
    type No = Denied;

    fn decide(&self, ask: &Ask<'a>) -> Verdict {
        Self::stranger(ask.who)
            .or_else(|| Self::change(ask))
            .or_else(|| self.0.refuse(ask))
            .map_or(Ruling::Yes(Allowed::new()), RefusalCode::verdict)
    }
}

impl RightsRules for NotYetOwned {
    fn hidden(&self, who: &Context, record: &str, _field: &str) -> Option<HiddenReason> {
        if Self::stranger(who).is_some() {
            return Some(HiddenReason::NoRight);
        }
        (refuse_profile_write(who).is_err() && self.0.0.contains(record))
            .then_some(HiddenReason::NoRight)
    }
}

/// The rules of the state the service starts in.
pub(crate) fn rules_of(owner: Option<PersonRef>, keys: HumanOnlyKeys) -> Box<dyn RightsRules> {
    match owner {
        Some(owner) => Box::new(OwnerOnly::extended(owner, keys)),
        None => Box::new(NotYetOwned(keys)),
    }
}

#[cfg(test)]
mod tests {
    use fs_kernel_types::{BasicValue, PersonArt, Reference};
    use fs_settings::{Declaration, GroupId, Kind, SettingKey, Value};

    use super::*;

    const SECRET: &str = "fs.mcp.secret";

    fn me() -> PersonRef {
        PersonRef {
            id: Reference::parse("urn:uuid:01900000-0000-7000-8000-000000000000").unwrap(),
            art: PersonArt::Person,
            abzug: None,
        }
    }

    fn keys() -> HumanOnlyKeys {
        let secret = Declaration::new(
            SettingKey::parse(SECRET).unwrap(),
            Kind::Flag,
            Value::Flag(false),
            GroupId::new("ai").unwrap(),
        );
        HumanOnlyKeys::of(&Catalog::of(vec![secret.human_only()]).unwrap())
    }

    fn of(actor: Actor) -> Context {
        let caller = Caller::Connection {
            system_id: "1000".into(),
            system_name: None,
        };
        Context::from_connection(caller, actor, me())
    }

    /// A bot reads and changes nothing in either state, and never learns whether an owner is known.
    #[test]
    fn a_bot_gets_nothing_and_the_same_answer_in_both_states() {
        let bot = of(Actor::Bot);
        for owner in [Some(me()), None] {
            let rules = rules_of(owner, keys());
            for command in [READ_COMMAND, "value.set", "value.reset"] {
                let ask = Ask::new(
                    &bot,
                    command,
                    Some(SECRET),
                    fs_kernel_types::Utc::from_millis(0),
                );
                assert_eq!(rules.decide(&ask), NOT_A_PERSON.verdict(), "{command}");
            }
            assert_eq!(
                rules.hidden(&bot, SECRET, "value"),
                Some(HiddenReason::NoRight)
            );
        }
    }
}
