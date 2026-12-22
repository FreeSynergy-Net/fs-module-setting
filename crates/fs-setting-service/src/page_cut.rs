//! One page out of all rows.
//!
//! Pattern: Value Object (the window of a query) as a function: the cursor is the number of rows to skip.
#![allow(clippy::result_large_err)] // `Refusal` is the one refusal type of the contract

use fs_kernel_interfaces::module::{Page, PageQuery, RecordView, Refusal, Value as Field, kinds};

const DEFAULT_PAGE: usize = 100;
pub(crate) const MAX_PAGE: usize = 1000;

/// The window of `query` on all `rows`: the cursor is the number to skip. `order` is the place in the whole.
pub(crate) fn cut(query: &PageQuery, rows: Vec<RecordView>) -> Result<Page, Refusal> {
    let skip: usize = if query.cursor.is_empty() {
        0
    } else {
        query
            .cursor
            .parse()
            .map_err(|_| Refusal::saying(&kinds::BAD_ARGUMENTS, "bad cursor"))?
    };
    let size = match query.limit {
        0 => DEFAULT_PAGE,
        n => usize::try_from(n).unwrap_or(MAX_PAGE).min(MAX_PAGE),
    };
    let mut page = Page::default();
    page.total = Some(rows.len() as u64);
    if skip.saturating_add(size) < rows.len() {
        page.next = (skip + size).to_string();
    }
    page.records = rows
        .into_iter()
        .enumerate()
        .skip(skip)
        .take(size)
        .map(|(at, mut row)| {
            let order = Field::new("order", &at.to_string());
            for v in &mut row.values {
                if v.path == order.path {
                    v.clone_from(&order);
                }
            }
            row
        })
        .collect();
    Ok(page)
}
