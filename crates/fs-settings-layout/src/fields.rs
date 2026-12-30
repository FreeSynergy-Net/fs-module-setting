//! The columns a write of the module gives the host, and the read that never trusts the stored text.
//!
//! Pattern: Specification (the check of the text is `GridLayout::parse`, once) + Facade over the host words: create gives the place and the checked
//! text, update gives the layout only (the place is fixed at the create), the reader parses again.

use fs_object_grid_layout::{GridKey, GridLayout, LayoutProblem};

use crate::LayoutRefusal;

fn checked(text: &str) -> Result<GridLayout, LayoutRefusal> {
    GridLayout::parse(text).map_err(|problem: LayoutProblem| problem.into())
}

/// The columns the create word gives the host: the kind id of the program as written (`kind`), the frontend, the grid, the key and the layout text as the checked layout writes it (one spelling).
///
/// # Errors
/// A [`LayoutRefusal`] for a place that is no kebab word or a text that is no layout; nothing is made.
pub fn create_fields(
    kind: &str,
    frontend: &str,
    grid: &str,
    layout: &str,
) -> Result<Vec<(String, String)>, LayoutRefusal> {
    let key = GridKey::new(kind, frontend, grid)?;
    let text = checked(layout)?.to_text();
    Ok(vec![
        ("program".to_owned(), kind.to_owned()),
        ("frontend".to_owned(), frontend.to_owned()),
        ("grid".to_owned(), grid.to_owned()),
        ("key".to_owned(), key.as_str().to_owned()),
        ("layout".to_owned(), text),
    ])
}

/// The columns the update word gives the host: the layout text only; the program, the frontend, the grid and the key never change.
///
/// # Errors
/// A [`LayoutRefusal`] for a text that is no layout; nothing is changed.
pub fn update_fields(layout: &str) -> Result<Vec<(String, String)>, LayoutRefusal> {
    Ok(vec![("layout".to_owned(), checked(layout)?.to_text())])
}

/// The layout of a stored text: parsed again, never trusted.
///
/// # Errors
/// A [`LayoutRefusal`] for a stored text that does not parse (a text of a newer version, a damaged store).
pub fn read_layout(stored: &str) -> Result<GridLayout, LayoutRefusal> {
    checked(stored)
}
