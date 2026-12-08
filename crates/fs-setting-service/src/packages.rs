//! The first source: what the installed program packages ship.
//!
//! Pattern: Adapter (the installed JSON file onto the ONE reader of declaration files, `CatalogFile` of `fs-settings`; no second
//! format and no second set of rules).
//!
//! The installed file is `<programs>/<name>/catalog/settings.json`, generated from the written TOML: the same fields. Only the
//! folder of the program asked for is read, so no package is ever asked about another. A link or anything that is no regular
//! file on the way below the programs folder is refused.

use std::fs;
use std::io::{ErrorKind, Read};
use std::path::{Path, PathBuf};

use fs_kernel_registry::Keyed;
use fs_settings::{
    Catalog, CatalogFile, CatalogPlace, Coded, Owner, OwnerKind, ProgramName, SettingCode, keys,
};

use crate::declared::{Declared, Refusal};

/// The declaration file inside a program's folder.
pub const INSTALLED_FILE: &str = "catalog/settings.json";

/// The largest declaration file that is read.
pub const MAX_FILE_BYTES: u64 = 64 * 1024;

/// The declarations the installed packages ship. Key: `packages`.
#[derive(Clone, Debug)]
pub struct Packages {
    programs: PathBuf,
}

impl Packages {
    /// The packages whose folders lie in `programs`. The caller is the composition root of the service: never a folder a run or
    /// another user can write.
    #[must_use]
    pub fn new(programs: impl Into<PathBuf>) -> Self {
        Self {
            programs: programs.into(),
        }
    }

    /// The installed packages of this machine (the root `fs-settings` names for programs).
    #[must_use]
    pub fn installed() -> Self {
        Self::new(CatalogPlace::of(OwnerKind::Program).root())
    }

    /// The text of the file of `program`; `None` when there is none.
    fn text(&self, program: &ProgramName) -> Result<Option<String>, Refusal> {
        let mut path = self.programs.clone();
        let below: Vec<&str> = std::iter::once(program.as_str())
            .chain(INSTALLED_FILE.split('/'))
            .collect();
        for (at, part) in below.iter().enumerate() {
            path.push(part);
            let meta = match fs::symlink_metadata(&path) {
                Ok(meta) => meta,
                Err(e) if e.kind() == ErrorKind::NotFound => return Ok(None),
                Err(e) => return Err(unreadable(&path, e.kind())),
            };
            let expected = if at + 1 < below.len() {
                meta.is_dir()
            } else {
                meta.is_file()
            };
            if !expected {
                return Err(Coded::new(SettingCode::NotRegular).with_text(keys::FILE, shown(&path)));
            }
        }
        let mut text = String::new();
        fs::File::open(&path)
            .and_then(|f| f.take(MAX_FILE_BYTES + 1).read_to_string(&mut text))
            .map_err(|e| unreadable(&path, e.kind()))?;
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
    fn declared(&self, program: &ProgramName) -> Result<Catalog, Refusal> {
        let Some(text) = self.text(program)? else {
            return Ok(Catalog::new());
        };
        let file = format!("{}/{INSTALLED_FILE}", program.as_str());
        let bad = |cause: &str| {
            Coded::new(SettingCode::CatalogInvalid)
                .with_text(keys::FILE, file.as_str())
                .with_text(keys::CAUSE, cause)
        };
        // A `toml::Table` takes no `null` and no member twice.
        let table: toml::Table = serde_json::from_str(&text).map_err(|_| bad("json"))?;
        let toml = toml::to_string(&table).map_err(|_| bad("json"))?;
        let read = CatalogFile::parse(&toml, &file)?;
        if !read.owned_by(&Owner::new(OwnerKind::Program, program.as_str())?) {
            return Err(bad("owner"));
        }
        CatalogFile::gather(&[&read])
    }
}

fn shown(path: &Path) -> String {
    path.display().to_string()
}

fn unreadable(path: &Path, kind: ErrorKind) -> Refusal {
    let kind = match kind {
        ErrorKind::PermissionDenied => "permission-denied",
        _ => "other",
    };
    Coded::new(SettingCode::FileUnreadable)
        .with_text(keys::FILE, shown(path))
        .with_text(keys::KIND, kind)
}
