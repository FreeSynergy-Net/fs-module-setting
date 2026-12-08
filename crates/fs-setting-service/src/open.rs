//! The checked open: a file below a folder, with no link on the way, judged on what was OPENED (never first looked at and then
//! opened). The one place of it here; it moves into `fs-trusted-path` with OE-0b, then this file goes.
//!
//! Pattern: Adapter (one function over the open of each system).

use std::fs::File;
use std::io::{self, ErrorKind};
use std::path::Path;

/// Why nothing was opened.
pub(crate) enum NotOpened {
    /// Nothing there.
    Missing,
    /// A link, or something that is no folder on the way or no regular file at the end.
    NotRegular,
    /// The system refused.
    Failed(ErrorKind),
}

impl From<io::Error> for NotOpened {
    fn from(e: io::Error) -> Self {
        match e.kind() {
            ErrorKind::NotFound => Self::Missing,
            kind => Self::Failed(kind),
        }
    }
}

/// The regular file `root/parts..`, open for reading. `root` itself must be no link either.
pub(crate) fn regular_file(root: &Path, parts: &[&str]) -> Result<File, NotOpened> {
    let file = below(root, parts)?;
    if file.metadata()?.is_file() {
        Ok(file)
    } else {
        Err(NotOpened::NotRegular)
    }
}

/// Each step is opened relative to the handle of the step before, so a swapped folder cannot lead elsewhere.
#[cfg(unix)]
fn below(root: &Path, parts: &[&str]) -> Result<File, NotOpened> {
    use rustix::fs::{CWD, Mode, OFlags, openat};
    use rustix::io::Errno;

    // `NONBLOCK`: opening a pipe does not wait for a writer.
    let flags =
        OFlags::RDONLY | OFlags::NOFOLLOW | OFlags::CLOEXEC | OFlags::NONBLOCK | OFlags::NOCTTY;
    let refused = |e: Errno| match e {
        Errno::LOOP | Errno::NOTDIR => NotOpened::NotRegular,
        e => io::Error::from(e).into(),
    };
    let mut at = openat(CWD, root, flags | OFlags::DIRECTORY, Mode::empty()).map_err(refused)?;
    for (i, part) in parts.iter().enumerate() {
        let folder = if i + 1 < parts.len() {
            OFlags::DIRECTORY
        } else {
            OFlags::empty()
        };
        at = openat(&at, *part, flags | folder, Mode::empty()).map_err(refused)?;
    }
    Ok(File::from(at))
}

/// Windows has no open relative to a handle here: every step opens the link itself (never its target) and is judged on that
/// handle. Who could swap a step in between is judged by the place check of the caller.
#[cfg(windows)]
fn below(root: &Path, parts: &[&str]) -> Result<File, NotOpened> {
    let mut path = root.to_path_buf();
    let mut at = step(&path, true)?;
    for (i, part) in parts.iter().enumerate() {
        path.push(part);
        at = step(&path, i + 1 < parts.len())?;
    }
    Ok(at)
}

#[cfg(windows)]
fn step(path: &Path, folder: bool) -> Result<File, NotOpened> {
    use std::os::windows::fs::{MetadataExt, OpenOptionsExt};

    const FILE_ATTRIBUTE_REPARSE_POINT: u32 = 0x0000_0400;
    const FILE_FLAG_OPEN_REPARSE_POINT: u32 = 0x0020_0000;
    const FILE_FLAG_BACKUP_SEMANTICS: u32 = 0x0200_0000;

    let file = std::fs::OpenOptions::new()
        .read(true)
        .custom_flags(FILE_FLAG_OPEN_REPARSE_POINT | FILE_FLAG_BACKUP_SEMANTICS)
        .open(path)?;
    let meta = file.metadata()?;
    if meta.file_attributes() & FILE_ATTRIBUTE_REPARSE_POINT != 0 || meta.is_dir() != folder {
        return Err(NotOpened::NotRegular);
    }
    Ok(file)
}
