//! The key of a layout record: the place of the grid, one text.
//!
//! Pattern: Value Object (a pure function) - the key is `program/frontend/grid`, each part a kebab word; the host keeps the key unique per
//! owner, so one person has one layout per grid. The three parts are fields of their own too (read only after the create).

use crate::LayoutRefusal;

/// The most characters of one part of the key.
pub const PLACE_PART_MOST: usize = 64;

fn kebab(part: &str) -> bool {
    (1..=PLACE_PART_MOST).contains(&part.len())
        && !part.starts_with('-')
        && !part.ends_with('-')
        && !part.contains("--")
        && part
            .bytes()
            .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-')
}

/// The key of the grid `grid` of the frontend `frontend` of the program `program`.
///
/// # Errors
/// [`LayoutRefusal::BadPlace`] when a part is no kebab word.
pub fn key_of(program: &str, frontend: &str, grid: &str) -> Result<String, LayoutRefusal> {
    if ![program, frontend, grid].into_iter().all(kebab) {
        return Err(LayoutRefusal::BadPlace);
    }
    Ok(format!("{program}/{frontend}/{grid}"))
}
