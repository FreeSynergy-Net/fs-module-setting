//! The settings of all owners as one: a view per program, and one view for the owners that are no program. This is the
//! door of the settings program, so a change of every view goes to `Global` (for everything).
//!
//! Pattern: Composite - each child is a `SettingsCore` (its rows, its arguments, its checks, its change log); this object
//! only chooses the child by key, merges the rows and cuts the page. It checks no right.
#![allow(clippy::result_large_err)] // `Refusal` is the one refusal type of the contract

use std::collections::{BTreeMap, BTreeSet};
use std::sync::Arc;

use fs_interfaces::module::{
    Applied, Context, ModuleCore, ModuleRead, Page, PageQuery, RecordView, Refusal, Value as Field,
};
use fs_interfaces::module::{NamedKind, kinds};
use fs_interfaces::object::Stamped;
use fs_kernel_decision::{Ruling, Why};
use fs_setting::DbSettingsStore;
use fs_settings::{
    Catalog, NoSystem, Owner, OwnerKind, ProgramName, SettingKey, Settings, Surface, WriteScope,
};
use fs_settings_rpc::SettingsCore;
use fs_types::PersonRef;
use fs_types::value_kind::ValueKind;

use crate::desk::Desk;
use crate::page_cut::{MAX_PAGE, cut};
use crate::scope::SettingScope;

/// The view the settings of no program are read and written through.
const GENERAL: &str = "fs-settings";
/// The one form a child is asked in.
const CHILD_FORM: &str = "fields-in-groups@1.0.0";

struct View {
    core: SettingsCore<DbSettingsStore>,
    /// What the rules of `fs-settings` are asked through.
    settings: Arc<Settings>,
    keys: BTreeSet<SettingKey>,
}

/// What a row says besides what its child said: its value kind, and why it cannot be changed (none: it can).
struct State {
    kind: String,
    refused: Option<String>,
}

impl View {
    /// The states of `keys` for `who`. Reads the store: call it off the runtime.
    fn states(settings: &Settings, who: &Context, keys: &[SettingKey]) -> Vec<(String, State)> {
        let surface = Surface::of(settings, who);
        let no_right = || Some("settings.no-right".to_owned());
        keys.iter()
            .filter_map(|key| {
                let kind = settings.catalog().get(key)?.kind.name().to_string();
                let refused = match surface.editable(key, &WriteScope::Global) {
                    Ruling::Yes(()) => None,
                    Ruling::No(why) => why
                        .iter()
                        .next()
                        .map(|w| w.code().to_string())
                        .or_else(no_right),
                    Ruling::Nothing | Ruling::NotYet(_) => no_right(),
                };
                Some((key.as_str().to_owned(), State { kind, refused }))
            })
            .collect()
    }
}

pub(crate) struct Views {
    all: Vec<View>,
    /// The administrator's desk: only the instance layer has one.
    desk: Option<Arc<Desk>>,
    /// False while the owner is unknown: no row offers a command.
    changeable: bool,
}

fn refuse(kind: &'static NamedKind, detail: &str) -> Refusal {
    Refusal::saying(&kind, detail)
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
            ProgramName::new(name).map_err(|_| refuse(kinds::INTERNAL, "program name"))
        };
        let child = |program: ProgramName, catalog: Catalog| {
            let keys = catalog.iter().map(|d| d.key.clone()).collect();
            let owner = owner.unwrap_or(nobody).clone();
            let settings = Settings::open(
                program.clone(),
                catalog.clone(),
                store.clone(),
                Arc::new(NoSystem),
            );
            View {
                core: SettingsCore::new(program, catalog, store.clone(), owner)
                    .writing(WriteScope::Global),
                settings: Arc::new(settings),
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
                        .map_err(|_| refuse(kinds::INTERNAL, "declared twice"))?;
                }
            }
        }
        all.push(child(named(GENERAL)?, rest));
        Ok(Self {
            all,
            desk: None,
            changeable: owner.is_some(),
        })
    }

    /// The same views with the desk of the instance layer.
    pub(crate) fn with_desk(mut self, desk: Desk) -> Self {
        self.desk = Some(Arc::new(desk));
        self
    }

    /// The desk, if this is the instance layer.
    pub(crate) fn desk(&self) -> Option<Arc<Desk>> {
        self.desk.clone()
    }

    /// One page of what `scope` covers, ordered by key.
    pub(crate) async fn page(
        &self,
        cx: &Context,
        scope: &SettingScope,
        query: &PageQuery,
    ) -> Result<Page, Refusal> {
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
        let mut page = cut(query, rows)?;
        let states = self.states(cx, &page.records).await?;
        for row in &mut page.records {
            self.shown(row, states.get(&row.id));
        }
        Ok(page)
    }

    /// The choices of one key as rows (`setting-choices:{key}`): the id is the value a `value.set` takes. A key the
    /// caller does not see, and a key without a list, have none.
    pub(crate) fn choices(
        &self,
        cx: &Context,
        key: &SettingKey,
        query: &PageQuery,
    ) -> Result<Page, Refusal> {
        let words = self
            .all
            .iter()
            .find(|v| v.keys.contains(key))
            .and_then(|v| {
                let surface = Surface::of(&v.settings, cx);
                let seen = surface.list().into_iter().find(|d| d.key == *key)?;
                seen.kind.choices().map(<[String]>::to_vec)
            })
            .unwrap_or_default();
        let rows = words
            .into_iter()
            .map(|word| {
                let mut row = RecordView::default();
                row.values.push(Field::new("label", &word));
                row.values.push(Field::new("value", &word));
                row.id = word;
                row
            })
            .collect();
        cut(query, rows)
    }

    async fn states(
        &self,
        cx: &Context,
        rows: &[RecordView],
    ) -> Result<BTreeMap<String, State>, Refusal> {
        let asked: Vec<_> = self
            .all
            .iter()
            .map(|v| {
                let keys: Vec<SettingKey> = v
                    .keys
                    .iter()
                    .filter(|k| rows.iter().any(|r| r.id == k.as_str()))
                    .cloned()
                    .collect();
                (v.settings.clone(), keys)
            })
            .filter(|(_, keys)| !keys.is_empty())
            .collect();
        let who = cx.clone();
        tokio::task::spawn_blocking(move || {
            asked
                .iter()
                .flat_map(|(settings, keys)| View::states(settings, &who, keys))
                .collect()
        })
        .await
        .map_err(|_| refuse(kinds::UNAVAILABLE, "store call failed"))
    }

    /// The row of a child as a row of the whole: its key as a column, its value kind, and, where it cannot be changed,
    /// the reason and no command. A row without a state offers nothing (closed).
    fn shown(&self, row: &mut RecordView, state: Option<&State>) {
        let refused = if self.changeable {
            state.map_or_else(
                || Some("settings.no-right".to_owned()),
                |s| s.refused.clone(),
            )
        } else {
            Some(fs_settings_rpc::OWNER_UNKNOWN.to_owned())
        };
        if let Some(reason) = refused {
            row.may.clear();
            row.values.push(Field::new("reason", &reason));
        }
        if let Some(state) = state {
            row.values.push(Field::new("kind", &state.kind));
        }
        let key = Field::new("key", &row.id);
        row.values.push(key);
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
        let (view, _) = held.ok_or_else(|| refuse(kinds::UNKNOWN_RECORD, "no such setting"))?;
        view.core.apply(sent).await
    }
}
