//! MC12: the OS user of the log comes from the operating system, never from an environment variable (`USER`, `LOGNAME`, `USERNAME`
//! can be set by anyone). Its own test binary with ONE test: the environment is set before anything else runs, and no other thread
//! reads it (`set_var` is unsafe for exactly that reason).

use fs_kernel_settings::{InstanceStore, Stampd};
use fs_setting::system_os_user;

mod support;
use support::{at, db_file, iri, key, open_instance, raw_str};

const FORGED: &str = "forged-by-environment";

#[test]
fn a_forged_environment_does_not_reach_the_log() {
    for name in ["USER", "LOGNAME", "USERNAME"] {
        // SAFETY: this binary has one test; nothing else reads or writes the environment at the same time.
        unsafe { std::env::set_var(name, FORGED) };
    }
    let real = system_os_user()().expect("the OS knows the user of this process");
    assert_ne!(real, "");
    assert_ne!(real, FORGED);

    let dir = tempfile::tempdir().unwrap();
    let store = open_instance(&db_file(dir.path()), 5);
    let who = Stampd {
        by: iri("https://example.org/admin"),
        at: at(1),
    };
    let style = key("fs.shell.style");
    assert!(
        store
            .write_instance(&style, Some(&raw_str("calm")), &who)
            .unwrap()
    );
    let log = store.instance_log(None, 10);
    assert_eq!(log.len(), 1);
    assert_eq!(log[0].os_user.as_deref(), Some(real.as_str()));
}
