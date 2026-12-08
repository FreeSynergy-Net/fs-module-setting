//! The first source: what the installed program packages ship.
//!
//! Pattern: Adapter (the installed packages onto the [`Declared`] strategy; the file is read by the ONE reader of declaration
//! files, `CatalogFile` of `fs-settings`).
//!
//! The installed file is `<programs>/<name>/catalog/settings.toml` ([`CatalogPlace::FILE`]). Only the folder of the program asked
//! for is read, so no package is ever asked about another. The programs folder and everything read below it must be the system's
//! (`fs-trusted-path`): what a user can write declares nothing.

use std::io::{ErrorKind, Read};
use std::path::{Path, PathBuf};

use fs_kernel_registry::Keyed;
use fs_settings::{
    Catalog, CatalogFile, CatalogPlace, Coded, Owner, OwnerKind, ProgramName, SettingCode, keys,
};
use fs_trusted_path::SystemPlaces;

use crate::declared::{Declared, Refusal};
use crate::open::{self, NotOpened};

/// The largest declaration file that is read.
pub const MAX_FILE_BYTES: u64 = 64 * 1024;

/// The declarations the installed packages ship. Key: `packages`.
#[derive(Clone, Debug)]
pub struct Packages {
    programs: PathBuf,
    places: SystemPlaces,
}

impl Packages {
    /// The packages whose folders lie in `programs`, a folder of the system.
    ///
    /// # Errors
    /// `file-unreadable` (`file`, `kind` = the border of `fs-trusted-path`: `outside-system`, `wrong-owner`, `writable`,
    /// `symlink`, `unreadable` also for a folder that is not there, ...) for any other folder.
    pub fn new(programs: impl Into<PathBuf>) -> Result<Self, Refusal> {
        Self::within(SystemPlaces::standard(), programs)
    }

    /// [`Packages::new`] with the places that count as the system's. Other ones than [`SystemPlaces::standard`] can only be
    /// built by tests (feature `test-support` of `fs-trusted-path`).
    ///
    /// # Errors
    /// As [`Packages::new`].
    pub fn within(places: SystemPlaces, programs: impl Into<PathBuf>) -> Result<Self, Refusal> {
        let programs = programs.into();
        system(&places, &programs)?;
        Ok(Self { programs, places })
    }

    /// The installed packages of this machine (the root `fs-settings` names for programs).
    ///
    /// # Errors
    /// As [`Packages::new`].
    pub fn installed() -> Result<Self, Refusal> {
        Self::new(CatalogPlace::of(OwnerKind::Program).root())
    }

    /// The text of the file of `program`; `None` when there is none.
    fn text(&self, program: &ProgramName) -> Result<Option<String>, Refusal> {
        let parts: Vec<&str> = std::iter::once(program.as_str())
            .chain(CatalogPlace::FILE.split('/'))
            .collect();
        let mut path = self.programs.clone();
        path.extend(&parts);
        let file = match open::regular_file(&self.programs, &parts) {
            Ok(file) => file,
            Err(NotOpened::Missing) => return Ok(None),
            Err(NotOpened::NotRegular) => {
                return Err(Coded::new(SettingCode::NotRegular).with_text(keys::FILE, shown(&path)));
            }
            Err(NotOpened::Failed(kind)) => return Err(failed(&path, kind)),
        };
        // Owner and rights of every step: whoever could swap a step after the open is not the system, and is refused here.
        system(&self.places, &path)?;
        let mut text = String::new();
        file.take(MAX_FILE_BYTES + 1)
            .read_to_string(&mut text)
            .map_err(|e| failed(&path, e.kind()))?;
        if text.len() as u64 > MAX_FILE_BYTES {
            return Err(Coded::new(SettingCode::FileTooLarge).with_text(keys::FILE, shown(&path)));
        }
        Ok(Some(text))
    }
}

impl Keyed for Packages {
    fn key(&self) -> &'static str {
        "packages"
    }
}

impl Declared for Packages {
    /// The folders of the programs folder that have a program's name.
    fn programs(&self) -> Result<Vec<ProgramName>, Refusal> {
        let found =
            std::fs::read_dir(&self.programs).map_err(|e| failed(&self.programs, e.kind()))?;
        Ok(found
            .filter_map(Result::ok)
            .filter_map(|entry| ProgramName::new(entry.file_name().to_str()?).ok())
            .collect())
    }

    fn declared(&self, program: &ProgramName) -> Result<Catalog, Refusal> {
        let Some(text) = self.text(program)? else {
            return Ok(Catalog::new());
        };
        let file = format!("{}/{}", program.as_str(), CatalogPlace::FILE);
        let read = CatalogFile::parse(&text, &file)?;
        if !read.owned_by(&Owner::new(OwnerKind::Program, program.as_str())?) {
            return Err(Coded::new(SettingCode::CatalogInvalid)
                .with_text(keys::FILE, file)
                .with_text(keys::CAUSE, "owner"));
        }
        CatalogFile::gather(&[&read])
    }
}

fn system(places: &SystemPlaces, path: &Path) -> Result<(), Refusal> {
    places
        .check(path)
        .map_err(|why| unreadable(path, why.to_string()))
}

fn shown(path: &Path) -> String {
    path.display().to_string()
}

fn failed(path: &Path, kind: ErrorKind) -> Refusal {
    let kind = match kind {
        ErrorKind::PermissionDenied => "permission-denied",
        _ => "other",
    };
    unreadable(path, kind.to_owned())
}

fn unreadable(path: &Path, kind: String) -> Refusal {
    Coded::new(SettingCode::FileUnreadable)
        .with_text(keys::FILE, shown(path))
        .with_text(keys::KIND, kind)
}
