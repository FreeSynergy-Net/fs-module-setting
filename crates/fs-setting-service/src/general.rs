//! A change of a setting that belongs to no program: it goes into the person's general layer.
//!
//! Pattern: Adapter - the command of the module onto the door `Surface::of` of `fs-settings` with `Target::AllPrograms`.
//! `SettingsCore` writes into a program's layer only; when it can be told the target, this file goes.
#![allow(clippy::result_large_err)] // `Refusal` is the one refusal type of the contract

use std::sync::Arc;

use fs_interfaces::module::{Applied, Context, Refusal};
use fs_interfaces::object::Stamped;
use fs_settings::{
    Coded, Declaration, Layer, Raw, SettingCode, SettingKey, Settings, Surface, Target, Value,
};

fn bad(detail: &str) -> Refusal {
    Refusal::of("bad-arguments", 400, detail)
}

/// The text of a form as a value of the declared kind: the kind says which reading fits.
fn value_of(declared: &Declaration, text: &str) -> Option<Value> {
    [
        text.parse().ok().map(Raw::Bool),
        text.parse().ok().map(Raw::Int),
        Some(Raw::Str(text.to_owned())),
    ]
    .into_iter()
    .flatten()
    .find_map(|raw| declared.kind.read(&declared.key, Layer::Person, &raw).ok())
}

/// The new value of the command: `value.set` takes `value` once, `value.reset` none; `key` may repeat the record.
fn asked(settings: &Settings, key: &SettingKey, sent: &Stamped) -> Result<Option<Value>, Refusal> {
    let command = &sent.command().what;
    let stores = command.command == fs_settings_rpc::SET;
    let mut text = None;
    for arg in &command.args {
        match arg.path.as_str() {
            "value" if stores && text.is_none() => text = Some(arg.text.as_str()),
            "key" if arg.text == key.as_str() => {}
            _ => return Err(bad("unknown or doubled argument")),
        }
    }
    if !stores {
        return Ok(None);
    }
    let declared = settings
        .catalog()
        .get(key)
        .ok_or_else(|| Refusal::of("unknown-record", 404, "no such setting"))?;
    value_of(declared, text.ok_or_else(|| bad("value is required"))?)
        .map(Some)
        .ok_or_else(|| bad("value does not fit"))
}

fn refusal(why: &Coded<SettingCode>) -> Refusal {
    match why.code() {
        SettingCode::Locked => Refusal::of("conflict", 409, "locked"),
        SettingCode::NoRight => Refusal::of("forbidden", 403, "no-right"),
        _ => Refusal::of("internal", 500, "store"),
    }
}

/// Saves what `sent` asks for `key`, as the sender of `sent` (a bot or a run is refused by the door).
pub(crate) async fn save(
    settings: &Arc<Settings>,
    key: SettingKey,
    sent: &Stamped,
) -> Result<Applied, Refusal> {
    let value = asked(settings, &key, sent)?;
    let (settings, who): (_, Context) = (settings.clone(), sent.who().clone());
    let mut done = Applied::default();
    key.as_str().clone_into(&mut done.record);
    value
        .as_ref()
        .map_or("reset", |_| "set")
        .clone_into(&mut done.text);
    tokio::task::spawn_blocking(move || {
        Surface::of(&settings, &who)
            .save(&key, value.as_ref(), Target::AllPrograms)
            .map_err(|why| refusal(&why))
    })
    .await
    .map_err(|_| Refusal::of("unavailable", 503, "store call failed"))??;
    Ok(done)
}
