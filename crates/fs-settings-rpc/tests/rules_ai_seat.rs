//! The people-only rule against EVERY kind of sender that is not a person at their own seat: an AI seat (a person connection stamped `Ai`),
//! a run, a bot and a module seat. A key declared `human_only` (as `fs.mcp.enabled` is in the starter's catalog) must be refused to all of
//! them and allowed to a person. Pattern: Conformance rows over the rule itself (`SettingsRules`), the one place of the decision.
#![allow(clippy::doc_markdown)]

mod module_support;

use fs_kernel_decision::{Decide as _, Ruling};
use fs_kernel_interfaces::module::{Actor, Ask, Caller, Context};
use fs_kernel_interfaces::object::ProfileRef;
use fs_kernel_types::{BasicValue as _, PersonArt, PersonRef, Reference, Utc};
use fs_settings_rpc::SettingsRules;
use module_support::{AI, WEEK, catalog};

fn person() -> PersonRef {
    PersonRef {
        id: Reference::parse(&format!(
            "urn:uuid:{}",
            module_support::PERSON.trim_start_matches("urn:uuid:")
        ))
        .unwrap(),
        art: PersonArt::Person,
        abzug: None,
    }
}

fn seat(actor: Actor) -> Context {
    let caller = Caller::Connection {
        system_id: "1000".into(),
        system_name: None,
    };
    Context::from_connection(caller, actor, person())
}

fn allowed(rules: &SettingsRules, who: &Context, record: &str) -> bool {
    matches!(
        rules.decide(&Ask::new(
            who,
            "value.set",
            Some(record),
            Utc::from_millis(0)
        )),
        Ruling::Yes(_)
    )
}

/// A person at their own seat may write the human-only key; nobody else may (an AI seat, a run, a bot).
#[test]
fn only_a_person_in_person_writes_a_human_only_key() {
    let rules = SettingsRules::of(&catalog());
    assert!(allowed(&rules, &seat(Actor::Person), AI), "a person");
    assert!(!allowed(&rules, &seat(Actor::Bot), AI), "a bot");
    let run = seat(Actor::Person).in_run(ProfileRef::named("run").unwrap());
    assert!(!allowed(&rules, &run, AI), "a run of the person");
    assert!(
        !allowed(&rules, &seat(Actor::Person).as_ai(), AI),
        "an AI seat (a person connection stamped Ai)"
    );
}

/// An ordinary key is open to the AI seat as before (the rule closes only the human-only keys).
#[test]
fn an_ordinary_key_is_not_closed_by_the_rule() {
    let rules = SettingsRules::of(&catalog());
    assert!(allowed(&rules, &seat(Actor::Person).as_ai(), WEEK));
}

/// The real key of the starter: `fs.mcp.enabled` declared `human_only` in a catalog. An AI seat, a run, a bot and a module's seat are
/// refused; only a person at their own seat may write it (the card of C1 and Advisor2: the starter only READS this key, the refusal
/// lives here).
#[test]
fn fs_mcp_enabled_is_written_by_a_person_only() {
    use fs_kernel_interfaces::module::{ModuleSeat, ProviderName};
    use fs_kernel_types::CheckedName as _;
    use fs_settings::{Catalog, Declaration, GroupId, Kind, SettingKey, Value};

    let enabled = "fs.mcp.enabled";
    let catalog = Catalog::of(vec![
        Declaration::new(
            SettingKey::parse(enabled).unwrap(),
            Kind::Flag,
            Value::Flag(false),
            GroupId::new("privacy").unwrap(),
        )
        .human_only(),
    ])
    .unwrap();
    let rules = SettingsRules::of(&catalog);
    assert!(allowed(&rules, &seat(Actor::Person), enabled), "a person");
    assert!(!allowed(&rules, &seat(Actor::Bot), enabled), "a bot");
    let run = seat(Actor::Person).in_run(ProfileRef::named("run").unwrap());
    assert!(!allowed(&rules, &run, enabled), "a run");
    assert!(
        !allowed(&rules, &seat(Actor::Person).as_ai(), enabled),
        "an AI seat"
    );
    let module = ModuleSeat::verified_by_door(ProviderName::parse("fs-module-people").unwrap())
        .expect("a seat");
    assert!(
        !allowed(&rules, &seat(Actor::Person).as_module_seat(module), enabled),
        "a module seat"
    );
}
