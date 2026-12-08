//! The service as a started process would run it (the shell's `serve`), in a thread, with its socket and its clients.
#![allow(dead_code)] // each test binary uses its part

use std::path::{Path, PathBuf};
use std::process::ExitCode;
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::{Duration, Instant};

use fs_interfaces::formsource_capnp::form_source;
use fs_interfaces::owner::{LocalOwner, OwnerProblem};
use fs_kernel_service_shell::{Words, serve};
use fs_setting_service::{Declarations, Declared, Layer, Log, Refusal, SettingModule};
use fs_settings::{
    Catalog, Declaration, GroupId, Kind, ProgramName, SettingCode, SettingKey, Value,
};
use fs_settings_rpc::{ClientTimes, RpcInstanceAdmin, RpcSettingsStore};
use fs_types::coded::Param;
use fs_types::{BasicValue, PersonArt, PersonRef, Reference};

pub const THEME: &str = "program.settings.theme";

/// Declares one flag of the program `fs-settings`.
struct Theme;

impl fs_kernel_registry::Keyed for Theme {
    fn key(&self) -> &'static str {
        "theme"
    }
}

impl Declared for Theme {
    fn declared(&self, _: &ProgramName) -> Result<Catalog, Refusal> {
        Catalog::of(vec![Declaration::new(
            key(),
            Kind::Flag,
            Value::Flag(false),
            GroupId::new("look")?,
        )])
    }

    fn programs(&self) -> Result<Vec<ProgramName>, Refusal> {
        Ok(vec![ProgramName::new("fs-settings")?])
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
    local(fs_rpc::stop_server(&socket)).expect("stop");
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

pub fn store(socket: &Path) -> RpcSettingsStore {
    RpcSettingsStore::manage(socket, times())
}

pub fn admin(socket: &Path) -> RpcInstanceAdmin {
    RpcInstanceAdmin::open(socket, "https://example.net/claimed", times())
}

pub fn form(socket: &Path, f: impl AsyncFnOnce(form_source::Client)) {
    local(async {
        let connection = fs_rpc::connect::<form_source::Client>(socket)
            .await
            .unwrap();
        f(connection.client).await;
    });
}

/// The `cause` a code carries.
pub fn cause(code: &fs_settings::Coded<SettingCode>) -> Option<String> {
    code.params().find_map(|(k, v)| match v {
        Param::Text(t) if k == fs_settings::keys::CAUSE => Some(t.clone()),
        _ => None,
    })
}
