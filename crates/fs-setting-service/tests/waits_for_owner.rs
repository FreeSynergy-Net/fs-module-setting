//! The module stays up while it waits for its owner ("me") and is its own door after it (the rows NS1-NS11).
//!
//! NOTE: the program `fs-setting-service` does NOT start this way since 0.12.1: its owner is optional, so `main.rs` serves with `serve`
//! (the nine framework keys are listed read only without "me"; `the_program_starts_with_the_start_that_reads_without_an_owner` pins it).
//! These rows keep the late start of the SHELL working for the module's own start type; a shell start that serves read only while it waits
//! and opens live is a card of `fs-kernel-service-shell`.
//!
//! Pattern: Template Method (`fs_kernel_service_shell::kit::late_rows` runs the rows against the module's real start).
#![cfg(unix)]

use fs_kernel_service_shell::kit::{OwnHello, late_rows};
use fs_setting_service::{Declarations, Layer, Log, SettingModule};

#[test]
fn the_module_waits_for_its_owner_and_opens_after_it() {
    late_rows(
        SettingModule::new(Layer::PERSON, Declarations::new(), Log::stderr()),
        &["fields-in-groups@1.0.0", "rows@1.0.0"],
        &["value.set", "value.reset"],
        OwnHello {
            level: fs_settings_rpc::MODULE_LEVEL,
            provider: "settings",
        },
    );
}
