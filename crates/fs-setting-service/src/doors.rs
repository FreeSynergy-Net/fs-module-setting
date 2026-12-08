//! The two doors of one connection: the contract `settings` and the form source, on ONE seat.
//!
//! Pattern: Composite of two doors behind `PerConnection` + Factory Method (`Ports::seat`: the seat is made once per
//! connection and given to both). There is no door for a run: no seat of this service ever belongs to one.

use std::rc::Rc;

use capnp::capability::Client;
use fs_rpc::{
    Caller, CallerError, Guarded, Made, PerConnection, Ports, id_usable, with_form_source,
};
use fs_setting::DbSettingsStore;
use fs_settings_rpc::{SettingsCallers, SettingsCore};

/// The built module: what answers on a connection.
pub struct SettingService {
    pub(crate) seats: Ports,
    pub(crate) hub: SettingsCallers<DbSettingsStore, DbSettingsStore>,
    /// `None` while the owner is unknown.
    pub(crate) form: Option<Guarded<SettingsCore<DbSettingsStore>>>,
}

impl SettingService {
    /// Does this service answer the form source?
    #[must_use]
    pub fn serves_form(&self) -> bool {
        self.form.is_some()
    }
}

impl PerConnection for SettingService {
    fn bootstrap(&mut self, caller: &Caller) -> Client {
        let seat = id_usable(caller.id())
            .then(|| self.seats.seat(caller, None))
            .flatten()
            .map(Rc::new);
        let hub = self.hub.connect_seat(caller, seat.clone());
        match &self.form {
            Some(form) => with_form_source(hub, form.connect_seat(seat)),
            None => hub,
        }
    }

    fn refused(&mut self, why: &CallerError) {
        self.hub.refused(why);
    }
}

impl Made for SettingService {}
