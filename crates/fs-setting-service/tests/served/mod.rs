//! The service as a started process would run it (the shell's `serve`), in a thread, with its socket and its clients.
#![allow(dead_code)] // each test binary uses its part

use std::path::{Path, PathBuf};
use std::process::ExitCode;
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::{Duration, Instant};

use fs_kernel_interfaces::formsource_capnp::form_source;
use fs_kernel_interfaces::owner::{LocalOwner, OwnerProblem};
use fs_kernel_service_shell::{Words, serve};
use fs_kernel_settings::{
    Catalog, Declaration, GroupId, Kind, Owner, OwnerKind, SettingCode, SettingKey, Value,
};
use fs_kernel_types::coded::Param;
use fs_kernel_types::{BasicValue, PersonArt, PersonRef, Reference};
use fs_setting_service::{Declarations, Declared, Layer, Log, Refusal, SettingModule};
use fs_settings_rpc::{ClientTimes, RpcInstanceAdmin, RpcSettingsStore};

pub const THEME: &str = "program.settings.theme";
pub const LOOK: &str = "fs.look.theme";
pub const TASKS: &str = "program.tasks.compact";
pub const MODE: &str = "fs.look.mode";

/// Declares one flag each of the program `fs-settings`, the program `tasks` and the framework, and one choice of the
/// framework.
struct Theme;

impl fs_kernel_registry::Keyed for Theme {
    fn key(&self) -> &'static str {
        "theme"
    }
}

impl Declared for Theme {
    fn declared(&self, owner: &Owner) -> Result<Catalog, Refusal> {
        let mut all = Vec::new();
        for text in [THEME, LOOK, TASKS] {
            if text.starts_with(&format!("{}.{}.", owner.kind().prefix(), owner.name())) {
                all.push(Declaration::new(
                    SettingKey::parse(text)?,
                    Kind::Flag,
                    Value::Flag(false),
                    GroupId::new("look")?,
                ));
            }
        }
        if owner.kind() == OwnerKind::Framework {
            all.push(Declaration::new(
                SettingKey::parse(MODE)?,
                Kind::Choice {
                    keys: vec!["light".to_owned(), "dark".to_owned()],
                },
                Value::Choice("light".to_owned()),
                GroupId::new("look")?,
            ));
        }
        Catalog::of(all)
    }

    fn owners(&self) -> Result<Vec<Owner>, Refusal> {
        Ok(vec![
            Owner::new(OwnerKind::Program, "settings")?,
            Owner::new(OwnerKind::Program, "tasks")?,
            Owner::new(OwnerKind::Framework, "look")?,
        ])
    }
}

pub fn key() -> SettingKey {
    SettingKey::parse(THEME).unwrap()
}

struct Me(Option<PersonRef>);

impl LocalOwner for Me {
    fn owner(&self) -> Result<PersonRef, OwnerProblem> {
        self.0.clone().ok_or_else(|| OwnerProblem::Unreachable {
            reason: "no person module".into(),
        })
    }
}

pub fn me() -> PersonRef {
    PersonRef {
        id: Reference::parse("urn:uuid:01900000-0000-7000-8000-000000000000").unwrap(),
        art: PersonArt::Person,
        abzug: None,
    }
}

pub fn module(layer: Layer, log: Log) -> SettingModule {
    let mut sources = Declarations::new();
    sources.register(Box::new(Theme)).unwrap();
    SettingModule::new(layer, sources, log)
}

/// Serves in a thread, runs `asks` against the socket, stops the service; gives the lines of its log.
pub fn served(layer: Layer, owner: Option<PersonRef>, asks: impl FnOnce(&Path)) -> Vec<String> {
    let dir = tempfile::tempdir().unwrap();
    let socket: PathBuf = dir.path().join("s.sock");
    let words = [
        std::ffi::OsString::from("serve"),
        "--socket".into(),
        socket.clone().into_os_string(),
        "--data".into(),
        dir.path().join("data").into_os_string(),
    ]
    .into_iter()
    .collect::<Words>();
    let lines = Arc::new(Mutex::new(Vec::new()));
    let sink = lines.clone();
    let service = thread::spawn(move || {
        let log = Log::to(move |line| sink.lock().unwrap().push(line.to_owned()));
        let code = serve(
            &module(layer, log),
            words,
            &Me(owner),
            &mut std::io::stderr(),
        );
        format!("{code:?}")
    });
    let until = Instant::now() + Duration::from_secs(20);
    while std::os::unix::net::UnixStream::connect(&socket).is_err() {
        assert!(Instant::now() < until, "the service did not come up");
        thread::sleep(Duration::from_millis(20));
    }
    asks(&socket);
    local(fs_rpc::stop_server(&reach(&socket))).expect("stop");
    assert_eq!(service.join().unwrap(), format!("{:?}", ExitCode::SUCCESS));
    std::mem::take(&mut *lines.lock().unwrap())
}

pub fn local<T>(f: impl Future<Output = T>) -> T {
    let rt = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
        .unwrap();
    tokio::task::LocalSet::new().block_on(&rt, f)
}

fn times() -> ClientTimes {
    ClientTimes {
        call: Duration::from_secs(10),
        retry: Duration::from_secs(2),
    }
}

/// The place of a socket path on the edge way of this process.
pub fn reach(path: &Path) -> fs_rpc::Reach {
    fs_rpc::Reach::named(fs_kernel_service_shell::edge_way(), &path.to_string_lossy())
}

pub fn store(socket: &Path) -> RpcSettingsStore {
    RpcSettingsStore::manage(socket, times())
}

pub fn admin(socket: &Path) -> RpcInstanceAdmin {
    RpcInstanceAdmin::open(socket, "https://example.net/claimed", times())
}

pub fn form(socket: &Path, f: impl AsyncFnOnce(form_source::Client)) {
    local(async {
        let connection = fs_rpc::connect::<form_source::Client>(&reach(socket))
            .await
            .unwrap();
        f(connection.client).await;
    });
}

/// The `cause` a code carries.
pub fn cause(code: &fs_kernel_settings::Coded<SettingCode>) -> Option<String> {
    code.params().find_map(|(k, v)| match v {
        Param::Text(t) if k == fs_kernel_settings::keys::CAUSE => Some(t.clone()),
        _ => None,
    })
}

/// One row of a page: id, value, layer, number of commands it offers.
pub type Row = (String, String, String, u32);

/// The page of `scope` in `form`, or the detail of the problem.
pub async fn page(
    source: &form_source::Client,
    form: &str,
    scope: &str,
) -> Result<Vec<Row>, String> {
    let mut ask = source.page_request();
    ask.get().set_form(form);
    ask.get().set_scope(scope);
    let why = |e: capnp::Error| {
        fs_rpc::Problem::from_error(&e).map_or_else(|| e.to_string(), |p| p.detail)
    };
    let answer = ask.send().promise.await.map_err(why)?;
    let mut rows = Vec::new();
    let page = answer.get().unwrap().get_page().unwrap();
    for record in page.get_records().unwrap() {
        let field = |path: &str| {
            record
                .get_values()
                .unwrap()
                .iter()
                .find(|v| v.get_path().unwrap() == path)
                .map(|v| v.get_text().unwrap().to_string().unwrap())
                .unwrap_or_default()
        };
        rows.push((
            record.get_id().unwrap().to_string().unwrap(),
            field("value"),
            field("layer"),
            record.get_may().unwrap().len(),
        ));
    }
    Ok(rows)
}

/// Sends `value.set`; `Err` is the detail of the problem.
pub async fn set(source: &form_source::Client, record: &str, value: &str) -> Result<(), String> {
    let mut ask = source.invoke_request();
    ask.get().set_command("value.set");
    ask.get().set_record(record);
    let mut args = ask.get().init_args(1);
    args.reborrow().get(0).set_path("value");
    args.get(0).set_text(value);
    let answer = ask.send().promise.await.map_err(|e| e.to_string())?;
    let answer = answer.get().unwrap();
    if answer.get_failed() {
        let why = fs_rpc::Problem::read(answer.get_problem().unwrap()).unwrap();
        return Err(why.detail);
    }
    Ok(())
}

/// The field `path` of the record `id` on the page of `scope` in `rows@1.0.0`.
pub async fn field(source: &form_source::Client, scope: &str, id: &str, path: &str) -> String {
    let mut ask = source.page_request();
    ask.get().set_form("rows@1.0.0");
    ask.get().set_scope(scope);
    let answer = ask.send().promise.await.unwrap();
    let page = answer.get().unwrap().get_page().unwrap();
    let record = page
        .get_records()
        .unwrap()
        .iter()
        .find(|r| r.get_id().unwrap().to_str().unwrap() == id)
        .expect("the record");
    record
        .get_values()
        .unwrap()
        .iter()
        .find(|v| v.get_path().unwrap() == path)
        .map(|v| v.get_text().unwrap().to_string().unwrap())
        .unwrap_or_default()
}
