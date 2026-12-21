//! The log of the instance layer as a page: `value.log` is its read word (`list`), the form `setting-log@1.0.0` its rows.
//!
//! Pattern: Adapter (`InstanceLogEntry` to `RecordView`). A read changes nothing. Only a person outside a run reads it (fail
//! closed; the door asked the rights before). A row names the change and who made it, never a value: the old and the new value
//! of a key may be one the page must not show.
#![allow(clippy::result_large_err)] // `Refusal` is the one refusal type of the contract

use fs_interfaces::module::{Context, Page, PageQuery, RecordView, Refusal, Value as Field, kinds};
use fs_interfaces::object::refuse_profile_write;
use fs_settings::InstanceLogEntry;

use crate::lock_commands::desk_of;
use crate::page_cut::{MAX_PAGE, cut};
use crate::views::Views;

/// The form that answers `value.log`.
pub(crate) const FORM: &str = "setting-log";

/// The kind of the records of that form (the `object` of the command).
pub(crate) const KIND: &str = "SettingLog";

fn row(e: &InstanceLogEntry) -> RecordView {
    let mut v = RecordView::default();
    v.id = e.id.to_string();
    let mut put = |path: &str, text: &str| v.values.push(Field::new(path, text));
    put("at", &e.at.millis().to_string());
    put("action", e.action);
    put("key", e.key.as_str());
    put("by", &e.by);
    put("reason", e.reason.as_deref().unwrap_or_default());
    put("order", "0");
    v
}

/// One page of the log, oldest first (the cursor is the number of lines to skip).
pub(crate) async fn page(views: &Views, cx: &Context, query: &PageQuery) -> Result<Page, Refusal> {
    if refuse_profile_write(cx).is_err() {
        return Err(Refusal::saying(&kinds::FORBIDDEN, "settings.no-right"));
    }
    let desk = desk_of(views)?;
    let size = u32::try_from(MAX_PAGE * 10).unwrap_or(u32::MAX);
    let lines = tokio::task::spawn_blocking(move || desk.log(size))
        .await
        .map_err(|_| Refusal::saying(&kinds::UNAVAILABLE, "store call failed"))?;
    cut(query, lines.iter().map(row).collect())
}
