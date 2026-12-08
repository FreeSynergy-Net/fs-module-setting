//! Where the lines of the service go.
//!
//! Pattern: Strategy (the sink of a line), standard error in a program, a collector in a test.

use std::sync::Arc;

use crate::declared::Refusal;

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

    /// Writes the code of a refusal (a code, never a sentence).
    pub fn refusal(&self, why: &Refusal) {
        self.note(why.clone().erase().name.as_ref());
    }
}
