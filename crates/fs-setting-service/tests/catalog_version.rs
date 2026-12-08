//! The installed `catalog/commands.json` says the version of the package: the packager copies the file as it is and the host
//! compares `at_least` of a `requires` against it.
//!
//! Pattern: Contract test - the file is the declaration, the package version of cargo is the truth it has to repeat.

#[test]
fn the_catalog_says_the_package_version() {
    let file: serde_json::Value =
        serde_json::from_str(include_str!("../../../catalog/commands.json")).unwrap();
    assert_eq!(file["version"], env!("CARGO_PKG_VERSION"));
}

/// `fs:provides` of the self-description names the module CONTRACT, never the package version.
#[test]
fn the_self_description_provides_the_contract_version() {
    let file: serde_json::Value =
        serde_json::from_str(include_str!("../../../catalog/commands.json")).unwrap();
    let contract = file["contract_version"].as_str().unwrap();
    let provides = format!("<value key=\"fs:provides\">settings@{contract}</value>");
    assert!(include_str!("../../../metainfo.xml").contains(&provides));
}
