//! The check of the plain-mapping golden tests (ADR 0160), shared by the languages that have them.

use std::collections::HashMap;

use codeskimr_domain::SymbolCounts;

use super::support::body;

/// Asserts for every `(name, plain)` that the callable has steps and that its body is a plain
/// mapping (`plain`) or not (ADR 0160).
pub fn assert_plain_mappings(counts: &HashMap<String, SymbolCounts>, cases: &[(&str, bool)]) {
    for (name, plain) in cases {
        let found = body(counts, name);
        assert!(found.steps > 0, "{name} has no step");
        assert_eq!(found.plain_body, Some(*plain), "{name}");
    }
}
