//! The form source over the socket: every owner, current values, the scope, where a change goes (SN-10).
#![cfg(unix)]

mod served;

use fs_kernel_settings::{InstanceStore, LockChange, Place, Raw, Scope, SettingsStore, Stampd};
use fs_kernel_types::{BasicValue, Reference, Utc};
use fs_setting_service::Layer;
use served::{LOOK, MODE, TASKS, THEME, admin, field, form, key, me, page, served, set, store};

const ROWS: &str = "rows@1.0.0";
const FIELDS: &str = "fields-in-groups@1.0.0";

fn ids(rows: &[served::Row]) -> Vec<&str> {
    rows.iter().map(|r| r.0.as_str()).collect()
}

#[test]
fn every_owner_is_listed_and_a_scope_narrows_to_an_owner_or_one_record() {
    served(Layer::PERSON, Some(me()), |socket| {
        form(socket, async |source| {
            for shape in [ROWS, FIELDS] {
                let all = page(&source, shape, "").await.unwrap();
                assert_eq!(ids(&all), [MODE, LOOK, THEME, TASKS], "{shape}");
            }
            for (scope, want) in [
                ("program.tasks", vec![TASKS]),
                ("fs", vec![MODE, LOOK]),
                (THEME, vec![THEME]),
                ("module.nobody", vec![]),
            ] {
                let got = page(&source, ROWS, scope).await.unwrap();
                assert_eq!(ids(&got), want, "{scope}");
            }
            assert!(page(&source, ROWS, "No Scope").await.is_err());
            assert!(page(&source, "tiles@1.0.0", "").await.is_err());
        });
    });
}

#[test]
fn a_change_of_any_owner_goes_to_the_general_layer() {
    served(Layer::PERSON, Some(me()), |socket| {
        form(socket, async |source| {
            set(&source, LOOK, "true").await.unwrap();
            set(&source, TASKS, "true").await.unwrap();
            let rows = page(&source, ROWS, "").await.unwrap();
            let of = |id: &str| rows.iter().find(|r| r.0 == id).unwrap().clone();
            assert_eq!(
                (of(LOOK).1.as_str(), of(LOOK).2.as_str()),
                ("true", "person")
            );
            assert_eq!(
                (of(TASKS).1.as_str(), of(TASKS).2.as_str()),
                ("true", "person")
            );
            assert_eq!(of(THEME).1, "false");
            assert_eq!(of(LOOK).3, 2);
            assert!(set(&source, "fs.look.nothing", "true").await.is_err());
        });
        // The framework's value is the person's general one, not an override of the program `settings`.
        let look = fs_kernel_settings::SettingKey::parse(LOOK).unwrap();
        let general = store(socket).profile(&Scope::General, Place::Profile, 0);
        assert!(general.values.contains_key(&look));
        let own = Scope::Program(fs_kernel_settings::ProgramName::new("fs-settings").unwrap());
        let own = store(socket).profile(&own, Place::Profile, 0);
        assert!(!own.values.contains_key(&look));
        assert!(!general.values.contains_key(&key()));
    });
}

#[test]
fn without_an_owner_the_person_reads_and_every_change_says_why() {
    served(Layer::PERSON, None, |socket| {
        form(socket, async |source| {
            let rows = page(&source, ROWS, "").await.unwrap();
            assert_eq!(ids(&rows), [MODE, LOOK, THEME, TASKS]);
            assert!(rows.iter().all(|r| r.3 == 0), "{rows:?}");
            for id in [LOOK, THEME, TASKS] {
                let why = set(&source, id, "true").await.unwrap_err();
                assert_eq!(why, fs_settings_rpc::OWNER_UNKNOWN, "{id}");
            }
            assert_eq!(page(&source, ROWS, "").await.unwrap(), rows);
        });
    });
}

#[test]
fn a_locked_row_offers_nothing_and_says_why() {
    served(Layer::INSTANCE, Some(me()), |socket| {
        let stamp = Stampd {
            by: Reference::parse("https://example.net/me").unwrap(),
            at: Utc::from_millis(0),
        };
        let change = LockChange::Lock {
            value: Raw::Bool(true),
            reason: "kept".into(),
        };
        admin(socket).write_lock(&key(), &change, &stamp).unwrap();
        form(socket, async |source| {
            let rows = page(&source, FIELDS, THEME).await.unwrap();
            assert_eq!(rows.len(), 1);
            assert_eq!((rows[0].1.as_str(), rows[0].3), ("true", 0), "{rows:?}");
            assert_eq!(
                set(&source, THEME, "false").await.unwrap_err(),
                "settings.locked: kept"
            );
            let said = |path: &'static str| field(&source, THEME, THEME, path);
            assert_eq!(said("reason").await, "settings.locked");
            assert_eq!(said("lock-reason").await, "kept");
        });
    });
}

#[test]
fn the_choices_of_a_key_are_rows_and_a_value_outside_them_is_refused() {
    served(Layer::PERSON, Some(me()), |socket| {
        form(socket, async |source| {
            let choices = format!("setting-choices:{MODE}");
            let rows = page(&source, ROWS, &choices).await.unwrap();
            assert_eq!(ids(&rows), ["light", "dark"]);
            for none in [LOOK, "fs.look.nothing"] {
                let rows = page(&source, ROWS, &format!("setting-choices:{none}")).await;
                assert!(rows.unwrap().is_empty(), "{none}");
            }
            assert_eq!(
                set(&source, MODE, "blue").await.unwrap_err(),
                "settings.does-not-fit"
            );
            set(&source, MODE, "dark").await.unwrap();
            assert_eq!(field(&source, MODE, MODE, "value").await, "dark");
            assert_eq!(field(&source, MODE, MODE, "kind").await, "choice");
            assert_eq!(field(&source, MODE, MODE, "reason").await, "");
        });
    });
}

#[test]
fn the_rows_page_carries_the_layer_and_the_map_names_it() {
    // The host builds a row only from the channels the map names; a field it does not name never reaches the window
    // (the empty "Stand" column of 0.8.0).
    let forms: serde_json::Value =
        serde_json::from_str(include_str!("../../../catalog/forms.json")).unwrap();
    let rows = forms
        .as_array()
        .unwrap()
        .iter()
        .find(|f| f["name"] == "rows")
        .expect("the rows form is declared");
    assert_eq!(rows["map"]["layer"], "layer");
    assert!(rows["fields"].get("layer").is_some());
    served(Layer::PERSON, Some(me()), |socket| {
        form(socket, async |source| {
            set(&source, LOOK, "true").await.unwrap();
            assert_eq!(field(&source, LOOK, LOOK, "layer").await, "person");
        });
    });
}
