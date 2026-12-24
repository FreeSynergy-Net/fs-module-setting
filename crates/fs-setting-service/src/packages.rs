//! The first source: what the installed program packages ship.
//!
//! Pattern: Adapter (the installed packages onto the [`Declared`] strategy; the file is read by the ONE reader of declaration
//! files, `CatalogFile` of `fs-settings`).
//!
//! The installed file is `<root of the kind>/<name>/catalog/settings.toml` ([`CatalogPlace::FILE`]; the framework has one
//! file in its root). Only the folder of the owner asked
//! for is read, so no package is ever asked about another. Every root and everything read below it must be the system's
//! (`fs-trusted-path`): what a user can write declares nothing.

use std::io::{ErrorKind, Read};
use std::path::{Path, PathBuf};

use fs_kernel_registry::Keyed;
use fs_kernel_settings::{
    Catalog, CatalogFile, CatalogPlace, Coded, Owner, OwnerKind, ProgramName, SettingCode, keys,
};
use fs_kernel_trusted_path::SystemPlaces;

use crate::choices::Installed;
use crate::declared::{Declared, Refusal, own_prefix};
use crate::log::Log;
use crate::open::{self, NotOpened};

/// The largest declaration file that is read.
pub const MAX_FILE_BYTES: u64 = 64 * 1024;

/// The declarations the installed packages ship, one folder per kind of owner. Key: `packages`.
#[derive(Clone, Debug)]
pub struct Packages {
    roots: Vec<(OwnerKind, PathBuf)>,
    places: SystemPlaces,
    log: Log,
}

impl Packages {
    /// The program packages whose folders lie in `programs`, a folder of the system.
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
        let roots = Vec::new();
        Self {
            roots,
            places,
            log: Log::to(|_| {}),
        }
        .with_root(OwnerKind::Program, programs)
    }

    /// Also the packages of `kind` in `root`, a folder of the system.
    ///
    /// # Errors
    /// As [`Packages::new`].
    pub fn with_root(mut self, kind: OwnerKind, root: impl Into<PathBuf>) -> Result<Self, Refusal> {
        let root = root.into();
        system(&self.places, &root)?;
        self.roots.push((kind, root));
        Ok(self)
    }

    /// The installed packages of this machine, every kind of owner (the roots `fs-settings` names). A root that is not
    /// there has no packages; a root that is refused is noted and left out.
    #[must_use]
    pub fn installed(log: &Log) -> Self {
        let places = SystemPlaces::standard();
        let mut roots = Vec::new();
        for kind in OwnerKind::all() {
            let root = PathBuf::from(CatalogPlace::of(kind).root());
            if root.symlink_metadata().is_err() {
                continue;
            }
            match system(&places, &root) {
                Ok(()) => roots.push((kind, root)),
                Err(why) => log.refusal(&why),
            }
        }
        Self {
            roots,
            places,
            log: log.clone(),
        }
    }

    /// Notes a refused root or file in `log` (by default nowhere): the owners of the other ones are still served.
    #[must_use]
    pub fn with_log(mut self, log: &Log) -> Self {
        self.log = log.clone();
        self
    }

    /// The declaration file in `folder` below `root` (empty: in `root` itself); `None` when there is none.
    fn read(&self, root: &Path, folder: Option<&str>) -> Result<Option<CatalogFile>, Refusal> {
        let parts: Vec<&str> = folder
            .into_iter()
            .chain(CatalogPlace::FILE.split('/'))
            .collect();
        let mut path = root.to_path_buf();
        path.extend(&parts);
        let file = match open::regular_file(root, &parts) {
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
        CatalogFile::parse(&text, &parts.join("/"))?
            .fill(&Installed {
                roots: &self.roots,
                places: &self.places,
            })
            .map(Some)
    }

    /// The owners below one root. The framework is ONE file with an owner per area; every other kind has a folder per
    /// owner.
    fn below(&self, kind: OwnerKind, root: &Path) -> Result<Vec<Owner>, Refusal> {
        if kind == OwnerKind::Framework {
            let Some(read) = self.read(root, None)? else {
                return Ok(Vec::new());
            };
            if read.owners().iter().any(|o| o.kind() != kind) {
                return Err(foreign(read.file()));
            }
            return Ok(read.owners().to_vec());
        }
        let found = std::fs::read_dir(root).map_err(|e| failed(root, e.kind()))?;
        Ok(found
            .filter_map(Result::ok)
            .filter_map(|e| owner_of(kind, e.file_name().to_str()?))
            .collect())
    }
}

/// The owner a folder name stands for; a program's name is kept in its short form.
fn owner_of(kind: OwnerKind, folder: &str) -> Option<Owner> {
    if kind == OwnerKind::Program {
        let program = ProgramName::new(folder).ok()?;
        return Owner::new(kind, program.as_str()).ok();
    }
    Owner::new(kind, folder).ok()
}

fn foreign(file: &str) -> Refusal {
    Coded::new(SettingCode::CatalogInvalid)
        .with_text(keys::FILE, file)
        .with_text(keys::CAUSE, "owner")
}

impl Keyed for Packages {
    fn key(&self) -> &'static str {
        "packages"
    }
}

impl Declared for Packages {
    fn owners(&self) -> Result<Vec<Owner>, Refusal> {
        let mut all = Vec::new();
        for (kind, root) in &self.roots {
            // One refused root or file leaves out only that source; the owners of the others stay.
            match self.below(*kind, root) {
                Ok(found) => all.extend(found),
                Err(why) => self.log.refusal(&why),
            }
        }
        Ok(all)
    }

    fn declared(&self, owner: &Owner) -> Result<Catalog, Refusal> {
        let Some((kind, root)) = self.roots.iter().find(|(k, _)| *k == owner.kind()) else {
            return Ok(Catalog::new());
        };
        let framework = *kind == OwnerKind::Framework;
        let Some(read) = self.read(root, (!framework).then(|| owner.name()))? else {
            return Ok(Catalog::new());
        };
        let fits = if framework {
            read.owners().iter().all(|o| o.kind() == *kind)
        } else {
            read.owned_by(owner)
        };
        if !fits {
            return Err(foreign(read.file()));
        }
        let own = own_prefix(owner);
        let mut mine = Catalog::new();
        for d in CatalogFile::gather(&[&read])?.iter() {
            if d.key.as_str().starts_with(&own) {
                mine.add(d.clone())?;
            }
        }
        Ok(mine)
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
