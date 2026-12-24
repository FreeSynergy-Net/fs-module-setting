//! The people-only commands of `SettingsCore` under `Guarded`: what the declaration says, the door does.
//!
//! Pattern: none (tests).

mod module_support;

use fs_kernel_interfaces::module::ModuleRead;
use fs_kernel_settings::{MemoryStore, Raw};
use fs_rpc::Guarded;
use module_support::{WEEK, connect, core, invoke, ports, run, stored};

/// The people-only case of EVERY command declared `human_only` (the kit's rows HR0-HR6 are about taking a change back and
/// need level 2; this module is level 1, so the case is held here): a bot and a run of the owner are refused, nothing changes.
#[test]
fn every_people_only_command_refuses_a_bot_and_a_run() {
    run(async {
        let store = MemoryStore::new();
        let declared = core(&store).declared().clone();
        let people_only: Vec<_> = declared
            .keys()
            .filter(|k| declared.get(k).is_some_and(|c| c.human_only))
            .map(str::to_owned)
            .collect();
        assert_eq!(people_only, ["value.reset", "value.set"]);
        let mut g = Guarded::new(core(&store), ports());
        let owner = connect(&mut g, "person");
        assert!(
            !invoke(&owner, "value.set", WEEK, &[("value", "5")])
                .await
                .failed
        );
        for who in ["bot", "run"] {
            let sender = connect(&mut g, who);
            for command in &people_only {
                let args: &[(&str, &str)] = if command == "value.set" {
                    &[("value", "4")]
                } else {
                    &[]
                };
                let refused = invoke(&sender, command, WEEK, args).await;
                assert_eq!(
                    (refused.failed, refused.status),
                    (true, 403),
                    "{who} {command}: {refused:?}"
                );
                assert_eq!(stored(&store, WEEK), Some(Raw::Int(5)), "{who} {command}");
            }
        }
    });
}
