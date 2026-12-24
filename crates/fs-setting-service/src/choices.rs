//! The names behind `enum-from` of a declaration file: what is installed on this machine.
//!
//! Pattern: Strategy (`ChoiceSource`) over a table of data: a source is one row, its name and how it is listed. A new
//! source is a new row. Every installed name is read below a root of the packages, and everything read must be the
//! system's (`fs-trusted-path`).

use std::path::{Path, PathBuf};

use fs_kernel_settings::{ChoiceSource, OwnerKind, ProgramName, ShellSettings};
use fs_kernel_trusted_path::SystemPlaces;

/// How the names of one source are listed.
type Listed = fn(&Installed<'_>) -> Vec<String>;

/// `enum-from` and its names.
const SOURCES: &[(&str, Listed)] = &[
    ("resource:theme", |at| at.folders(OwnerKind::Theme)),
    ("installed:style", |at| at.folders(OwnerKind::Theme)),
    ("resource:motion", |at| at.folders(OwnerKind::Motion)),
    ("resource:sound", |at| at.folders(OwnerKind::SoundTheme)),
    // No installed place yet: only the default of the file.
    ("resource:icon-set", |_| Vec::new()),
    ("resource:font", |_| Vec::new()),
    // A frontend is an installed manifest; the views a program's own files describe are no frontends and are never read.
    ("installed:frontend", |at| at.manifests()),
    // The list of the words, from its owner.
    ("words:week-start", |_| shell_words("words:week-start")),
];

/// The end of the file name of a frontend manifest (`AppStream`); what stands before it is the frontend's id.
const MANIFEST: &str = ".metainfo.xml";

/// A list `fs-settings` knows itself, asked from it and never copied.
fn shell_words(from: &str) -> Vec<String> {
    let none = String::new;
    ShellSettings::new(Vec::new(), none(), Vec::new(), none())
        .choices(from)
        .unwrap_or_default()
}

/// The installed resources below the roots of the packages.
pub(crate) struct Installed<'a> {
    pub(crate) roots: &'a [(OwnerKind, PathBuf)],
    pub(crate) places: &'a SystemPlaces,
}

impl Installed<'_> {
    /// The entries of `dir` that are the system's, by file name.
    fn entries(&self, dir: &Path) -> Vec<(String, PathBuf)> {
        std::fs::read_dir(dir)
            .into_iter()
            .flatten()
            .filter_map(Result::ok)
            .filter(|e| self.places.check(&e.path()).is_ok())
            .filter_map(|e| Some((e.file_name().into_string().ok()?, e.path())))
            .collect()
    }

    /// The entries of every root of `kind`.
    fn below(&self, kind: OwnerKind) -> impl Iterator<Item = (String, PathBuf)> {
        self.roots
            .iter()
            .filter(move |(k, _)| *k == kind)
            .flat_map(|(_, root)| self.entries(root))
    }

    /// One name per folder: themes, motion, sounds.
    fn folders(&self, kind: OwnerKind) -> Vec<String> {
        self.below(kind).map(|(name, _)| name).collect()
    }

    /// `<frontends>/<program>/<id>.metainfo.xml`: one name per manifest.
    fn manifests(&self) -> Vec<String> {
        self.below(OwnerKind::Frontend)
            .flat_map(|(_, program)| self.entries(&program))
            .filter_map(|(file, _)| file.strip_suffix(MANIFEST).map(str::to_owned))
            .collect()
    }
}

impl ChoiceSource for Installed<'_> {
    fn choices(&self, from: &str) -> Option<Vec<String>> {
        let (_, listed) = SOURCES.iter().find(|(source, _)| *source == from)?;
        let mut names = listed(self);
        // The same form as a folder name of ours; anything else is no resource.
        names.retain(|n| ProgramName::new(n).is_ok());
        names.sort();
        names.dedup();
        Some(names)
    }
}
