//! The started service over its socket: who writes, and the form source next to the contract.
#![cfg(unix)]

use std::path::{Path, PathBuf};
use std::thread;
use std::time::{Duration, Instant};

use fs_interfaces::formsource_capnp::form_source;
use fs_interfaces::owner::{LocalOwner, OwnerProblem};
use fs_setting_service::{Declarations, Declared, Log, Refusal, SettingModule, Words};
use fs_settings::{
    Catalog, Place, ProgramName, Raw, Scope, SettingCode, SettingKey, SettingsStore,
};
use fs_settings_rpc::{ClientTimes, RpcSettingsStore};
use fs_types::{BasicValue, PersonArt, PersonRef, Reference};

/// Declares nothing: the rights of a write do not depend on it for a person.
struct Nothing;

impl fs_kernel_registry::Keyed for Nothing {
    fn key(&self) -> &'static str {
        "nothing"
    }
}

impl Declared for Nothing {
    fn declared(&self, _: &ProgramName) -> Result<Catalog, Refusal> {
        Ok(Catalog::new())
    }
    fn programs(&self) -> Result<Vec<ProgramName>, Refusal> {
        Ok(Vec::new())
    }
}

struct Me(Option<PersonRef>);

impl LocalOwner for Me {
    fn owner(&self) -> Result<PersonRef, OwnerProblem> {
        self.0.clone().ok_or_else(|| OwnerProblem::Unreachable {
            reason: "no person module".into(),
        })
    }
}

fn me() -> PersonRef {
    PersonRef {
        id: Reference::parse("urn:uuid:01900000-0000-7000-8000-000000000000").unwrap(),
        art: PersonArt::Person,
        abzug: None,
    }
}

/// Serves in a thread, runs `asks` against the socket, stops the service and gives its exit code.
fn served(owner: Option<PersonRef>, asks: impl FnOnce(&Path)) -> i32 {
    let dir = tempfile::tempdir().unwrap();
    let socket: PathBuf = dir.path().join("s.sock");
    let words = Words::new([
        "serve".into(),
        "--socket".into(),
        socket.clone().into_os_string(),
        "--data".into(),
        dir.path().join("data").into_os_string(),
    ]);
    let service = thread::spawn(move || {
        let mut sources = Declarations::new();
        sources.register(Box::new(Nothing)).unwrap();
        SettingModule::new(words.layer(), sources, Log::stderr()).serve(words, &Me(owner))
    });
    let until = Instant::now() + Duration::from_secs(20);
    while std::os::unix::net::UnixStream::connect(&socket).is_err() {
        assert!(Instant::now() < until, "the service did not come up");
        thread::sleep(Duration::from_millis(20));
    }
    asks(&socket);
    local(fs_rpc::stop_server(&socket)).expect("stop");
    service.join().unwrap()
}

fn local<T>(f: impl Future<Output = T>) -> T {
    let rt = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
        .unwrap();
    tokio::task::LocalSet::new().block_on(&rt, f)
}

fn write(socket: &Path) -> Result<(), SettingCode> {
    let times = ClientTimes {
        call: Duration::from_secs(10),
        retry: Duration::from_secs(2),
    };
    let key = SettingKey::parse("program.fs-settings.theme").unwrap();
    let scope = Scope::Program(ProgramName::new("fs-settings").unwrap());
    RpcSettingsStore::manage(socket, times)
        .write(&scope, Place::Profile, 0, &key, Some(&Raw::Bool(true)))
        .map_err(|c| c.code())
}

/// Whether the form source answers on the same socket.
fn form_answers(socket: &Path) -> bool {
    local(async {
        let connection = fs_rpc::connect::<form_source::Client>(socket)
            .await
            .unwrap();
        connection
            .client
            .hello_request()
            .send()
            .promise
            .await
            .is_ok()
    })
}

#[test]
fn the_owner_writes_and_the_form_source_answers() {
    let code = served(Some(me()), |socket| {
        assert_eq!(write(socket), Ok(()));
        assert!(form_answers(socket));
    });
    assert_eq!(code, 0);
}

#[test]
fn an_unknown_owner_means_nobody_writes_and_no_form() {
    let code = served(None, |socket| {
        assert_eq!(write(socket), Err(SettingCode::NoRight));
        assert!(!form_answers(socket));
    });
    assert_eq!(code, 0);
}
