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
        let names: std::collections::HashMap<_, _> = facts
            .remove(0)
            .symbols
            .into_iter()
            .map(|symbol| (symbol.id, symbol.qualified_name.to_string()))
            .collect();
        let mut calls = Vec::new();
        for reference in &found {
            let at_line = reference.span.start().line == line;
            if at_line && reference.kind == ReferenceKind::Call {
                calls.push((names[&reference.to].clone(), reference.confidence));
            }
        }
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
