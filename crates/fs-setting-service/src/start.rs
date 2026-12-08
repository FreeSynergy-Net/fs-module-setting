//! What the module tells the shell of every module service about its start; words, owner, socket, signals and exit code are
//! the shell's (`fs_kernel_service_shell::serve`).
//!
//! Pattern: Factory Method (`DoorStart::doors`) - the module builds its own two doors from the shell's start value.

use std::io;
use std::path::PathBuf;

use fs_kernel_service_shell::{About, DeclarationFile, DoorStart, ModuleName, ModuleService};
use fs_rpc::{ServerIdentity, Start};

use crate::doors::SettingService;
use crate::module::SettingModule;

/// The declaration of the module: its commands, and that it starts without an owner (then nothing changes).
pub(crate) const DECLARATION: &str = include_str!("../data/commands.json");

impl ModuleService for SettingModule {
    fn module(&self) -> ModuleName {
        ModuleName::new(self.layer.socket_program())
    }

    fn identity(&self) -> ServerIdentity {
        ServerIdentity::new(self.layer.socket_program(), env!("CARGO_PKG_VERSION"))
    }

    fn about(&self) -> About {
        About(
            "Serves the contract settings and the form of the settings; --instance-layer: the instance's. \
             Without the person \"me\" of the module person nobody writes.",
        )
    }

    fn default_data(&self) -> Option<PathBuf> {
        self.layer.data_dir().ok()
    }
}

impl DoorStart for SettingModule {
    type Doors = SettingService;

    fn declaration(&self) -> DeclarationFile {
        DeclarationFile(DECLARATION)
    }

    async fn doors(&self, start: &Start) -> io::Result<SettingService> {
        self.build(start).await
    }
}
