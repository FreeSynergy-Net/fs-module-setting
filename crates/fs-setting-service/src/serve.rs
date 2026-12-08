//! `fs-setting-service [serve]`: the words, the owner, the socket with its heartbeat, until a signal or `Control.stop`.
//!
//! Pattern: Template Method over fs-rpc `run_until_signal_serving`; the owner source is a Strategy (`LocalOwner`).

use std::ffi::OsString;
use std::io;

use fs_interfaces::owner::LocalOwner;
use fs_rpc::{
    OsUserIsPerson, ServerIdentity, ServerOptions, Serving, Start, run_until_signal_serving,
};

use crate::layer::Layer;
use crate::module::SettingModule;

const USAGE: &str = "fs-setting-service [serve] [--instance] [--socket PATH] [--data DIR]\n\
Serves the contract settings and the form of the settings. Without the person \"me\" of the module person nobody writes.";

/// The words of one start.
#[derive(Debug)]
pub struct Words {
    layer: Layer,
    rest: Vec<OsString>,
}

impl Words {
    /// A leading `serve` is dropped; `--instance` chooses the instance layer.
    pub fn new(args: impl IntoIterator<Item = OsString>) -> Self {
        let mut rest: Vec<OsString> = args.into_iter().collect();
        if rest.first().is_some_and(|a| a == "serve") {
            rest.remove(0);
        }
        let before = rest.len();
        rest.retain(|a| a != "--instance");
        let layer = if rest.len() < before {
            Layer::INSTANCE
        } else {
            Layer::PERSON
        };
        Self { layer, rest }
    }

    /// The layer these words chose.
    #[must_use]
    pub fn layer(&self) -> Layer {
        self.layer
    }

    /// Socket and data folder; `None`: help was asked.
    fn options(mut self) -> Result<Option<ServerOptions>, String> {
        if !self.rest.iter().any(|a| a == "--data")
            && let Ok(dir) = self.layer.data_dir()
        {
            self.rest.extend(["--data".into(), dir.into_os_string()]);
        }
        ServerOptions::parse(self.layer.socket_program(), self.rest)
    }
}

impl SettingModule {
    /// Serves until a signal or `Control.stop`; the exit code: 0 after that or `--help`, 2 for a mistake in the words, 1
    /// when serving failed. The owner is asked ONCE, before the socket is bound; no owner is no reason to stop (reading
    /// goes on), but then nobody writes. Call it outside any runtime.
    #[must_use]
    pub fn serve(self, words: Words, owner: &dyn LocalOwner) -> i32 {
        let log = self.log.clone();
        let options = match words.options() {
            Ok(Some(options)) => options,
            Ok(None) => {
                println!("{USAGE}");
                return 0;
            }
            Err(problem) => {
                log.note(&problem);
                return 2;
            }
        };
        let identity = ServerIdentity::new(self.layer.socket_program(), env!("CARGO_PKG_VERSION"));
        let serving = Serving::new(identity).with_heartbeat();
        let mut start = Start::new(options.data, OsUserIsPerson).with_serving(&serving);
        match owner.owner() {
            Ok(me) => start = start.with_owner(me),
            Err(why) => log.note(&why.to_string()),
        }
        let served = run_until_signal_serving(&options.socket, serving, || async move {
            self.build(&start).await
        });
        match served {
            Ok(()) => 0,
            Err(e) => {
                log.note(&e.to_string());
                i32::from(e.kind() != io::ErrorKind::Interrupted)
            }
        }
    }
}
