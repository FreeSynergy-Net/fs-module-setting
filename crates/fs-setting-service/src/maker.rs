//! The maker of the settings module for a program that links it in.
//!
//! Pattern: Abstract Factory (`fs_rpc::Maker`, key = provider id) over the one `SettingModule::build`. It needs `person`:
//! the owner of the start value comes from there; without one nobody writes.

use std::io;
use std::pin::Pin;

use fs_kernel_registry::Keyed;
use fs_rpc::{CatalogFile, Made, Maker, Start};

use crate::layer::Layer;
use crate::log::Log;
use crate::module::SettingModule;

const CATALOG: &[CatalogFile] = &[
    CatalogFile::new("commands.json", crate::parts::COMMANDS.as_bytes()),
    CatalogFile::new("forms.json", crate::parts::FORMS.as_bytes()),
];

/// The maker of the module `settings` (the person's layer).
#[derive(Clone, Copy, Debug, Default)]
pub struct SettingMaker;

/// The entry point every linked module has at its lib root: what a generated program lists.
#[must_use]
pub fn maker() -> Box<dyn Maker> {
    Box::new(SettingMaker)
}

impl Keyed for SettingMaker {
    fn key(&self) -> &'static str {
        "settings"
    }
}

impl Maker for SettingMaker {
    fn needs(&self) -> &[&str] {
        &["person"]
    }

    fn catalog(&self) -> &'static [CatalogFile] {
        CATALOG
    }

    fn make(&self, start: Start) -> Pin<Box<dyn Future<Output = io::Result<Box<dyn Made>>> + '_>> {
        Box::pin(async move {
            let module = SettingModule::installed(Layer::PERSON, Log::stderr());
            let made: Box<dyn Made> = Box::new(module.build(&start).await?);
            Ok(made)
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The catalog file a program carries declares exactly the commands of the form door.
    #[test]
    fn the_packed_commands_are_those_of_the_form_door() {
        let text = std::str::from_utf8(CATALOG[0].bytes).unwrap();
        let commands = fs_module::read_commands(text, |_| fs_module::CommandKind::Record).unwrap();
        let declared = fs_module::declaration(&commands).unwrap();
        assert_eq!(
            declared.keys().collect::<Vec<_>>(),
            [
                "value.lock",
                "value.log",
                fs_settings_rpc::RESET,
                fs_settings_rpc::SET,
                "value.unlock"
            ]
        );
    }
}
