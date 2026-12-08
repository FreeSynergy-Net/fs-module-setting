//! The two doors of one connection: the contract `settings` and the form source, on ONE seat.
//!
//! Pattern: Composite of two doors behind `PerConnection` + Factory Method (`Ports::seat`: the seat is made once per
//! connection and given to both). There is no door for a run: no seat of this service ever belongs to one.

use std::rc::Rc;

use capnp::capability::Client;
use fs_rpc::{Caller, CallerError, Guarded, Made, PerConnection, id_usable, with_form_source};
use fs_setting::DbSettingsStore;
use fs_settings_rpc::{SettingsCallers, SettingsCore};

use crate::unowned::Unowned;

/// The built module: what answers on a connection.
pub struct SettingService {
    /// Holds the ONE `Ports` of this service: every seat of both doors comes from it.
    pub(crate) hub: SettingsCallers<DbSettingsStore, DbSettingsStore>,
    /// `None` while the owner is unknown.
    pub(crate) form: Option<Guarded<SettingsCore<DbSettingsStore>>>,
}

impl SettingService {
    /// Does this service serve the records of the form source (it refuses all while the owner is unknown)?
    #[must_use]
    pub fn serves_form(&self) -> bool {
        self.form.is_some()
    }
}

impl PerConnection for SettingService {
    fn bootstrap(&mut self, caller: &Caller) -> Client {
        let seat = id_usable(caller.id())
            .then(|| self.hub.ports().seat(caller, None))
            .flatten()
            .map(Rc::new);
        let hub = self.hub.connect_seat(caller, seat.clone());
        let form = match &self.form {
            Some(form) => form.connect_seat(seat),
            None => capnp_rpc::new_client(Unowned),
        };
        with_form_source(hub, form)
    }

    fn refused(&mut self, why: &CallerError) {
        self.hub.refused(why);
    }
}

impl Made for SettingService {}
