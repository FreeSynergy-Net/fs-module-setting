//! The names behind `enum-from` of a declaration file.
//!
//! Pattern: Strategy (`ChoiceSource`): a resource kind is a row of data naming the owner kind whose installed folders are
//! its names. A kind without such a root offers only the default of the file.

use fs_settings::{CatalogPlace, ChoiceSource, OwnerKind, ProgramName};

/// `resource:<word>` and where its installed names are.
const RESOURCES: &[(&str, Option<OwnerKind>)] = &[
    ("theme", Some(OwnerKind::Theme)),
    ("motion", Some(OwnerKind::Motion)),
    ("sound", Some(OwnerKind::SoundTheme)),
    ("icon-set", None),
    ("font", None),
];

/// The installed resources of this machine.
pub(crate) struct Installed;

impl ChoiceSource for Installed {
    fn choices(&self, from: &str) -> Option<Vec<String>> {
        let word = from.strip_prefix("resource:")?;
        let (_, root) = RESOURCES.iter().find(|(w, _)| *w == word)?;
        let mut names: Vec<String> = root
            .and_then(|kind| std::fs::read_dir(CatalogPlace::of(kind).root()).ok())
            .into_iter()
            .flatten()
            .filter_map(Result::ok)
            .filter_map(|e| e.file_name().into_string().ok())
            // The same form as a folder name of ours; anything else is no resource.
            .filter(|n| ProgramName::new(n).is_ok())
            .collect();
        names.sort();
        Some(names)
    }
}
