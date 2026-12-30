//! Why a write of a grid layout record is refused before it reaches the host.
//!
//! Pattern: Value Object - a closed list with a stable kebab word each.

use fs_object_grid_layout::{KeyProblem, LayoutProblem};

/// Why a layout record is refused.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum LayoutRefusal {
    /// The kind id of the program, the frontend or the grid of the key is not as the key asks (see `KeyProblem`: a kind id as written, kebab words for the frontend and the grid).
    BadPlace,
    /// The layout text is longer than the bound.
    TooLong,
    /// The layout text has more entries than a layout keeps.
    TooMany,
    /// The layout text is not a layout: a bad column id, a word that is not known, a width that is no whole number.
    Unreadable,
    /// The layout text names a column twice.
    Twice,
}

impl LayoutRefusal {
    /// The stable word of the refusal.
    #[must_use]
    pub const fn word(self) -> &'static str {
        match self {
            Self::BadPlace => "layout-bad-place",
            Self::TooLong => "layout-too-long",
            Self::TooMany => "layout-too-many",
            Self::Unreadable => "layout-unreadable",
            Self::Twice => "layout-column-twice",
        }
    }
}

impl From<LayoutProblem> for LayoutRefusal {
    fn from(problem: LayoutProblem) -> Self {
        match problem {
            LayoutProblem::TooLong => Self::TooLong,
            LayoutProblem::TooMany => Self::TooMany,
            LayoutProblem::Twice => Self::Twice,
            // the reader names more faults than the record tells apart; any other one is "not a layout"
            _ => Self::Unreadable,
        }
    }
}

impl From<KeyProblem> for LayoutRefusal {
    fn from(_: KeyProblem) -> Self {
        Self::BadPlace
    }
}

impl std::fmt::Display for LayoutRefusal {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.word())
    }
}

impl std::error::Error for LayoutRefusal {}
