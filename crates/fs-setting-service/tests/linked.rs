//! The maker: built and dropped on the module thread (inside a `LocalSet`), without a panic of the database.
#![cfg(all(unix, feature = "maker"))]

use fs_rpc::{OsUserIsPerson, Start};
use fs_setting_service::maker;

#[test]
fn the_maker_builds_and_drops_the_module_in_async() {
    let dir = tempfile::tempdir().unwrap();
    let maker = maker();
    assert_eq!(maker.key(), "settings");
    assert_eq!(maker.needs(), ["person"]);
    let rt = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
        .unwrap();
    tokio::task::LocalSet::new().block_on(&rt, async {
        let made = maker
            .make(Start::new(
                fs_rpc::PrivateDataDir::prepare(&dir.path().join("data")).unwrap(),
                OsUserIsPerson,
            ))
            .await
            .unwrap();
        assert!(made.redeemable().is_none());
        drop(made);
    });
    assert!(dir.path().join("data/settings.db").exists());
}
