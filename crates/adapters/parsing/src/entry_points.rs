//! Which functions and methods the runtime or a framework calls by their name (ADR 0151).
//!
//! Nothing in the code uses such a symbol, so "no usage found" says nothing about it. The text of
//! the name is compared, nothing is evaluated.

use codeskimr_domain::SymbolKind;

use crate::manifest::EntryPointRules;

impl EntryPointRules {
    /// Whether a declaration of `kind` and `name` is an entry point; only functions and methods
    /// are (a constructor is reached through its type anyway).
    pub fn marks(&self, kind: SymbolKind, name: &str) -> bool {
        matches!(kind, SymbolKind::Function | SymbolKind::Method)
            && (self.is_fenced(name)
                || self.names.iter().any(|listed| listed == name)
                || self.prefixes.iter().any(|prefix| name.starts_with(prefix)))
    }

    /// Whether the name is a fence, a name, and a fence again, with something in between.
    fn is_fenced(&self, name: &str) -> bool {
        !self.fence.is_empty()
            && name
                .strip_prefix(&self.fence)
                .and_then(|rest| rest.strip_suffix(&self.fence))
                .is_some_and(|inner| !inner.is_empty())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn rules() -> EntryPointRules {
        EntryPointRules {
            fence: "__".to_owned(),
            names: vec!["async_setup_entry".to_owned()],
            prefixes: vec!["async_step_".to_owned()],
        }
    }

    #[test]
    fn fenced_listed_and_prefixed_callables_are_entry_points() {
        let rules = rules();
        for name in [
            "__post_init__",
            "__str__",
            "async_setup_entry",
            "async_step_user",
        ] {
            assert!(rules.marks(SymbolKind::Method, name), "{name}");
        }
        assert!(rules.marks(SymbolKind::Function, "async_setup_entry"));
    }

    #[test]
    fn other_names_and_other_kinds_are_not() {
        let rules = rules();
        for name in ["__mangled", "____", "orphan", "async_setup", "__proto"] {
            assert!(!rules.marks(SymbolKind::Method, name), "{name}");
        }
        assert!(!rules.marks(SymbolKind::Field, "__slots__"));
        assert!(!rules.marks(SymbolKind::Class, "async_step_user"));
        assert!(!EntryPointRules::default().marks(SymbolKind::Method, "__str__"));
    }
}
