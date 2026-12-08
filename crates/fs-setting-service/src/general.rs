//! A change of a setting that belongs to no program: it goes into the person's general layer.
//!
//! Pattern: Adapter - the command of the module onto the one write path of `fs-settings` (`Surface::writable`, then
//! `save_writable` with the token) in the scope `Global`. `SettingsCore` writes into a program's layer only; when it can
//! be told the scope, this file goes. No rule is here: lock, program rule and value kind answer in `fs-settings`.
#![allow(clippy::result_large_err)] // `Refusal` is the one refusal type of the contract

use std::sync::Arc;

use fs_interfaces::module::{Applied, Context, Refusal};
use fs_interfaces::object::Stamped;
use fs_kernel_decision::{Ruling, Why};
use fs_settings::{
    Coded, NewValue, SettingCode, SettingKey, Settings, Surface, WriteAsk, WriteScope,
};
use fs_types::value_kind::Written;

fn bad(detail: &str) -> Refusal {
    Refusal::of("bad-arguments", 400, detail)
}

/// A reason of a write rule, passed on unchanged: its problem kind, its status, its code.
fn refused(why: &dyn Why) -> Refusal {
    let kind = why.kind();
    Refusal::of(kind.key(), kind.status().code(), &why.code().to_string())
}

/// What the write itself can still say (a lock set since the token was made, a store that cannot write).
fn failed(why: &Coded<SettingCode>) -> Refusal {
    match why.code() {
        SettingCode::Locked => Refusal::of("forbidden", 403, "settings.locked"),
        SettingCode::NoRight => Refusal::of("forbidden", 403, "settings.no-right"),
        _ => Refusal::of("internal", 500, "store"),
    }
}

/// The new value of the command: `value.set` takes `value` once, `value.reset` none; `key` may repeat the record.
fn asked(key: &SettingKey, sent: &Stamped) -> Result<Option<Written>, Refusal> {
    let command = &sent.command().what;
    let stores = command.command == fs_settings_rpc::SET;
    let mut text = None;
    for arg in &command.args {
        match arg.path.as_str() {
            "value" if stores && text.is_none() => text = Some(Written::new(&arg.text)),
            "key" if arg.text == key.as_str() => {}
            _ => return Err(bad("unknown or doubled argument")),
        }
    }
    if stores && text.is_none() {
        return Err(bad("value is required"));
    }
    Ok(text)
}

/// Saves what `sent` asks for `key`, as the sender of `sent` (a bot or a run is refused by the door).
pub(crate) async fn save(
    settings: &Arc<Settings>,
    key: SettingKey,
    sent: &Stamped,
) -> Result<Applied, Refusal> {
    let written = asked(&key, sent)?;
    let (settings, who): (_, Context) = (settings.clone(), sent.who().clone());
    let mut done = Applied::default();
    key.as_str().clone_into(&mut done.record);
    written
        .as_ref()
        .map_or("reset", |_| "set")
        .clone_into(&mut done.text);
    tokio::task::spawn_blocking(move || {
        let surface = Surface::of(&settings, &who);
        let change = written.as_ref().map_or(NewValue::Reset, NewValue::Set);
        match surface.writable(&WriteAsk::change(&key, &WriteScope::Global, change)) {
            Ruling::Yes(go) => surface
                .save_writable(go)
                .map(drop)
                .map_err(|why| failed(&why)),
            Ruling::No(reasons) => Err(reasons.iter().next().map_or_else(
                || Refusal::of("forbidden", 403, "settings.no-right"),
                |why| refused(why),
            )),
            Ruling::Nothing => Err(Refusal::of("unknown-record", 404, "no such setting")),
            Ruling::NotYet(_) => Err(Refusal::of("unavailable", 503, "not decided yet")),
        }
    })
    .await
    .map_err(|_| Refusal::of("unavailable", 503, "store call failed"))??;
    Ok(done)
}
