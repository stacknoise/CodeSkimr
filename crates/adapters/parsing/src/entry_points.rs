//! Which functions and methods the runtime or a framework calls by their name (ADR 0151).
//!
//! Nothing in the code uses such a symbol, so "no usage found" says nothing about it. The text of
//! the name is compared, nothing is evaluated.

use codeskimr_domain::SymbolKind;

use crate::manifest::EntryPointRules;

impl EntryPointRules {
    /// Whether a declaration of `kind` and `name` is an entry point; only functions and methods
    /// are (a constructor is reached through its type anyway). The prefixes count in a test file
    /// only when `test_files_only` is set.
    pub fn marks(&self, kind: SymbolKind, name: &str, in_test_file: bool) -> bool {
        let allowed = if self.members_only {
            matches!(kind, SymbolKind::Method)
        } else {
            matches!(kind, SymbolKind::Function | SymbolKind::Method)
        };
        allowed
            && (self.is_fenced(name)
                || self.names.iter().any(|listed| listed == name)
                || ((in_test_file || !self.test_files_only)
                    && self.prefixes.iter().any(|prefix| name.starts_with(prefix))))
    }

    /// Whether a method or property carries one of the modifier keywords of the pack (ADR 0226).
    pub fn marks_by_modifier(&self, kind: SymbolKind, words: &[&str]) -> bool {
        matches!(kind, SymbolKind::Method | SymbolKind::Property)
            && words
                .iter()
                .any(|word| self.modifiers.iter().any(|listed| listed == word))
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
            ..EntryPointRules::default()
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
            assert!(rules.marks(SymbolKind::Method, name, false), "{name}");
        }
        assert!(rules.marks(SymbolKind::Function, "async_setup_entry", false));
    }

    #[test]
    fn other_names_and_other_kinds_are_not() {
        let rules = rules();
        for name in ["__mangled", "____", "orphan", "async_setup", "__proto"] {
            assert!(!rules.marks(SymbolKind::Method, name, false), "{name}");
        }
        assert!(!rules.marks(SymbolKind::Field, "__slots__", false));
        assert!(!rules.marks(SymbolKind::Class, "async_step_user", false));
        assert!(!EntryPointRules::default().marks(SymbolKind::Method, "__str__", false));
    }

    #[test]
    fn members_only_leaves_free_functions_out() {
        let rules = EntryPointRules {
            names: vec!["render".to_owned()],
            members_only: true,
            ..EntryPointRules::default()
        };
        assert!(rules.marks(SymbolKind::Method, "render", false));
        assert!(!rules.marks(SymbolKind::Function, "render", false));
    }

    #[test]
    fn test_files_only_limits_the_prefixes_to_test_files() {
        let rules = EntryPointRules {
            names: vec!["main".to_owned()],
            prefixes: vec!["Test".to_owned()],
            test_files_only: true,
            ..EntryPointRules::default()
        };
        assert!(rules.marks(SymbolKind::Function, "TestX", true));
        assert!(!rules.marks(SymbolKind::Function, "Testimonial", false));
        assert!(rules.marks(SymbolKind::Function, "main", false));
    }

    #[test]
    fn a_listed_modifier_marks_methods_and_properties_only() {
        let rules = EntryPointRules {
            modifiers: vec!["override".to_owned()],
            ..EntryPointRules::default()
        };
        assert!(rules.marks_by_modifier(SymbolKind::Method, &["public", "override"]));
        assert!(rules.marks_by_modifier(SymbolKind::Property, &["override"]));
        assert!(!rules.marks_by_modifier(SymbolKind::Method, &["static"]));
        assert!(!rules.marks_by_modifier(SymbolKind::Class, &["override"]));
    }
}
