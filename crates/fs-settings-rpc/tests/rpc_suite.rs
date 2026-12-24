//! KB18: the suite `store` of fs-settings over RPC. 12 rules conform (the rules row included); `store-health-said` is skipped and listed (a client over a socket
//! cannot damage the storage under the service); the health the service says has its own test (`rpc_health_watch`).
#![cfg(feature = "conformance")]

mod support;

use std::sync::Arc;

use fs_kernel_settings::suite::{StoreFixture, StoreSuite};
use fs_kernel_settings::{
    Catalog, Declares, InstanceStore, MemoryStore, SettingsStore, ShellSettings,
};
use fs_kernel_types_conformance::{Need, Options, RuleId, run};
use fs_settings_rpc::SettingsService;
use support::{Combined, Mute, Server, dir, serve_on};
use tempfile::TempDir;

struct RpcFixture {
    dir: TempDir,
    n: usize,
    servers: Vec<Server>,
    /// The silence switch of every store made, in order (the suite holds the latest).
    mutes: Vec<Arc<std::sync::atomic::AtomicBool>>,
}

impl StoreFixture for RpcFixture {
    fn fresh(&mut self) -> Arc<dyn InstanceStore> {
        self.n += 1;
        let socket = self.dir.path().join(format!("s{}.sock", self.n));
        let store = MemoryStore::new();
        let mute = Mute::new(store.clone(), false);
        self.mutes.push(Arc::clone(&mute.silent));
        self.servers.push(serve_on(&socket, move || {
            let person: Arc<dyn SettingsStore> = Arc::new(mute);
            let mut svc = SettingsService::new_os_user_is_person(person, Some(Arc::new(store)));
            // The suite expects the actor it passes in `Stampd` (`https://example.org/people/suite`); over RPC the actor is the
            // connection's, so the fixture's connection IS that actor.
            svc.actor_of = Arc::new(|_| support::reference("https://example.org/people/suite"));
            // PR-5b: instance writes go through `Admin`, which knows only declared keys: the shell's, as the suite uses them.
            let styles: Vec<String> = ["calm", "dark", "light"].map(String::from).to_vec();
            let shell =
                ShellSettings::new(styles, "calm".into(), vec!["main".into()], "main".into());
            svc.catalog = Catalog::of(shell.declarations().unwrap()).unwrap();
            svc
        }));
        Arc::new(Combined::open(&socket))
    }

    fn break_store(&mut self, _: &dyn InstanceStore) -> bool {
        false
    }

    /// The person store behind the door stops knowing its rules: the door sends `unknown`, the client must say `NotKnown`. The stamp
    /// moves with it, so the client drops what it kept (asking the stamp is what a program does before it reads).
    fn silence_rules(&mut self, store: &dyn InstanceStore) -> bool {
        let Some(mute) = self.mutes.last() else {
            return false;
        };
        mute.store(true, std::sync::atomic::Ordering::SeqCst);
        let _ = store.stamp();
        true
    }
}

#[test]
fn kb18_store_suite_over_rpc() {
    // A plain thread without a runtime: the port is sync and blocks (KB17).
    let done = std::thread::spawn(|| {
        let mut fixture = RpcFixture {
            dir: dir(),
            n: 0,
            servers: Vec::new(),
            mutes: Vec::new(),
        };
        let options = Options {
            partial: true,
            ..Options::default()
        };
        futures::executor::block_on(run(&StoreSuite, &mut fixture, &options))
    })
    .join()
    .unwrap();
    assert!(done.is_conformant(), "{:?}", done.failures);
    assert_eq!(done.checked, 12);
    assert_eq!(done.skipped.len(), 1);
    assert_eq!(done.skipped[0].rule, RuleId::new("store-health-said"));
    assert_eq!(done.skipped[0].need, Need::new("fixture.break-store"));
}
