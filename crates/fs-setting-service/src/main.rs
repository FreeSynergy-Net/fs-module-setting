//! The program `fs-setting-service`. All of it is in the library and in the shell of every module service.
//!
//! Pattern: Facade - one call, with the owner source of the module person.

use std::process::ExitCode;
use std::time::Duration;

use fs_kernel_service_shell::{Words, serve};
use fs_person_service::{RetryWindow, installation_owner};
use fs_setting_service::{Layer, Log, SettingModule};

fn main() -> ExitCode {
    let running = std::env::current_exe().unwrap_or_default();
    // Short: clients wait for this socket, and reading needs no owner.
    let owner = installation_owner(&running).within(RetryWindow::new(
        Duration::from_millis(500),
        Duration::from_secs(5),
    ));
    let mut words = Words::from_env();
    let layer = Layer::chosen(&mut words);
    let module = SettingModule::installed(layer, Log::stderr());
    serve(&module, words, &owner, &mut std::io::stderr())
}
