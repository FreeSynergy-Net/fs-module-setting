//! `fs-setting-service`: the service of the module setting. Here so far: where the key declarations come from. The ONE
//! responsibility of this part: answer, for ONE program, which keys it declares, and refuse everything that is not its own.
//!
//! Rules: a program gets only keys under `program.<name>.`; the same key from two sources is refused, nothing is merged and no
//! source wins (so no source can weaken `human_only` of another); a program nobody declares for has the empty catalog (nothing of
//! it can be set); whatever cannot be read or understood refuses the whole answer.
//!
//! Not here (yet): socket, doors, owner. Not here ever: storage, and what a setting is (`fs-settings`).
//!
//! Pattern: Strategy in a Registry ([`Declared`] behind [`Declarations`]).

#![deny(missing_docs)]
#![warn(clippy::pedantic)]

mod declarations;
mod declared;
mod packages;

pub use declarations::Declarations;
pub use declared::{Declared, Refusal};
pub use packages::{INSTALLED_FILE, MAX_FILE_BYTES, Packages};
