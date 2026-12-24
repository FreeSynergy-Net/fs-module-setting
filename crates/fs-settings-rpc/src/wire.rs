//! Values between Rust and the contract `settings`: raw values, scopes, places, snapshots, the profile index.
//!
//! Pattern: Adapter (both directions). A wire message that does not fit what the port knows is a `Coded` error
//! (`store-broken{cause=wire}`), never a panic and never a silent default.

use crate::Coded;
use std::collections::BTreeMap;

use fs_kernel_interfaces::common_capnp::problem;
use fs_kernel_settings::{
    KnownRules, Place, ProfileName, ProfileRef, ProfileSet, ProgramName, ProgramRule, ProgramRules,
    Raw, Scope, SettingCode, SettingKey, Snapshot, keys,
};
use fs_rpc::Problem;

use crate::problem::{from_problem, to_problem};
use crate::settings_capnp::{self as w, entry, index, named, program_rules, raw, scope};

/// `store-broken{cause=wire}`: the other end sent something the contract does not allow.
#[must_use]
pub fn broken(what: &str) -> Coded<SettingCode> {
    Coded::new(SettingCode::StoreBroken)
        .with_text(keys::CAUSE, "wire")
        .with_text(keys::KIND, what)
}

fn from_capnp(e: &capnp::Error) -> Coded<SettingCode> {
    broken(&e.to_string())
}

/// Writes a raw value.
pub fn write_raw(mut out: raw::Builder<'_>, r: &Raw) {
    match r {
        Raw::Bool(b) => out.set_flag(*b),
        Raw::Int(i) => out.set_whole(*i),
        Raw::Str(s) => out.set_text(s.as_str()),
    }
}

/// Reads a raw value.
///
/// # Errors
/// `store-broken{cause=wire}`.
pub fn read_raw(r: raw::Reader<'_>) -> Result<Raw, Coded<SettingCode>> {
    Ok(match r.which().map_err(|e| broken(&e.to_string()))? {
        raw::Flag(b) => Raw::Bool(b),
        raw::Whole(i) => Raw::Int(i),
        raw::Text(t) => Raw::Str(
            t.map_err(|e| from_capnp(&e))?
                .to_string()
                .map_err(|_| broken("utf8"))?,
        ),
    })
}

/// Writes a scope.
pub fn write_scope(mut out: scope::Builder<'_>, s: &Scope) {
    match s {
        Scope::General => out.set_general(()),
        Scope::Program(p) => out.set_program(p.as_str()),
    }
}

/// Reads a scope.
///
/// # Errors
/// `program-invalid` for a bad program name; `store-broken{cause=wire}` otherwise.
pub fn read_scope(r: scope::Reader<'_>) -> Result<Scope, Coded<SettingCode>> {
    match r.which().map_err(|e| broken(&e.to_string()))? {
        scope::General(()) => Ok(Scope::General),
        scope::Program(t) => {
            let name = t
                .map_err(|e| from_capnp(&e))?
                .to_str()
                .map_err(|_| broken("utf8"))?;
            Ok(Scope::Program(ProgramName::new(name)?))
        }
    }
}

/// The wire form of a place.
#[must_use]
pub fn place_to_wire(p: Place) -> w::Place {
    match p {
        Place::Profile => w::Place::Profile,
        Place::Device => w::Place::Device,
    }
}

/// The port form of a place.
#[must_use]
pub fn place_of_wire(p: w::Place) -> Place {
    match p {
        w::Place::Profile => Place::Profile,
        w::Place::Device => Place::Device,
    }
}

/// Writes the problems of a list as wire problems.
pub fn write_problems(
    list: capnp::struct_list::Builder<'_, problem::Owned>,
    problems: &[Coded<SettingCode>],
) {
    let mut list = list;
    for (i, c) in (0..).zip(problems) {
        to_problem(c).write(list.reborrow().get(i));
    }
}

/// Reads wire problems back as codes; a problem of another type becomes `store-broken{cause=wire}`.
///
/// # Errors
/// A malformed list.
pub fn read_problems(
    list: capnp::struct_list::Reader<'_, problem::Owned>,
) -> Result<Vec<Coded<SettingCode>>, Coded<SettingCode>> {
    let mut out = Vec::new();
    for p in list {
        let p = Problem::read(p).map_err(|e| from_capnp(&e))?;
        out.push(from_problem(&p).unwrap_or_else(|| broken("problem")));
    }
    Ok(out)
}

/// Writes a snapshot.
pub fn write_snapshot(mut out: w::snapshot::Builder<'_>, s: &Snapshot) {
    let mut values = out
        .reborrow()
        .init_values(u32::try_from(s.values.len()).unwrap_or(0));
    for (i, (k, v)) in (0..).zip(&s.values) {
        let mut e = values.reborrow().get(i);
        e.set_key(k.as_str());
        write_raw(e.init_value(), v);
    }
    write_problems(
        out.init_problems(u32::try_from(s.problems.len()).unwrap_or(0)),
        &s.problems,
    );
}

/// Reads a snapshot.
///
/// # Errors
/// `store-broken{cause=wire}` for a key or value that is no setting.
pub fn read_snapshot(r: w::snapshot::Reader<'_>) -> Result<Snapshot, Coded<SettingCode>> {
    let mut values = BTreeMap::new();
    for e in r.get_values().map_err(|e| from_capnp(&e))? {
        let e: entry::Reader<'_> = e;
        let key = e
            .get_key()
            .map_err(|e| from_capnp(&e))?
            .to_str()
            .map_err(|_| broken("utf8"))?;
        let key = SettingKey::parse(key)?;
        values.insert(key, read_raw(e.get_value().map_err(|e| from_capnp(&e))?)?);
    }
    let problems = read_problems(r.get_problems().map_err(|e| from_capnp(&e))?)?;
    Ok(Snapshot { values, problems })
}

/// The profile index as the wire index: base value = `top`, `active` empty = the base.
pub fn write_index(mut out: index::Builder<'_>, set: &ProfileSet<u64>) {
    out.set_top(set.get(&ProfileRef::Base).copied().unwrap_or(0));
    let names: Vec<&ProfileName> = set.names().collect();
    let mut list = out
        .reborrow()
        .init_named(u32::try_from(names.len()).unwrap_or(0));
    for (i, n) in (0..).zip(names) {
        let mut e: named::Builder<'_> = list.reborrow().get(i);
        e.set_id(set.get(&ProfileRef::Named(n.clone())).copied().unwrap_or(0));
        e.set_name(n.as_str());
    }
    out.set_active(match set.active() {
        ProfileRef::Base => "",
        ProfileRef::Named(n) => n.as_str(),
    });
}

/// Reads a profile index.
///
/// # Errors
/// `store-broken{cause=wire}`: a bad or doubled name, or an active name that is not in the list.
pub fn read_index(r: index::Reader<'_>) -> Result<ProfileSet<u64>, Coded<SettingCode>> {
    let mut set = ProfileSet::new(r.get_top());
    for e in r.get_named().map_err(|e| from_capnp(&e))? {
        let name = e
            .get_name()
            .map_err(|e| from_capnp(&e))?
            .to_str()
            .map_err(|_| broken("utf8"))?;
        let name = ProfileName::new(name).map_err(|_| broken("profile-name"))?;
        set.create(name.clone(), None)
            .map_err(|_| broken("profile-name"))?;
        if let Some(id) = set.get_mut(&ProfileRef::Named(name)) {
            *id = e.get_id();
        }
    }
    let active = r
        .get_active()
        .map_err(|e| from_capnp(&e))?
        .to_str()
        .map_err(|_| broken("utf8"))?;
    if !active.is_empty() {
        let name = ProfileName::new(active).map_err(|_| broken("profile-name"))?;
        set.switch(ProfileRef::Named(name))
            .map_err(|_| broken("active-profile"))?;
    }
    Ok(set)
}

pub use crate::wire_log::{
    read_id, read_lock, read_log_entry, write_id, write_lock, write_log_entry,
};

/// Pattern: Adapter (wire answer -> `KnownRules`). Reads the answer of `Store.programRules`: `unknown` is `NotKnown`; an
/// entry whose rule this end does not know is `GlobalOnly` (the strict one); a key that is no setting makes the whole
/// answer `NotKnown`. Nothing unread is ever "may".
#[must_use]
pub fn read_known_rules(r: program_rules::Reader<'_>) -> KnownRules {
    let Ok(program_rules::Known(Ok(list))) = r.which() else {
        return KnownRules::NotKnown;
    };
    let mut rules = Vec::new();
    for e in list {
        let Some(key) = e
            .get_key()
            .ok()
            .and_then(|k| k.to_str().ok())
            .and_then(|k| SettingKey::parse(k).ok())
        else {
            return KnownRules::NotKnown;
        };
        let rule = match e.get_rule() {
            Ok(w::ProgramRule::May) => ProgramRule::May,
            Ok(w::ProgramRule::GlobalOnly) | Err(_) => ProgramRule::GlobalOnly,
        };
        rules.push((key, rule));
    }
    KnownRules::Known(rules.into_iter().collect::<ProgramRules>())
}

/// Writes `known` as the answer of `Store.programRules`. `fs-settings` 0.7 offers no way to list the rules, so only the
/// state "the person said nothing" (the empty set) is written as `known`; every other answer is written as `unknown`
/// (the strict side, never a lie in the permissive direction) until the rules can be listed.
pub fn write_known_rules(out: program_rules::Builder<'_>, known: &KnownRules) {
    match known {
        KnownRules::Known(rules) if *rules == ProgramRules::default() => {
            out.init_known(0);
        }
        _ => {
            let mut list = out.init_unknown(1);
            to_problem(&Coded::new(SettingCode::RulesNotKnown)).write(list.reborrow().get(0));
        }
    }
}

#[cfg(test)]
mod known_rules_tests {
    //! Pattern: Specification (the closed side of `read_known_rules` on the wire: a `known` answer with a bad key is `NotKnown`).
    use super::*;

    fn answer(keys: &[&str]) -> KnownRules {
        let mut message = capnp::message::Builder::new_default();
        let root = message.init_root::<program_rules::Builder<'_>>();
        let mut list = root.init_known(u32::try_from(keys.len()).unwrap());
        for (i, key) in keys.iter().enumerate() {
            let mut e = list.reborrow().get(u32::try_from(i).unwrap());
            e.set_key(key);
            e.set_rule(w::ProgramRule::May);
        }
        read_known_rules(message.get_root_as_reader().unwrap())
    }

    #[test]
    fn a_known_entry_with_a_key_that_is_no_setting_makes_the_answer_not_known() {
        assert_eq!(answer(&["Not A Key!"]), KnownRules::NotKnown);
        // one good entry does not save the answer
        assert_eq!(
            answer(&["program.tasks.week-start", "Not A Key!"]),
            KnownRules::NotKnown
        );
    }

    #[test]
    fn a_known_entry_with_a_good_key_is_known() {
        assert!(matches!(
            answer(&["program.tasks.week-start"]),
            KnownRules::Known(_)
        ));
    }
}
