//! The program `fs-setting-service`. All of it is in the library.
//!
//! Pattern: Facade - one call, with the owner source of the module person.

use std::time::Duration;

use fs_person_service::{RetryWindow, installation_owner};
use fs_setting_service::{Log, SettingModule, Words};

fn main() {
    let running = std::env::current_exe().unwrap_or_default();
    // Short: clients wait for this socket, and reading needs no owner.
    let owner = installation_owner(&running).within(RetryWindow::new(
        Duration::from_millis(500),
        Duration::from_secs(5),
    ));
    let words = Words::new(std::env::args_os().skip(1));
    let module = SettingModule::installed(words.layer(), Log::stderr());
    std::process::exit(module.serve(words, &owner));
}
