//! All sources of key declarations together.
//!
//! Pattern: Registry (`fs-kernel-registry`) of [`Declared`] strategies; a new source is one object and one `register` call.

use std::collections::{BTreeMap, BTreeSet};

use fs_kernel_registry::{Refused, Registry};
use fs_kernel_settings::{Catalog, Coded, Owner, SettingCode, SettingKey, keys};

use crate::declared::{Declared, Refusal, own_prefix};
use crate::log::Log;
use crate::packages::Packages;

/// The sources the service asks. Without a source every catalog is empty.
#[derive(Debug, Default)]
pub struct Declarations {
    sources: Registry<dyn Declared>,
}

impl Declarations {
    /// No source yet.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// The sources of an installed system. A folder that is refused is no source: its code is noted once, no other folder
    /// is tried.
    #[must_use]
    pub fn installed(log: &Log) -> Self {
        let mut all = Self::new();
        // The registry is empty here, so the key cannot be taken.
        let _ = all.register(Box::new(Packages::installed(log)));
        all
    }

    /// What every owner a source knows declares, owner by owner, each one whole. An owner whose answer is refused adds
    /// nothing (closed), and its code is noted.
    #[must_use]
    pub fn by_owner(&self, log: &Log) -> Vec<(Owner, Catalog)> {
        let mut owners = BTreeSet::new();
        for source in self.sources.iter() {
            match source.owners() {
                Ok(found) => owners.extend(found),
                Err(why) => log.refusal(&why),
            }
        }
        owners
            .into_iter()
            .filter_map(|owner| match self.declared(&owner) {
                Ok(own) => Some((owner, own)),
                Err(why) => {
                    log.refusal(&why);
                    None
                }
            })
            .collect()
    }

    /// Adds a source under its own key.
    ///
    /// # Errors
    /// The key is empty or taken; nothing changed.
    pub fn register(&mut self, source: Box<dyn Declared>) -> Result<&mut Self, Refused> {
        self.sources.register(source)?;
        Ok(self)
    }

    /// One catalog of what all sources declare for `owner`. The sources are not trusted to keep the name rule: it is checked
    /// here again.
    ///
    /// # Errors
    /// The refusal of a source; `catalog-invalid` (`cause` = `owner`) for a key under another name; `catalog-clash` (`key`,
    /// `first`, `second` = the two sources) for a key two sources declare, even when both say the same.
    pub fn declared(&self, owner: &Owner) -> Result<Catalog, Refusal> {
        let own = own_prefix(owner);
        let mut all = Catalog::new();
        let mut from: BTreeMap<SettingKey, &str> = BTreeMap::new();
        for source in self.sources.iter() {
            for d in source.declared(owner)?.iter() {
                if !d.key.as_str().starts_with(&own) {
                    return Err(Coded::new(SettingCode::CatalogInvalid)
                        .with_text(keys::FILE, source.key())
                        .with_text(keys::CAUSE, "owner")
                        .with_text(keys::KEY, d.key.as_str()));
                }
                if let Some(first) = from.insert(d.key.clone(), source.key()) {
                    return Err(Coded::new(SettingCode::CatalogClash)
                        .with_text(keys::KEY, d.key.as_str())
                        .with_text(keys::FIRST, first)
                        .with_text(keys::SECOND, source.key()));
                }
                all.add(d.clone())?;
            }
        }
        Ok(all)
    }
}
