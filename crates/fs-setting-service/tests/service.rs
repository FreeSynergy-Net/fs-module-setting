//! The started service over its socket, with an owner: who writes, the form source next to the contract, the claim of `by`.
//!
//! The security tests of the old program (`fs-settings`, head `871c4d21`) and what holds each row now (rpc = `fs-settings-rpc`
//! tests, here = this crate's tests):
//! - guarded `a_bot_does_not_see_a_human_only_setting`, `a_bot_cannot_set_a_human_only_setting`: rpc `module_core`, same names.
//! - guarded `counter_rules_that_allow_everything_let_the_bot_in`: rpc `counter_rules_that_allow_everything_show_it_but_the_target_still_refuses`.
//! - guarded `the_hub_runs_on_the_same_capability`: here `the_owner_writes_through_both_doors_of_one_socket`.
//! - guarded `without_the_module_person_only_the_form_source_stays_off`: here `unowned` and `forms`.
//! - `guarded_blocking` `a_set_over_the_form_source_does_not_stop_the_loop`: here `the_owner_writes_through_both_doors..` (off the
//!   loop thread) + rpc `kb21_a_blocking_port_does_not_stop_other_callers` (the hub; not timed at the form source).
//! - `guarded_blocking` `without_a_place_for_the_module_person_the_owner_is_unreachable`: fs-person-service
//!   `a_program_without_an_absolute_path_cannot_ask_the_module_person`.
//! - `guarded_blocking` `an_empty_catalog_is_told_once` (no right in it): rpc `the_default_is_fail_closed_and_a_missing_catalog_shows_a_bot_nothing`.
//! - `guarded_suite` `the_suite_level_1_passes_over_the_guarded_program`: rpc `the_suite_level_1_passes_over_guarded_settings_core`.
//! - `os_user` `a_forged_environment_changes_nothing`: `fs-setting` `a_forged_environment_does_not_reach_the_log`.
//! - `actor_form` `the_actor_is_the_id_and_never_the_name`: rpc `the_actor_is_the_id_not_the_name`.
//! - `actor_form` `a_user_without_a_passwd_line_keeps_the_uid`: fs-rpc `the_name_comes_from_the_entry_with_that_user_id_and_the_first_wins`.
//! - `actor_form` `a_user_without_a_name_gets_an_actor_and_no_user_is_refused`: rpc `an_unusable_id_is_refused_with_a_code_and_a_log_line`.
//! - claims `a_claimed_by_is_logged_and_never_the_actor`: here, same name.
//! - claims `the_command_line_claims_nothing`: the command line is not moved (cut).
#![cfg(unix)]

mod served;

use fs_kernel_settings::{InstanceStore, Place, Raw, Scope, SettingsStore, Stampd};
use fs_kernel_types::{BasicValue, Reference, Utc};
use fs_setting_service::Layer;
use served::{THEME, admin, form, key, me, served, store};

fn theme_scope() -> Scope {
    Scope::Program(fs_kernel_settings::ProgramName::new("fs-settings").unwrap())
}

#[test]
fn the_owner_writes_through_both_doors_of_one_socket() {
    served(Layer::PERSON, Some(me()), |socket| {
        let wrote = store(socket).write(
            &theme_scope(),
            Place::Profile,
            0,
            &key(),
            Some(&Raw::Bool(true)),
        );
        assert!(wrote.is_ok(), "{wrote:?}");
        // `value.reset` goes to the database store: off the loop thread, or it would panic.
        form(socket, async |source| {
            source.hello_request().send().promise.await.unwrap();
            let mut ask = source.invoke_request();
            ask.get().set_command("value.reset");
            ask.get().set_record(THEME);
            let answer = ask.send().promise.await.unwrap();
            assert!(!answer.get().unwrap().get_failed());
        });
    });
}

#[test]
fn a_claimed_by_is_logged_and_never_the_actor() {
    let claimed = "https://example.net/claimed";
    let lines = served(Layer::INSTANCE, Some(me()), |socket| {
        let admin = admin(socket);
        let stamp = Stampd {
            by: Reference::parse(claimed).unwrap(),
            at: Utc::from_millis(0),
        };
        assert!(
            admin
                .write_instance(&key(), Some(&Raw::Bool(true)), &stamp)
                .unwrap()
        );
        let log = admin.instance_log(None, 10);
        assert_eq!(log.len(), 1);
        assert!(!format!("{log:?}").contains(claimed), "{log:?}");
        assert!(format!("{log:?}").contains("urn:fs:os-user:"), "{log:?}");
    });
    assert!(
        lines
            .iter()
            .any(|l| l.contains(claimed) && l.contains("ignored")),
        "{lines:?}"
    );
}
