//! The two doors of one connection: the contract `settings` and the form source, on ONE seat.
//!
//! Pattern: Composite of two doors behind `PerConnection` + Factory Method (`Ports::seat`: the seat is made once per
//! connection and given to both). There is no door for a run: no seat of this service ever belongs to one.

use std::rc::Rc;

use capnp::capability::Client;
use fs_kernel_way::{Caller, CallerError};
use fs_rpc::handled::Handled;
use fs_rpc::{Guarded, Made, PerConnection, id_usable, with_form_source};
use fs_setting::DbSettingsStore;
use fs_settings_rpc::SettingsCallers;

use crate::parts::SettingParts;

/// The built module: what answers on a connection.
pub struct SettingService {
    /// Holds the ONE `Ports` that makes every seat of both doors.
    pub(crate) hub: SettingsCallers<DbSettingsStore, DbSettingsStore>,
    pub(crate) form: Guarded<Handled<SettingParts>>,
}

impl PerConnection for SettingService {
    fn bootstrap(&mut self, caller: &Caller) -> Client {
        let seat = id_usable(caller.id())
            .then(|| self.hub.ports().seat(caller, None))
            .flatten()
            .map(Rc::new);
        let hub = self.hub.connect_seat(caller, seat.clone());
        with_form_source(hub, self.form.connect_seat(seat))
    }

    fn refused(&mut self, why: &CallerError) {
        self.hub.refused(why);
    }
}

impl Made for SettingService {}
