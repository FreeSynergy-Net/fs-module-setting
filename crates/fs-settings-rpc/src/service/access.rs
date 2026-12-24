//! `Access`: what one `Store` capability may touch (the scope check of the program a connection stands for).
//!
//! Pattern: Guard (value object with the scope rules); one responsibility, split from `store.rs`.

use fs_kernel_settings::{Scope, SettingCode, keys};

use crate::Coded;

/// What a `Store` capability may touch.
#[derive(Clone, Debug)]
pub(crate) enum Access {
    /// `open()`: the program of the stamp, `general` and `program(<this one>)`.
    Own(fs_kernel_settings::ProgramName),
    /// `open()` on a connection whose stamp names no program (`Context::program` is `None`): never "any program", so only the
    /// `general` scope is read and every write is refused.
    NoProgram,
    /// `manage()`: every scope.
    All,
}

impl Access {
    fn allows(&self, scope: &Scope) -> bool {
        match (self, scope) {
            (Self::All, _) | (_, Scope::General) => true,
            (Self::Own(me), Scope::Program(p)) => me == p,
            (Self::NoProgram, Scope::Program(_)) => false,
        }
    }

    /// As [`Self::refuse`] for a write: a connection without a program writes nothing, not even `general`.
    pub(crate) fn refuse_write(&self, scope: &Scope) -> Result<(), Coded<SettingCode>> {
        if matches!(self, Self::NoProgram) {
            Err(not_own())
        } else {
            self.refuse(scope)
        }
    }

    /// `write-failed{kind=not-own}`.
    pub(crate) fn refuse(&self, scope: &Scope) -> Result<(), Coded<SettingCode>> {
        if self.allows(scope) {
            Ok(())
        } else {
            Err(not_own())
        }
    }
}

fn not_own() -> Coded<SettingCode> {
    Coded::new(SettingCode::WriteFailed).with_text(keys::KIND, "not-own")
}
