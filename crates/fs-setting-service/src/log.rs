//! Where the lines of the service go.
//!
//! Pattern: Strategy (the sink of a line), standard error in a program, a collector in a test.

use std::fmt::Write as _;
use std::sync::Arc;

use fs_kernel_types::coded::Param;

use crate::declared::Refusal;

/// The parameters of a refusal that name a place or a cause, never a value.
const SHOWN: [&str; 5] = ["file", "kind", "cause", "first", "second"];

/// The log of the service: one line per note.
#[derive(Clone)]
pub struct Log(Arc<dyn Fn(&str) + Send + Sync>);

impl Log {
    /// Lines go to `sink`.
    pub fn to(sink: impl Fn(&str) + Send + Sync + 'static) -> Self {
        Self(Arc::new(sink))
    }

    /// Lines go to standard error.
    #[must_use]
    pub fn stderr() -> Self {
        Self::to(|line| eprintln!("{line}"))
    }

    /// Writes `what` as one line of this service.
    pub fn note(&self, what: &str) {
        (self.0)(&format!("fs-setting-service: {what}"));
    }

    /// Writes a refusal as one line: its code and the texts that say where it happened (`file`, `kind`, `cause`, `first`,
    /// `second`). The value of a setting and any other parameter are never written.
    pub fn refusal(&self, why: &Refusal) {
        let mut line = why.clone().erase().name.to_owned();
        for (key, param) in why.params() {
            if let (true, Param::Text(text)) = (SHOWN.contains(&key), param) {
                let _ = write!(line, " {key}={text}");
            }
        }
        self.note(&line);
    }
}

impl std::fmt::Debug for Log {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("Log")
    }
}
