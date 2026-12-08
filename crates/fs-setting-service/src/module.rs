//! The module `setting`: built from a start value, the same way in the service binary and linked into a program.
//!
//! Pattern: Builder - the choices (layer, sources of declarations, log) first, then one `build`. The database store is sync
//! over a runtime of its own, so everything that reads it at the start runs on a blocking thread.

use std::io;
use std::path::PathBuf;
use std::sync::Arc;

use fs_rpc::{Caller, Guarded, Start, prepare_data_dir};
use fs_setting::{DbPlace, DbSettingsStore, NoInstance, system_clock};
use fs_settings::{Catalog, Health, ProgramName, SettingsStore};
use fs_settings_rpc::{SettingsCore, SettingsService, claim_line, current_os_user, refused_line};
use fs_types::PersonRef;

use crate::declarations::Declarations;
use crate::doors::SettingService;
use crate::layer::Layer;
use crate::log::Log;

/// The program whose own settings the form source shows.
const PROGRAM: &str = "fs-settings";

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
    form: Option<SettingsCore<DbSettingsStore>>,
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
        let opened = tokio::task::spawn_blocking(move || module.open(data, opening))
            .await
            .map_err(io::Error::other)??;
        // Whom a connection acts for: the owner; while there is none, the person of its OS user, who may read and nothing else.
        let ports = start.ports_with(move |caller: &Caller| {
            owner
                .clone()
                .or_else(|| Some(fs_settings_rpc::person_of(caller)))
        });
        let hub = opened.hub.callers_with(|_| ports);
        // The form door gets the seat of the hub's ports; `Start::ports` is the same actor source with the same person.
        let form = opened
            .form
            .map(|core| start.ports().map(|ports| Guarded::new(core, ports)))
            .transpose()?;
        Ok(SettingService { hub, form })
    }

    fn open(self, data: PathBuf, owner: Option<PersonRef>) -> io::Result<Opened> {
        let store = DbSettingsStore::open(
            &DbPlace::Dir(data),
            self.layer.is_instance(),
            Box::new(NoInstance),
            system_clock(),
        )
        .map_err(|c| io::Error::other(c.erase().name))?
        .with_os_user(Arc::new(current_os_user));
        // A broken or newer file: the service runs on the built-in defaults, and says why.
        if let Health::Defaults(codes) = store.health() {
            for code in &codes {
                self.log.refusal(code);
            }
        }
        let store = Arc::new(store);
        let instance = self.layer.is_instance().then(|| store.clone());
        // On purpose: the transport admits the service's own OS user only, and the owner is the administrator.
        let mut hub = SettingsService::new_os_user_is_person(store.clone(), instance);
        hub.owner.clone_from(&owner);
        hub.catalog = self.declarations.catalog(&self.log);
        let log = self.log.clone();
        hub.claimed_by = Some(Arc::new(move |by: &str| log.note(&claim_line(by))));
        let log = self.log.clone();
        hub.refused_note = Some(Arc::new(move |code: &str| log.note(&refused_line(code))));
        let form = if let Some(owner) = owner {
            Some(self.form(store, owner)?)
        } else {
            self.log
                .note("the owner is unknown: nobody writes, the form source refuses");
            None
        };
        Ok(Opened { hub, form })
    }

    fn form(
        &self,
        store: Arc<DbSettingsStore>,
        owner: PersonRef,
    ) -> io::Result<SettingsCore<DbSettingsStore>> {
        let program = ProgramName::new(PROGRAM).map_err(|c| io::Error::other(c.erase().name))?;
        let own = self.declarations.declared(&program).unwrap_or_else(|why| {
            self.log.refusal(&why);
            Catalog::new()
        });
        Ok(SettingsCore::new(program, own, store, owner))
    }
}
