//! The module commands `value.lock`, `value.unlock` and `value.log` (ST-4, slice 1), through the form door of the started
//! service: the lock is the administrator's, at the instance layer, with a reason; a locked key refuses `value.set` with that
//! reason; the log lists the changes in order and a read of it changes nothing.
#![cfg(unix)]

mod served;

use fs_interfaces::formsource_capnp::form_source;
use fs_setting_service::Layer;
use fs_settings::{InstanceStore, Raw};
use fs_types::{BasicValue, Reference, Utc};
use served::{THEME, admin, form, key, me, served, set};

const LOG: &str = "setting-log@1.0.0";

/// Sends `command` on `record` with `args`; the text of the answer, or the detail of the problem.
async fn send(
    source: &form_source::Client,
    command: &str,
    record: &str,
    args: &[(&str, &str)],
) -> Result<String, String> {
    let mut ask = source.invoke_request();
    ask.get().set_command(command);
    ask.get().set_record(record);
    let mut list = ask.get().init_args(u32::try_from(args.len()).unwrap());
    for (i, (path, text)) in (0..).zip(args) {
        let mut one = list.reborrow().get(i);
        one.set_path(path);
        one.set_text(text);
    }
    let answer = ask.send().promise.await.map_err(|e| e.to_string())?;
    let answer = answer.get().unwrap();
    if answer.get_failed() {
        let why = fs_rpc::Problem::read(answer.get_problem().unwrap()).unwrap();
        return Err(why.detail);
    }
    Ok(answer
        .get_result()
        .unwrap()
        .get_text()
        .unwrap()
        .to_string()
        .unwrap())
}

/// The log rows as `action key reason`.
async fn log(source: &form_source::Client) -> Result<Vec<String>, String> {
    let mut ask = source.page_request();
    ask.get().set_form(LOG);
    ask.get().set_scope("");
    let answer =
        ask.send().promise.await.map_err(|e| {
            fs_rpc::Problem::from_error(&e).map_or_else(|| e.to_string(), |p| p.detail)
        })?;
    let page = answer.get().unwrap().get_page().unwrap();
    let mut lines = Vec::new();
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
        lines.push(format!(
            "{} {} {}",
            field("action"),
            field("key"),
            field("reason")
        ));
    }
    Ok(lines)
}

fn stamp() -> fs_settings::Stampd {
    fs_settings::Stampd {
        by: Reference::parse("https://example.net/me").unwrap(),
        at: Utc::from_millis(0),
    }
}

#[test]
fn a_lock_refuses_the_change_with_its_reason_and_the_unlock_allows_it_again() {
    served(Layer::INSTANCE, Some(me()), |socket| {
        form(socket, async |source| {
            let locked = send(
                &source,
                "value.lock",
                THEME,
                &[("value", "true"), ("reason", "house rule")],
            )
            .await;
            assert_eq!(locked.as_deref(), Ok("locked"));
            assert_eq!(
                set(&source, THEME, "false").await.unwrap_err(),
                "settings.locked: house rule"
            );
            // The same lock again changes nothing and says so.
            let again = send(
                &source,
                "value.lock",
                THEME,
                &[("value", "true"), ("reason", "house rule")],
            )
            .await;
            assert_eq!(again.as_deref(), Ok("unchanged"));
            let open = send(&source, "value.unlock", THEME, &[("reason", "done")]).await;
            assert_eq!(open.as_deref(), Ok("unlocked"));
            set(&source, THEME, "false")
                .await
                .unwrap_or_else(|e| panic!("{e}"));
        });
    });
}

#[test]
fn a_lock_needs_a_reason_a_known_key_and_a_value_that_fits() {
    served(Layer::INSTANCE, Some(me()), |socket| {
        form(socket, async |source| {
            let no_reason = send(
                &source,
                "value.lock",
                THEME,
                &[("value", "true"), ("reason", "  ")],
            )
            .await;
            assert_eq!(no_reason, Err("settings.reason-missing".to_owned()));
            let missing = send(&source, "value.lock", THEME, &[("value", "true")]).await;
            assert!(missing.is_err(), "{missing:?}");
            let unknown = send(
                &source,
                "value.lock",
                "fs.look.nothing",
                &[("value", "true"), ("reason", "x")],
            )
            .await;
            assert!(unknown.is_err(), "{unknown:?}");
            let wrong = send(
                &source,
                "value.lock",
                THEME,
                &[("value", "maybe"), ("reason", "x")],
            )
            .await;
            assert!(wrong.is_err(), "{wrong:?}");
            assert_eq!(log(&source).await.unwrap(), Vec::<String>::new());
        });
    });
}

#[test]
fn the_log_lists_set_lock_and_unlock_in_order_and_reading_changes_nothing() {
    served(Layer::INSTANCE, Some(me()), |socket| {
        assert!(
            admin(socket)
                .write_instance(&key(), Some(&Raw::Bool(false)), &stamp())
                .unwrap()
        );
        form(socket, async |source| {
            send(
                &source,
                "value.lock",
                THEME,
                &[("value", "true"), ("reason", "kept")],
            )
            .await
            .unwrap();
            send(&source, "value.unlock", THEME, &[("reason", "done")])
                .await
                .unwrap();
            let want = [
                format!("set {THEME} "),
                format!("lock {THEME} kept"),
                format!("unlock {THEME} done"),
            ];
            assert_eq!(log(&source).await.unwrap(), want);
            // The read word answers too, and a second read finds the same log.
            let word = send(&source, "value.log", "", &[]).await;
            assert!(word.is_ok(), "{word:?}");
            assert_eq!(log(&source).await.unwrap(), want);
        });
        assert_eq!(admin(socket).instance_log(None, 10).len(), 3);
    });
}

#[test]
fn without_an_owner_nothing_is_locked_and_the_person_layer_has_no_lock_at_all() {
    served(Layer::INSTANCE, None, |socket| {
        form(socket, async |source| {
            let r = send(
                &source,
                "value.lock",
                THEME,
                &[("value", "true"), ("reason", "x")],
            )
            .await;
            assert_eq!(r, Err(fs_settings_rpc::OWNER_UNKNOWN.to_owned()));
        });
    });
    served(Layer::PERSON, Some(me()), |socket| {
        form(socket, async |source| {
            let r = send(
                &source,
                "value.lock",
                THEME,
                &[("value", "true"), ("reason", "x")],
            )
            .await;
            assert!(r.is_err(), "{r:?}");
            let r = send(&source, "value.unlock", THEME, &[("reason", "x")]).await;
            assert!(r.is_err(), "{r:?}");
            // the read door may keep the detail of a refusal back; it shows no line either way
            assert!(log(&source).await.is_err());
        });
    });
}
