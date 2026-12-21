//! The module `setting` as a module of parts.
//!
//! Pattern: Strategy (`fs_rpc::handled::Parts`) served by `Handled` behind `Guarded`: forms in a Registry, commands as
//! handler objects, rights as the object of the owner's state. Extends: `fs_rpc::handled::Parts`.
#![allow(clippy::unnecessary_literal_bound, clippy::unused_async_trait_impl)] // the trait says `&str` and is async
#![allow(clippy::result_large_err)] // `Refusal` is the one refusal type of the contract

use std::io;
use std::rc::Rc;

use fs_interfaces::module::kinds;
use fs_interfaces::module::{
    Applied, Blob, ChangeFeed, ChangePage, ChangesQuery, ClearedRevert, Context, Declaration,
    ModuleRead, Page, PageQuery, Refusal, RightsRules, StepRef,
};
use fs_interfaces::object::{Handler, Handlers, Keyed, Reply, Stamped};
use fs_kernel_service_kit::forms::{FormKey, FormTable};
use fs_module::{CommandKind, declaration, read_commands};
use fs_rpc::handled::Parts;
use fs_types::Utc;

use crate::lock_commands::{LOCK, LockCommand, UNLOCK};
use crate::log_page;
use crate::scope::Asked;
use crate::views::Views;

/// The packed catalog of the module: its commands and the forms it offers. The ONE place is `catalog/` of the repository,
/// the folder the module package ships; no copy and no link in the crate.
pub(crate) const COMMANDS: &str = include_str!(concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../catalog/commands.json"
));
/// See [`COMMANDS`].
pub(crate) const FORMS: &str = include_str!(concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../catalog/forms.json"
));

/// A command of the module: both go to the view that holds the key.
struct Change(&'static str);

impl Keyed for Change {
    fn key(&self) -> &str {
        self.0
    }
}

impl Handler<Rc<Views>> for Change {
    fn run<'a>(&'a self, views: &'a Rc<Views>, sent: &'a Stamped) -> Reply<'a, Applied> {
        Box::pin(views.apply(sent))
    }
}

/// What a form entry of the packed file says about itself that the module needs.
#[derive(serde::Deserialize)]
struct Offered {
    name: String,
    version: String,
}

fn forms() -> io::Result<FormTable<()>> {
    let offered: Vec<Offered> = serde_json::from_str(FORMS).map_err(io::Error::other)?;
    let mut table = FormTable::new();
    for form in offered {
        let key = FormKey::parse(&format!("{}@{}", form.name, form.version))
            .ok_or_else(|| io::Error::other("catalog/forms.json: no form"))?;
        table
            .register(key, ())
            .map_err(|_| io::Error::other("catalog/forms.json: a form twice"))?;
    }
    Ok(table)
}

/// The parts of the module.
pub(crate) struct SettingParts {
    views: Rc<Views>,
    rules: Box<dyn RightsRules>,
    forms: FormTable<()>,
    declared: Declaration,
    handlers: Handlers<Rc<Views>>,
}

impl SettingParts {
    pub(crate) fn new(views: Views, rules: Box<dyn RightsRules>) -> io::Result<Self> {
        let bad = |why: Refusal| io::Error::other(why.detail().to_owned());
        let commands = read_commands(COMMANDS, |_| CommandKind::Record)
            .map_err(|_| io::Error::other("catalog/commands.json"))?;
        let mut handlers: Handlers<Rc<Views>> = Handlers::new();
        for word in [fs_settings_rpc::SET, fs_settings_rpc::RESET] {
            handlers
                .register(Box::new(Change(word)))
                .map_err(|_| io::Error::other("a command twice"))?;
        }
        for word in [LOCK, UNLOCK] {
            handlers
                .register(Box::new(LockCommand::new(word)))
                .map_err(|_| io::Error::other("a command twice"))?;
        }
        Ok(Self {
            views: Rc::new(views),
            rules,
            forms: forms()?,
            declared: declaration(&commands).map_err(bad)?,
            handlers,
        })
    }

    fn asked(&self, form: &str, scope: &str) -> Result<Asked, Refusal> {
        if self.forms.get(form).is_none() {
            return Err(Refusal::saying(&kinds::UNKNOWN_FORM, "no such form"));
        }
        if form.starts_with(&format!("{}@", log_page::FORM)) {
            return Ok(Asked::Log);
        }
        Asked::parse(scope).ok_or_else(|| Refusal::saying(&kinds::BAD_ARGUMENTS, "no scope"))
    }
}

impl ModuleRead for SettingParts {
    fn declared(&self) -> &Declaration {
        &self.declared
    }

    fn level(&self) -> u32 {
        fs_settings_rpc::MODULE_LEVEL
    }

    fn provider(&self) -> &str {
        "settings"
    }

    fn rules(&self) -> &dyn RightsRules {
        self.rules.as_ref()
    }

    async fn page(&self, cx: &Context, query: PageQuery) -> Result<Page, Refusal> {
        match self.asked(&query.form, &query.scope)? {
            Asked::Settings(scope) => self.views.page(cx, &scope, &query).await,
            Asked::Choices(key) => self.views.choices(cx, &key, &query),
            Asked::Log => log_page::page(&self.views, cx, &query).await,
        }
    }

    async fn blob(&self, _: &Context, _: &str, _: &str) -> Result<Blob, Refusal> {
        Err(Refusal::saying(
            &kinds::UNSUPPORTED,
            "settings have no binary field",
        ))
    }

    async fn changes(&self, _: &Context, _: ChangesQuery) -> Result<ChangePage, Refusal> {
        Ok(ChangePage::default())
    }

    async fn resolve_scope(&self, _: &Context, form: &str, scope: &str) -> Result<String, Refusal> {
        self.asked(form, scope)?;
        Ok(scope.to_owned())
    }

    fn feed(&self, _: ChangeFeed) {
        // Level 1: no change feed.
    }
}

impl Parts for SettingParts {
    type Unit = Rc<Views>;

    fn handlers(&self) -> &Handlers<Rc<Views>> {
        &self.handlers
    }

    fn unit(&self, _: &Context) -> Rc<Views> {
        self.views.clone()
    }

    async fn revert(&self, _: ClearedRevert<'_>, _: StepRef, _: Utc) -> Result<Applied, Refusal> {
        Err(Refusal::saying(
            &kinds::UNSUPPORTED,
            "level 1: no log to take a change back from",
        ))
    }

    async fn command_of(&self, _: &Context, _: &str) -> Result<Option<String>, Refusal> {
        Ok(None)
    }
}
