//! The module `setting`: built from a start value, the same way in the service binary and linked into a program.
//!
//! Pattern: Builder - the choices (layer, sources of declarations, log) first, then one `build`. The database store is sync
//! over a runtime of its own, so everything that reads it at the start runs on a blocking thread.

use std::io;
use std::path::PathBuf;
use std::sync::Arc;

use fs_rpc::handled::{Handled, ReadForms};
use fs_rpc::{Caller, Guarded, Ports, Start, prepare_data_dir};
use fs_setting::{DbPlace, DbSettingsStore, NoInstance, system_clock, system_os_user};
use fs_settings::{Catalog, Health, SettingsStore};
use fs_settings_rpc::{SettingsService, claim_line, current_os_user, refused_line};
use fs_types::{BasicValue, PersonArt, PersonRef, Reference};

use crate::declarations::Declarations;
use crate::desk::Desk;
use crate::doors::SettingService;
use crate::layer::Layer;
use crate::log::Log;
use crate::log_page;
use crate::parts::SettingParts;
use crate::rights::{HumanOnlyKeys, rules_of};
use crate::views::Views;

/// Stands in the form views while there is no owner. Nobody acts as it, and the door refuses every change before.
const NOBODY: &str = "urn:fs:owner:not-known-yet";

/// The module before it is built.
#[derive(Clone)]
pub struct SettingModule {
    pub(crate) layer: Layer,
    declarations: Arc<Declarations>,
    pub(crate) log: Log,
}

/// What was read from disk, off the runtime.
struct Opened {
    hub: SettingsService<DbSettingsStore, DbSettingsStore>,
    views: Views,
    catalog: Catalog,
}

impl SettingModule {
    /// The module for `layer` with these sources of key declarations.
    #[must_use]
    pub fn new(layer: Layer, declarations: Declarations, log: Log) -> Self {
        Self {
            layer,
            declarations: Arc::new(declarations),
            log,
        }
    }

    /// The module of an installed system: the installed packages declare the keys.
    #[must_use]
    pub fn installed(layer: Layer, log: Log) -> Self {
        Self::new(layer, Declarations::installed(&log), log)
    }

    /// Builds the doors from `start` and nothing else. Without an owner in `start` nobody writes. Call it inside a
    /// `LocalSet`.
    ///
    /// # Errors
    /// The data folder cannot be prepared, or the database cannot be started at all.
    pub async fn build(&self, start: &Start) -> io::Result<SettingService> {
        let data = prepare_data_dir(start.data())?;
        let owner = start.owner().cloned();
        let (module, opening) = (self.clone(), owner.clone());
        let opened = tokio::task::spawn_blocking(move || module.open(data, opening.as_ref()))
            .await
            .map_err(io::Error::other)??;
        // Whom a connection acts for: the owner; while there is none, the person of its OS user, who may read and nothing
        // else. Both doors ask the same function.
        let ports = |owner: Option<PersonRef>| -> Ports {
            start.ports_with(move |caller: &Caller| {
                owner
                    .clone()
                    .or_else(|| Some(fs_settings_rpc::person_of(caller)))
            })
        };
        let log_form = format!("{}@1.0.0", log_page::FORM);
        let hub_ports = ports(owner.clone());
        let hub = opened.hub.callers_with(|_| hub_ports);
        let rules = rules_of(owner.clone(), HumanOnlyKeys::of(&opened.catalog));
        let core = Handled::new(SettingParts::new(opened.views, rules)?)
            .map_err(|why| io::Error::other(why.detail().to_owned()))?;
        let form = Guarded::new(core, ports(owner))
            .readable(log_page::KIND, &ReadForms::new(&log_form, &log_form));
        Ok(SettingService { hub, form })
    }

    fn open(self, data: PathBuf, owner: Option<&PersonRef>) -> io::Result<Opened> {
        let store = DbSettingsStore::open(
            &DbPlace::Dir(data),
            self.layer.is_instance(),
            Box::new(NoInstance),
            system_clock(),
        )
        .map_err(|c| io::Error::other(c.erase().name))?
        .with_os_user(Arc::new({
            // The caller of the call under way, else the service's own user: the transport admits no other.
            // The change log therefore records the service's own OS user; this line must change if the transport ever admits another one.
            let own = system_os_user();
            move || current_os_user().or_else(|| own())
        }));
        // A broken or newer file: the service runs on the built-in defaults, and says why.
        if let Health::Defaults(codes) = store.health() {
            for code in &codes {
                self.log.refusal(code);
            }
        }
        let store = Arc::new(store);
        let instance = self.layer.is_instance().then(|| store.clone());
        // Read once: every owner, each whole.
        let declared = self.declarations.by_owner(&self.log);
        let mut catalog = Catalog::new();
        for d in declared.iter().flat_map(|(_, own)| own.iter()) {
            catalog
                .add(d.clone())
                .map_err(|c| io::Error::other(c.erase().name))?;
        }
        // On purpose: the transport admits the service's own OS user only, and the owner is the administrator.
        let mut hub = SettingsService::new_os_user_is_person(store.clone(), instance);
        hub.owner = owner.cloned();
        hub.catalog = catalog.clone();
        let log = self.log.clone();
        hub.claimed_by = Some(Arc::new(move |by: &str| log.note(&claim_line(by))));
        let log = self.log.clone();
        hub.refused_note = Some(Arc::new(move |code: &str| log.note(&refused_line(code))));
        if owner.is_none() {
            self.log
                .note("the owner is unknown: everything is read only");
        }
        let nobody = PersonRef {
            id: Reference::parse(NOBODY).map_err(|_| io::Error::other(NOBODY))?,
            art: PersonArt::Person,
            abzug: None,
        };
        // Here, off the runtime: a view reads the store when it is made.
        let views = Views::of(&declared, &store, owner, &nobody)
            .map_err(|why| io::Error::other(why.detail().to_owned()))?;
        // Only the instance layer holds locks, so only it has a desk (lock, unlock, log).
        let views = if self.layer.is_instance() {
            views.with_desk(Desk::new(store.clone(), catalog.clone(), owner.cloned()))
        } else {
            views
        };
        Ok(Opened {
            hub,
            views,
            catalog,
        })
    }
}
