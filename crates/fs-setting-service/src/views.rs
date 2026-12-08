//! The settings of all owners as one: a view per program, and one view for the owners that are no program.
//!
//! Pattern: Composite - each child is a `SettingsCore` (its rows, its arguments, its checks, its change log); this object
//! only chooses the child by key, merges the rows and cuts the page. It checks no right.
#![allow(clippy::result_large_err)] // `Refusal` is the one refusal type of the contract

use std::collections::BTreeSet;
use std::sync::Arc;

use fs_interfaces::module::{
    Applied, Context, ModuleCore, ModuleRead, Page, PageQuery, RecordView, Refusal, Value as Field,
};
use fs_interfaces::object::Stamped;
use fs_setting::DbSettingsStore;
use fs_settings::{Catalog, NoSystem, Owner, OwnerKind, ProgramName, SettingKey, Settings};
use fs_settings_rpc::SettingsCore;
use fs_types::PersonRef;

use crate::general;
use crate::scope::SettingScope;

/// The view the settings of no program are read and written through.
const GENERAL: &str = "fs-settings";
/// The one form a child is asked in.
const CHILD_FORM: &str = "fields-in-groups@1.0.0";
const DEFAULT_PAGE: usize = 100;
const MAX_PAGE: usize = 1000;

struct View {
    core: SettingsCore<DbSettingsStore>,
    /// Set for the view of the settings of no program: its changes go the general way.
    general: Option<Arc<Settings>>,
    keys: BTreeSet<SettingKey>,
}

pub(crate) struct Views {
    all: Vec<View>,
    /// False while the owner is unknown: no row offers a command.
    changeable: bool,
}

fn refuse(kind: &str, status: u16, detail: &str) -> Refusal {
    Refusal::of(kind, status, detail)
}

impl Views {
    /// The views over `store` for what each owner declares. `owner` is only handed to the children, which compare it on a
    /// change; while there is none, the door refuses every change before a child is asked.
    pub(crate) fn of(
        declared: &[(Owner, Catalog)],
        store: &Arc<DbSettingsStore>,
        owner: Option<&PersonRef>,
        nobody: &PersonRef,
    ) -> Result<Self, Refusal> {
        let named = |name: &str| {
            ProgramName::new(name).map_err(|_| refuse("internal", 500, "program name"))
        };
        let child = |program: ProgramName, catalog: Catalog| {
            let keys = catalog.iter().map(|d| d.key.clone()).collect();
            let owner = owner.unwrap_or(nobody).clone();
            View {
                core: SettingsCore::new(program, catalog, store.clone(), owner),
                general: None,
                keys,
            }
        };
        let (mut all, mut rest) = (Vec::new(), Catalog::new());
        for (of, catalog) in declared {
            if of.kind() == OwnerKind::Program {
                all.push(child(named(of.name())?, catalog.clone()));
            } else {
                for d in catalog.iter() {
                    rest.add(d.clone())
                        .map_err(|_| refuse("internal", 500, "declared twice"))?;
                }
            }
        }
        let view = named(GENERAL)?;
        let writer = Settings::open(
            view.clone(),
            rest.clone(),
            store.clone(),
            Arc::new(NoSystem),
        );
        let mut of_no_program = child(view, rest);
        of_no_program.general = Some(Arc::new(writer));
        all.push(of_no_program);
        Ok(Self {
            all,
            changeable: owner.is_some(),
        })
    }

    /// One page of what `scope` covers, ordered by key.
    pub(crate) async fn page(
        &self,
        cx: &Context,
        scope: &SettingScope,
        query: &PageQuery,
    ) -> Result<Page, Refusal> {
        let skip = if query.cursor.is_empty() {
            0
        } else {
            query
                .cursor
                .parse()
                .map_err(|_| refuse("bad-arguments", 400, "bad cursor"))?
        };
        let size = match query.limit {
            0 => DEFAULT_PAGE,
            n => usize::try_from(n).unwrap_or(MAX_PAGE).min(MAX_PAGE),
        };
        let mut rows: Vec<RecordView> = Vec::new();
        for view in self
            .all
            .iter()
            .filter(|v| v.keys.iter().any(|k| scope.covers(k)))
        {
            let mut ask = PageQuery::default();
            CHILD_FORM.clone_into(&mut ask.form);
            ask.limit = u32::try_from(MAX_PAGE).unwrap_or(u32::MAX);
            loop {
                let part = view.core.page(cx, ask.clone()).await?;
                rows.extend(
                    part.records
                        .into_iter()
                        .filter(|r| SettingKey::parse(&r.id).is_ok_and(|k| scope.covers(&k))),
                );
                if part.next.is_empty() {
                    break;
                }
                ask.cursor = part.next;
            }
        }
        rows.sort_by(|a, b| a.id.cmp(&b.id));
        let mut page = Page::default();
        page.total = Some(rows.len() as u64);
        if skip + size < rows.len() {
            page.next = (skip + size).to_string();
        }
        page.records = rows
            .into_iter()
            .enumerate()
            .skip(skip)
            .take(size)
            .map(|(at, row)| self.shown(at, row))
            .collect();
        Ok(page)
    }

    /// The row of a child as a row of the whole: its place, its key as a column, and no command where none would pass.
    fn shown(&self, at: usize, mut row: RecordView) -> RecordView {
        let locked = row
            .values
            .iter()
            .any(|v| *v == Field::new("locked", "true"));
        if locked || !self.changeable {
            row.may.clear();
        }
        let order = Field::new("order", &at.to_string());
        for v in &mut row.values {
            if v.path == order.path {
                v.clone_from(&order);
            }
        }
        row.values.push(Field::new("key", &row.id));
        row
    }

    /// The change of one setting, by the child that holds its key.
    pub(crate) async fn apply(&self, sent: &Stamped) -> Result<Applied, Refusal> {
        let key = sent
            .command()
            .what
            .record
            .as_deref()
            .and_then(|r| SettingKey::parse(r).ok());
        let held = key.and_then(|k| Some((self.all.iter().find(|v| v.keys.contains(&k))?, k)));
        let (view, key) = held.ok_or_else(|| refuse("unknown-record", 404, "no such setting"))?;
        match &view.general {
            Some(settings) => general::save(settings, key, sent).await,
            None => view.core.apply(sent).await,
        }
    }
}
