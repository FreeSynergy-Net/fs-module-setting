//! The module stays up while it waits for its owner ("me") and is its own door after it (the rows NS1-NS11).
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
