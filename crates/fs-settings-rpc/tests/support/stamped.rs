//! A service whose connections carry a program in their stamp, as the host attests it (`Attested::Program`).
//!
//! Pattern: Decorator over `SettingsCallers` (tests): the same hub per connection, with the seat made through `seat_attested`.
use std::path::Path;
use std::rc::Rc;

use fs_kernel_interfaces::module::ProgramName;
use fs_kernel_settings::{InstanceStore, SettingsStore};
use fs_kernel_way::{Caller, CallerError};
use fs_rpc::{Attested, PerConnection};
use fs_settings_rpc::{SettingsCallers, SettingsService};

use super::{Server, serve_per};

struct Stamped<S: ?Sized, I: ?Sized> {
    inner: SettingsCallers<S, I>,
    program: ProgramName,
}

impl<S, I> PerConnection for Stamped<S, I>
where
    S: SettingsStore + ?Sized + 'static,
    I: InstanceStore + ?Sized + 'static,
{
    fn bootstrap(&mut self, caller: &Caller) -> capnp::capability::Client {
        let seat = self
            .inner
            .ports()
            .seat_attested(caller, None, Some(Attested::Program(self.program.clone())))
            .map(Rc::new);
        self.inner.connect_seat(caller, seat)
    }

    fn refused(&mut self, why: &CallerError) {
        self.inner.refused(why);
    }
}

/// Serves `make()` on `socket`; every connection is stamped as the program `name`.
pub fn serve_stamped<S, I>(
    socket: &Path,
    name: &str,
    make: impl FnOnce() -> SettingsService<S, I> + Send + 'static,
) -> Server
where
    S: SettingsStore + ?Sized + 'static,
    I: InstanceStore + ?Sized + 'static,
{
    let program = ProgramName::of_installed(name).unwrap();
    serve_per(socket, move || Stamped {
        inner: make().callers(),
        program,
    })
}
