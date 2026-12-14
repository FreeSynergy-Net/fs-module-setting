//! The program `fs-setting-service`. All of it is in the library and in the shell of every module service.
//!
//! Pattern: Facade - one call, with the owner source of the module person. The service stays up while it waits for its owner.

use std::process::ExitCode;

use fs_kernel_service_shell::{Words, serve_late};
use fs_person_service::installation_source;
use fs_setting_service::{Layer, Log, SettingModule};

fn main() -> ExitCode {
    let running = std::env::current_exe().unwrap_or_default();
    let mut words = Words::from_env();
    let layer = Layer::chosen(&mut words);
    let module = SettingModule::installed(layer, Log::stderr());
    serve_late(
        module,
        words,
        installation_source(&running),
        std::io::stderr(),
    )
}
