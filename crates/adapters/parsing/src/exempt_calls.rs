//! The calls whose first string argument only describes (ADR 0149).

use codeskimr_application::config::PREFIX_MARK;

use crate::allowed_literals::AllowedLiterals;

/// What a project takes off the literals of `CHK-101`: calls with a describing first argument and
/// listed numbers and texts (ADR 0149, ADR 0246).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub(crate) struct Exemptions {
    pub(crate) calls: ExemptCalls,
    pub(crate) literals: AllowedLiterals,
}

/// The entries of `conventions.exempt_calls`: the last name of a call, or a prefix ending in `*`.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub(crate) struct ExemptCalls(Vec<String>);

impl ExemptCalls {
    /// The list of a project.
    #[must_use]
    pub(crate) fn new(entries: &[String]) -> Self {
        Self(entries.to_vec())
    }

    /// Whether a call of `name` has a describing first argument.
    #[must_use]
    pub(crate) fn names(&self, name: &str) -> bool {
        self.0
            .iter()
            .any(|entry| match entry.strip_suffix(PREFIX_MARK) {
                Some(prefix) => name.starts_with(prefix),
                None => entry == name,
            })
    }

    /// Whether the list is empty, so that no first argument has to be looked at.
    #[must_use]
    pub(crate) fn is_empty(&self) -> bool {
        self.0.is_empty()
    }
}

#[cfg(test)]
mod tests {
    use super::ExemptCalls;

    fn calls(entries: &[&str]) -> ExemptCalls {
        ExemptCalls::new(
            &entries
                .iter()
                .map(|entry| (*entry).to_owned())
                .collect::<Vec<_>>(),
        )
    }

    #[test]
    fn an_entry_names_one_call_and_a_star_a_prefix() {
        let list = calls(&["t", "ensure*"]);
        assert!(list.names("t"));
        assert!(!list.names("text"));
        assert!(list.names("ensure_name"));
        assert!(list.names("ensure"));
        assert!(!list.names("make_ensure"));
    }

    #[test]
    fn an_empty_list_names_nothing() {
        assert!(calls(&[]).is_empty());
        assert!(!calls(&[]).names("t"));
    }
}
