//! The sheet of the module runs on the host of the kit: the grid layout record is made only by the module's own word with a checked layout, one per
//! place and owner, seen and reset by its owner only, never written by an AI seat or by the generic words.
//!
//! Pattern: Table of cases - each row proves one rule of the record on the real host.

use std::path::Path;

use fs_core_objects_kit::door::ai_call;
use fs_core_objects_kit::{Rig, me};
use fs_settings_layout::{LayoutRefusal, create_fields, read_layout, update_fields};

const T0: i64 = 1_794_823_200_000;
const KIND: &str = "GridLayoutSetting";

async fn rig() -> Rig {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../sheet");
    Rig::open(&root, 1_000_000, T0)
        .await
        .expect("the sheet loads and registers")
}

fn fields(layout: &str) -> Vec<(String, String)> {
    create_fields("net.freesynergy.Tasks", "simple", "task-list", layout).expect("a good record")
}

#[tokio::test]
async fn the_owner_makes_a_record_and_reads_it_and_a_stranger_does_not() {
    let rig = rig().await;
    let owner = me(1);
    let grant = owner.write().unwrap();
    let made = rig
        .host
        .module_write_create(
            KIND,
            &rig.key,
            &fields("size\nversion hidden\n"),
            &grant,
            T0 + 1,
        )
        .await
        .expect("the owner makes the record");
    let row = rig
        .host
        .get(KIND, made.id, &owner)
        .await
        .expect("the owner reads it");
    let stored = row
        .values
        .iter()
        .find(|(name, _)| name == "layout")
        .map(|(_, text)| text.as_str())
        .expect("the layout column");
    // the reader parses again: the stored text is a layout
    assert!(read_layout(stored).is_ok());
    assert_eq!(
        rig.host
            .get(KIND, made.id, &me(2))
            .await
            .unwrap_err()
            .code(),
        "record-unseen"
    );
}

#[tokio::test]
async fn a_text_that_is_no_layout_is_refused_by_name_and_nothing_is_stored() {
    for (text, refusal) in [
        ("Name\n", LayoutRefusal::Unreadable),
        ("a b\n", LayoutRefusal::Unreadable),
        ("a\na hidden\n", LayoutRefusal::Twice),
    ] {
        assert_eq!(
            create_fields("net.freesynergy.Tasks", "simple", "task-list", text).unwrap_err(),
            refusal,
            "{text}"
        );
        assert_eq!(update_fields(text).unwrap_err(), refusal, "{text}");
    }
    let huge = "a".repeat(9 * 1024);
    assert_eq!(update_fields(&huge).unwrap_err(), LayoutRefusal::TooLong);
    assert_eq!(
        create_fields("Tasks!", "simple", "task-list", "a\n").unwrap_err(),
        LayoutRefusal::BadPlace
    );
    assert_eq!(
        read_layout("not a layout!").unwrap_err(),
        LayoutRefusal::Unreadable
    );
    let rig = rig().await;
    let page = rig.host.list(KIND, &me(1), None, 10).await.expect("a list");
    assert_eq!(page.records.len(), 0);
}

#[tokio::test]
async fn a_second_record_for_the_same_place_is_refused_but_another_person_may_have_one() {
    let rig = rig().await;
    let first = me(1);
    let grant = first.write().unwrap();
    rig.host
        .module_write_create(KIND, &rig.key, &fields("a\n"), &grant, T0 + 1)
        .await
        .expect("the first record");
    let second = rig
        .host
        .module_write_create(KIND, &rig.key, &fields("b\n"), &grant, T0 + 2)
        .await
        .expect_err("a second record for the same place");
    assert_eq!(second.code(), "value-taken");
    let second_person = me(2);
    let other = second_person.write().unwrap();
    rig.host
        .module_write_create(KIND, &rig.key, &fields("a\n"), &other, T0 + 3)
        .await
        .expect("another person has a layout for the same place");
}

#[tokio::test]
async fn only_the_owner_resets_and_the_place_never_changes() {
    let rig = rig().await;
    let owner = me(1);
    let grant = owner.write().unwrap();
    let made = rig
        .host
        .module_write_create(KIND, &rig.key, &fields("a\n"), &grant, T0 + 1)
        .await
        .expect("the record");
    let stranger_call = me(2);
    let stranger = stranger_call.write().unwrap();
    assert_eq!(
        rig.host
            .delete(KIND, made.id, made.revision, &stranger, T0 + 2)
            .await
            .unwrap_err()
            .code(),
        "record-unseen"
    );
    // the update word gives the layout only; the place is not a column it can write
    let changed = rig
        .host
        .module_write_update(
            KIND,
            made.id,
            &rig.key,
            made.revision,
            &update_fields("b\n").expect("a layout"),
            &grant,
            T0 + 3,
        )
        .await
        .expect("the owner changes the layout");
    assert!(
        rig.host
            .delete(KIND, made.id, changed.revision, &grant, T0 + 4)
            .await
            .is_ok()
    );
}

#[tokio::test]
async fn an_ai_seat_and_the_generic_words_cannot_write() {
    let rig = rig().await;
    let ai = ai_call(1);
    let ai_grant = ai.write();
    if let Ok(grant) = ai_grant {
        let refused = rig
            .host
            .module_write_create(KIND, &rig.key, &fields("a\n"), &grant, T0 + 1)
            .await
            .expect_err("an AI seat does not write");
        assert_eq!(refused.code(), "actor-not-a-person");
    }
    // the generic create word is not offered for this kind at all
    let person = me(1);
    let grant = person.write().unwrap();
    let refused = rig
        .host
        .create(KIND, &fields("a\n"), &grant, T0 + 2)
        .await
        .expect_err("the generic create does not write the record");
    assert_eq!(refused.code(), "word-not-offered");
}
