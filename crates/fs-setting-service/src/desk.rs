//! The administrator's desk of the instance layer: lock, unlock, and the log of what changed there.
//!
//! Pattern: Facade over `fs_settings::Admin` (the one place that knows the lock rules) with the lock right of the door
//! (`fs_settings_rpc::OwnerIsAdmin`, the same strategy the wire's `admin` capability uses). Fail closed: nobody holds the right
//! while the owner is unknown, and a person who is not the owner never holds it. Sync and blocking: call it off the runtime.

use std::sync::Arc;

use fs_interfaces::module::Context;
use fs_setting::DbSettingsStore;
use fs_settings::{
    Admin, Catalog, Coded, InstanceLogEntry, InstanceStore, Layer as SettingLayer, Raw,
    SettingCode, SettingKey, Value, keys, system_clock,
};
use fs_settings_rpc::{LockRightsOfSeat, OwnerIsAdmin};
use fs_types::PersonRef;

/// The desk of one instance layer.
pub(crate) struct Desk {
    store: Arc<DbSettingsStore>,
    catalog: Catalog,
    owner: Option<PersonRef>,
}

fn bad(key: &SettingKey, code: SettingCode) -> Coded<SettingCode> {
    Coded::new(code).with_text(keys::KEY, key.as_str())
}

impl Desk {
    pub(crate) fn new(
        store: Arc<DbSettingsStore>,
        catalog: Catalog,
        owner: Option<PersonRef>,
    ) -> Self {
        Self {
            store,
            catalog,
            owner,
        }
    }

    /// The handle for `who`: the actor is the person of the connection, never a name the caller claims.
    fn admin(&self, who: &Context) -> Admin {
        Admin {
            store: self.store.clone(),
            rights: OwnerIsAdmin.rights(who, self.owner.as_ref()),
            by: who.person().id.clone(),
            catalog: self.catalog.clone(),
            clock: system_clock,
        }
    }

    /// `text` as a value of the kind `key` declares (the kind checks its limits when it reads).
    fn value_of(&self, key: &SettingKey, text: &str) -> Result<Value, Coded<SettingCode>> {
        let d = self
            .catalog
            .get(key)
            .ok_or_else(|| bad(key, SettingCode::NotDeclared))?;
        let wrong = || bad(key, SettingCode::WrongType);
        let raw = match d.default {
            Value::Flag(_) => text.parse().map(Raw::Bool).map_err(|_| wrong())?,
            Value::Whole(_) => text.parse().map(Raw::Int).map_err(|_| wrong())?,
            _ => Raw::Str(text.to_owned()),
        };
        d.kind.read(key, SettingLayer::Instance, &raw)
    }

    /// Locks `key` at `text` with `reason`. `Ok(false)`: it was so already.
    ///
    /// # Errors
    /// The codes of `Admin::lock`; `no-right` comes first, before the value is looked at.
    pub(crate) fn lock(
        &self,
        who: &Context,
        key: &SettingKey,
        text: &str,
        reason: &str,
    ) -> Result<bool, Coded<SettingCode>> {
        let admin = self.admin(who);
        if !admin.rights.can_lock(key) {
            return Err(bad(key, SettingCode::NoRight));
        }
        admin.lock(key, &self.value_of(key, text)?, reason)
    }

    /// Lifts the lock of `key` with `reason`. `Ok(false)`: there was none.
    ///
    /// # Errors
    /// The codes of `Admin::unlock`.
    pub(crate) fn unlock(
        &self,
        who: &Context,
        key: &SettingKey,
        reason: &str,
    ) -> Result<bool, Coded<SettingCode>> {
        self.admin(who).unlock(key, reason)
    }

    /// The instance log, oldest first, at most `size` lines. Reads only.
    pub(crate) fn log(&self, size: u32) -> Vec<InstanceLogEntry> {
        self.store.instance_log(None, size)
    }
}
