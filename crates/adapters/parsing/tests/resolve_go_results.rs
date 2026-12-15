//! The return type of a callable gives the type of a call result in Go (ADR 0231).

#[cfg(test)]
mod common;
#[cfg(test)]
mod resolving;

#[cfg(test)]
mod tests {
    use std::path::Path;

    use codeskimr_domain::{Confidence, ReferenceKind};

    /// The `(qualified name of the target, confidence)` of every call written on `line`.
    fn calls_on(line: u32) -> Vec<(String, Confidence)> {
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../languages/go/tests");
        let (mut facts, found) =
            super::resolving::resolve_files(&root.to_string_lossy(), "go", &["results.go"]);
        let facts = facts.remove(0);
        let mut calls: Vec<_> = found
            .iter()
            .filter(|r| r.kind == ReferenceKind::Call && r.span.start().line == line)
            .filter_map(|r| {
                let target = facts.symbols.iter().find(|s| s.id == r.to)?;
                Some((target.qualified_name.to_string(), r.confidence))
            })
            .collect();
        calls.sort();
        calls
    }

    #[test]
    fn a_call_on_the_result_of_a_call_is_found_in_the_returned_type() {
        // `c.Flags().Has()`: `Flags` returns `*Flags`, so `Has` is the one of `Flags`, not of `Other`.
        let calls = calls_on(32);
        let has: Vec<_> = calls
            .iter()
            .filter(|(name, _)| name.ends_with(".Has"))
            .collect();
        assert_eq!(has.len(), 1, "{calls:?}");
        assert!(has[0].0.ends_with("Flags.Has"), "{calls:?}");
        assert_eq!(has[0].1, Confidence::Certain);
    }

    #[test]
    fn a_local_that_holds_a_call_result_has_the_returned_type() {
        // `x := NewCmd()` then `x.Flags()`: the method of `Cmd`.
        let calls = calls_on(34);
        assert_eq!(calls.len(), 1, "{calls:?}");
        assert!(calls[0].0.ends_with("Cmd.Flags"), "{calls:?}");
    }
}
