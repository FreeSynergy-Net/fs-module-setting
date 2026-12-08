//! Which database a service keeps: the person's, or the instance's.
//!
//! Pattern: Value Object - the two layers are data, no code branches on their kind.

use std::io;
use std::path::PathBuf;

use fs_setting::{DbPlace, resolve};

/// One layer of settings a service serves.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Layer {
    socket: &'static str,
    instance: bool,
}

impl Layer {
    /// The person's settings: socket `settings`, no admin calls.
    pub const PERSON: Self = Self {
        socket: "settings",
        instance: false,
    };
    /// The instance's defaults and locks: socket `settings-instance`, with admin calls.
    pub const INSTANCE: Self = Self {
        socket: "settings-instance",
        instance: true,
    };

    /// The name of the socket (and of `Control.version`'s program).
    #[must_use]
    pub const fn socket_program(self) -> &'static str {
        self.socket
    }

    /// Is this the instance database (instance tables and admin calls)?
    #[must_use]
    pub const fn is_instance(self) -> bool {
        self.instance
    }

    /// The data folder by convention.
    ///
    /// # Errors
    /// The system names no place for it.
    pub fn data_dir(self) -> io::Result<PathBuf> {
        let file = resolve(&DbPlace::Convention {
            instance: self.instance,
        });
        file.ok()
            .and_then(|f| f.parent().map(PathBuf::from))
            .ok_or_else(|| io::Error::new(io::ErrorKind::NotFound, "no folder for the data"))
    }
}
