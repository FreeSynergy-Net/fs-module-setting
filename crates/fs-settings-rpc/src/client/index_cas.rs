//! The compare-and-set of the profile index: read the index, let the closure change a copy, `replaceIndex(expected, wanted)`;
//! the service answers `index-changed` when somebody else changed it in between, then the next round (at most [`INDEX_ROUNDS`]).
//!
//! Pattern: Proxy (the same one as `port`; this is its `update_index`, one responsibility in its own file).

use crate::Coded;
use crate::IndexFn;

use fs_kernel_settings::{ProfileCode, ProfileSet, SettingCode, keys};

use super::RpcSettingsStore;
use super::worker::CallError;
use crate::wire::{read_index, write_index};

/// Rounds of the compare-and-set of `update_index` before `store-busy`.
pub const INDEX_ROUNDS: usize = 3;

impl RpcSettingsStore {
    pub(super) fn update_index_cas(
        &self,
        f: &mut IndexFn<'_>,
    ) -> Result<ProfileSet<u64>, Coded<SettingCode>> {
        for _ in 0..INDEX_ROUNDS {
            let (current, _) = self.fresh_index()?;
            let mut wanted = current.clone();
            f(&mut wanted).map_err(|p| profile_problem(&p))?;
            let r = self.worker.call(move |l| {
                Box::pin(async move {
                    let mut req = l.store.replace_index_request();
                    {
                        let mut b = req.get();
                        write_index(b.reborrow().init_expected(), &current);
                        write_index(b.init_wanted(), &wanted);
                    }
                    let resp = req.send().promise.await?;
                    Ok::<ProfileSet<u64>, CallError>(read_index(resp.get()?.get_index()?)?)
                })
            });
            self.note(&r, |_| None);
            match r {
                Ok(set) => {
                    self.cache().index = None;
                    return Ok(set);
                }
                Err(e) if e.code() == SettingCode::IndexChanged => {}
                Err(e) => return Err(e),
            }
        }
        Err(Coded::new(SettingCode::StoreBusy)
            .with_text(keys::SOCKET, self.socket.display().to_string()))
    }
}

/// A profile code of the closure as the setting code `profile{cause, name}` (the same shape the stores answer).
pub(crate) fn profile_problem(p: &Coded<ProfileCode>) -> Coded<SettingCode> {
    use fs_kernel_types::coded::{ErrorCode, Param};
    let mut c = Coded::new(SettingCode::Profile).with_text(keys::CAUSE, p.code().as_str());
    for (k, v) in p.params() {
        if let Param::Text(t) = v {
            c = c.with_text(k, t.clone());
        }
    }
    c
}
