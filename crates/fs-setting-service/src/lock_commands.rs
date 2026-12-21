//! The commands `value.lock` and `value.unlock`: an administrator holds a key at the instance layer with a reason.
//!
//! Pattern: Strategy (`fs_interfaces::object::Handler`) - one object per command, found by key in the handlers of the module.
//! The door asks the rights before a handler runs (the owner only, a person outside a run: both commands are `human_only`);
//! the lock right of the instance layer is asked again at the target by the desk. Which key is locked is the record, never an
//! argument. A locked key is then refused by `value.set` with `settings.locked: <reason>` (the write rules of fs-settings).
#![allow(clippy::result_large_err)] // `Refusal` is the one refusal type of the contract

use std::rc::Rc;
use std::sync::Arc;

use fs_interfaces::module::{Applied, Invocation, Refusal, kinds};
use fs_interfaces::object::{Handler, Keyed, Reply, Stamped};
use fs_settings::SettingKey;
use fs_settings_rpc::refusal_of;

use crate::desk::Desk;
use crate::views::Views;

/// The command that locks a key (arguments `value`, `reason`).
pub(crate) const LOCK: &str = "value.lock";
/// The command that lifts a lock (argument `reason`).
pub(crate) const UNLOCK: &str = "value.unlock";

/// What a command of these two says it did.
const DONE: [&str; 2] = ["locked", "unlocked"];

fn bad(detail: &str) -> Refusal {
    Refusal::saying(&kinds::BAD_ARGUMENTS, detail)
}

/// The argument `name`, once; any other argument, a doubled one or a missing one fails the command.
fn take<'a>(asked: &'a Invocation, names: &[&str]) -> Result<Vec<&'a str>, Refusal> {
    let mut found: Vec<Option<&str>> = vec![None; names.len()];
    for a in &asked.args {
        let at = names
            .iter()
            .position(|n| *n == a.path)
            .ok_or_else(|| bad("unknown argument"))?;
        if found[at].replace(a.text.as_str()).is_some() {
            return Err(bad("doubled argument"));
        }
    }
    found
        .into_iter()
        .map(|f| f.ok_or_else(|| bad("a required argument is missing")))
        .collect()
}

fn key_of(asked: &Invocation) -> Result<SettingKey, Refusal> {
    let record = asked.record.as_deref().filter(|r| !r.is_empty());
    let record = record.ok_or_else(|| bad("a setting is named by its record"))?;
    SettingKey::parse(record)
        .map_err(|_| Refusal::saying(&kinds::UNKNOWN_RECORD, "no such setting"))
}

/// The desk of the views, or the refusal of a layer that has none (the person's layer holds no lock).
pub(crate) fn desk_of(views: &Views) -> Result<Arc<Desk>, Refusal> {
    views
        .desk()
        .ok_or_else(|| Refusal::saying(&kinds::UNSUPPORTED, "settings.no-instance-layer"))
}

/// Pattern: Strategy - `value.lock` or `value.unlock`.
pub(crate) struct LockCommand {
    word: &'static str,
}

impl LockCommand {
    pub(crate) const fn new(word: &'static str) -> Self {
        Self { word }
    }

    async fn go(&self, views: &Views, sent: &Stamped) -> Result<Applied, Refusal> {
        let asked = &sent.command().what;
        let key = key_of(asked)?;
        let lock = self.word == LOCK;
        let args = take(
            asked,
            if lock {
                &["value", "reason"]
            } else {
                &["reason"]
            },
        )?;
        let args: Vec<String> = args.into_iter().map(str::to_owned).collect();
        let (desk, who, at) = (desk_of(views)?, sent.who().clone(), key.clone());
        let done = tokio::task::spawn_blocking(move || match args.as_slice() {
            [value, reason] => desk.lock(&who, &at, value, reason),
            [reason] => desk.unlock(&who, &at, reason),
            _ => Ok(false),
        })
        .await
        .map_err(|_| Refusal::saying(&kinds::UNAVAILABLE, "store call failed"))?
        .map_err(|c| refusal_of(&c))?;
        let mut applied = Applied::default();
        key.as_str().clone_into(&mut applied.record);
        // `locked` / `unlocked`; the same call again changes nothing and says so.
        let word = DONE[usize::from(!lock)];
        (if done { word } else { "unchanged" }).clone_into(&mut applied.text);
        Ok(applied)
    }
}

impl Keyed for LockCommand {
    fn key(&self) -> &str {
        self.word
    }
}

impl Handler<Rc<Views>> for LockCommand {
    fn run<'a>(&'a self, views: &'a Rc<Views>, sent: &'a Stamped) -> Reply<'a, Applied> {
        Box::pin(self.go(views, sent))
    }
}
