//! The names behind `enum-from` of a declaration file: what is installed on this machine.
//!
//! Pattern: Strategy (`ChoiceSource`): a source is a row of data naming the owner kind whose installed root holds its
//! names and the way to list them. A source without such a row part offers only the default of the file. Every name is
//! read below a root of the packages, and everything read must be the system's (`fs-trusted-path`).

use std::path::{Path, PathBuf};

use fs_settings::{ChoiceSource, OwnerKind, ProgramName};
use fs_trusted_path::SystemPlaces;

/// The names found in one root.
type Names = fn(&Installed<'_>, &Path) -> Vec<String>;

/// `enum-from` and where its installed names are.
const SOURCES: &[(&str, Option<(OwnerKind, Names)>)] = &[
    ("resource:theme", Some((OwnerKind::Theme, folders))),
    ("resource:motion", Some((OwnerKind::Motion, folders))),
    ("resource:sound", Some((OwnerKind::SoundTheme, folders))),
    ("resource:icon-set", None),
    ("resource:font", None),
    // A frontend is an installed manifest; the views a program's own files describe are no frontends and are never read.
    ("installed:frontend", Some((OwnerKind::Frontend, frontends))),
];

/// The end of the file name of a frontend manifest (AppStream); what stands before it is the frontend's id.
const MANIFEST: &str = ".metainfo.xml";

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
}

/// One name per folder: themes, motion, sounds.
fn folders(at: &Installed<'_>, root: &Path) -> Vec<String> {
    at.entries(root).into_iter().map(|(name, _)| name).collect()
}

/// `<root>/<program>/<id>.metainfo.xml`: one name per manifest.
fn frontends(at: &Installed<'_>, root: &Path) -> Vec<String> {
    at.entries(root)
        .into_iter()
        .flat_map(|(_, program)| at.entries(&program))
        .filter_map(|(file, _)| file.strip_suffix(MANIFEST).map(str::to_owned))
        .collect()
}

impl ChoiceSource for Installed<'_> {
    fn choices(&self, from: &str) -> Option<Vec<String>> {
        let (_, how) = SOURCES.iter().find(|(source, _)| *source == from)?;
        let mut names: Vec<String> = how
            .iter()
            .flat_map(|(kind, list)| {
                self.roots
                    .iter()
                    .filter(move |(k, _)| k == kind)
                    .flat_map(|(_, root)| list(self, root))
            })
            // The same form as a folder name of ours; anything else is no resource.
            .filter(|n| ProgramName::new(n).is_ok())
            .collect();
        names.sort();
        names.dedup();
        Some(names)
    }
}
