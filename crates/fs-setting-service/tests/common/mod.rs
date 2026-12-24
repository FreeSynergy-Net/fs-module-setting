//! A test folder as installed packages, with owner and rights set (Unix only).

use std::fs;
use std::os::unix::fs::{MetadataExt, PermissionsExt};
use std::path::Path;

use fs_kernel_settings::{Catalog, CatalogPlace, ProgramName, SettingCode};
use fs_kernel_trusted_path::{Owner, SystemPlaces, Trust};
use fs_setting_service::{Declarations, Packages, Refusal};

pub fn program(name: &str) -> fs_kernel_settings::Owner {
    let short = ProgramName::new(name).unwrap();
    fs_kernel_settings::Owner::new(fs_kernel_settings::OwnerKind::Program, short.as_str()).unwrap()
}

pub fn file(entries: &[String]) -> String {
    if entries.is_empty() {
        return "version = \"0.1\"\nsetting = []\n".to_owned();
    }
    format!("version = \"0.1\"\n{}", entries.concat())
}

pub fn mode(path: &Path, mode: u32) {
    fs::set_permissions(path, fs::Permissions::from_mode(mode)).unwrap();
}

/// Writes the file of `name` with the rights a package has, whatever the umask is.
pub fn install(root: &Path, name: &str, text: &str) {
    let path = root.join(name).join(CatalogPlace::FILE);
    let catalog = path.parent().unwrap();
    fs::create_dir_all(catalog).unwrap();
    fs::write(&path, text).unwrap();
    mode(&root.join(name), 0o755);
    mode(catalog, 0o755);
    mode(&path, 0o644);
}

/// `root` is the one system place; the user who runs the test counts as the system.
pub fn source(root: &Path) -> Result<Packages, Refusal> {
    source_in(root, root)
}

/// `system` is the one system place, `programs` the folder of the program packages in it.
#[allow(dead_code)]
pub fn source_in(system: &Path, programs: &Path) -> Result<Packages, Refusal> {
    let me = tempfile::tempdir().unwrap();
    let uid = fs::metadata(me.path()).unwrap().uid();
    let trust = Trust::for_test(vec![Owner::uid(uid)]);
    Packages::within(
        SystemPlaces::for_test(vec![system.to_owned()], trust),
        programs,
    )
}

pub fn packages(root: &Path) -> Declarations {
    let mut all = Declarations::new();
    all.register(Box::new(source(root).unwrap())).unwrap();
    all
}

pub fn code(result: Result<Catalog, Refusal>) -> SettingCode {
    result.expect_err("refused").code()
}
