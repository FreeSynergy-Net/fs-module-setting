//! What a page was asked for: all settings, one owner or area, or one record.
//!
//! Pattern: Specification ([`SettingScope::covers`]) as a Value Object - the text of the wire is parsed once, here.

use fs_settings::SettingKey;

/// The longest key there is, so the longest scope.
const MAX: usize = 96;

/// `""` = all owners; a dotted prefix at a dot boundary (`program.tasks`, `fs.look`) = that owner or area; a full key =
/// exactly that one record.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(crate) struct SettingScope(String);

impl SettingScope {
    /// `None`: the text is no scope (dot-separated words of `a-z`, `0-9`, `-`).
    pub(crate) fn parse(text: &str) -> Option<Self> {
        let word = |w: &str| {
            !w.is_empty()
                && w.bytes()
                    .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-')
        };
        (text.is_empty() || (text.len() <= MAX && text.split('.').all(word)))
            .then(|| Self(text.to_owned()))
    }

    /// Is `key` in what was asked?
    pub(crate) fn covers(&self, key: &SettingKey) -> bool {
        self.0.is_empty()
            || key
                .as_str()
                .strip_prefix(&self.0)
                .is_some_and(|rest| rest.is_empty() || rest.starts_with('.'))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_scope_covers_at_dot_boundaries_only() {
        let key = SettingKey::parse("program.tasks.week-start").unwrap();
        for yes in ["", "program", "program.tasks", "program.tasks.week-start"] {
            assert!(SettingScope::parse(yes).unwrap().covers(&key), "{yes}");
        }
        for no in ["program.task", "program.tasks.week", "fs"] {
            assert!(!SettingScope::parse(no).unwrap().covers(&key), "{no}");
        }
        for bad in [".", "program.", "Program", "a b", "a..b"] {
            assert_eq!(SettingScope::parse(bad), None, "{bad}");
        }
    }
}
