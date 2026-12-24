//! The program `fs-setting-service`. All of it is in the library and in the shell of every module service.
//!
//! Pattern: Facade - one call, with the owner source of the module person. The module declares its owner as OPTIONAL: without "me" it
//! still lists the standard keys and every other key with its default (read only; every change is refused with `owner-unknown`), so the
//! window of the settings program is never empty just because the first start of the person has not happened. It is NOT started with
//! `serve_late`, whose empty door would answer every read with `not-set-up-yet` (the empty window of 24.12.2026); the owner is read at
//! every start of the service.

use std::process::ExitCode;

use fs_kernel_service_shell::{Words, serve};
use fs_person_service::installation_source;
use fs_setting_service::{Layer, Log, SettingModule};

fn main() -> ExitCode {
    let running = std::env::current_exe().unwrap_or_default();
    let mut words = Words::from_env();
    let layer = Layer::chosen(&mut words);
    let module = SettingModule::installed(layer, Log::stderr());
    serve(
        &module,
        words,
        &installation_source(&running),
        &mut std::io::stderr(),
    )
}
