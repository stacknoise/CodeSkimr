//! C# types of one name that differ in their number of type parameters stay apart (ADR 0274).

#[cfg(test)]
mod common;
#[cfg(test)]
mod resolving;

#[cfg(test)]
mod tests {
    use std::path::Path;

    use codeskimr_application::ports::FileFacts;
    use codeskimr_domain::{Reference, SymbolKind};

    /// Analyzes and resolves the sample file of the pack.
    fn resolved() -> (FileFacts, Vec<Reference>) {
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../languages/csharp/tests");
        let (mut facts, found) = super::resolving::resolve_files(
            &root.to_string_lossy(),
            "csharp",
            &["generic_arity.cs"],
        );
        (facts.remove(0), found)
    }

    /// The kinds of the types named `name` that the reference at `(line, column)` (0-based) reaches.
    fn kinds_at(
        (facts, found): &(FileFacts, Vec<Reference>),
        name: &str,
        (line, column): (u32, u32),
    ) -> Vec<SymbolKind> {
        let mut kinds: Vec<SymbolKind> = found
            .iter()
            .filter(|r| r.span.start().line == line && r.span.start().column == column)
            .filter_map(|reference| facts.symbols.iter().find(|s| s.id == reference.to))
            .filter(|target| target.name.as_str() == name && target.kind.is_type())
            .map(|target| target.kind)
            .collect();
        kinds.sort_by_key(|kind| kind.label());
        kinds
    }

    #[test]
    fn the_pack_counts_the_type_parameters_of_types_only() {
        let (facts, _) = resolved();
        let counted = |name: &str, kind: SymbolKind| {
            facts
                .symbols
                .iter()
                .find(|s| s.name.as_str() == name && s.kind == kind)
                .map(|s| s.type_parameters)
        };
        assert_eq!(counted("Box", SymbolKind::Class), Some(Some(0)));
        assert_eq!(counted("Box", SymbolKind::Record), Some(Some(1)));
        assert_eq!(counted("Pair", SymbolKind::Record), Some(Some(2)));
        assert_eq!(counted("Wrap", SymbolKind::Method), Some(None));
    }

    #[test]
    fn a_name_with_type_arguments_reaches_the_generic_type_only() {
        let all = resolved();
        // The return types `Box<T>` (static class and record), the parameter type `Box<T>`,
        // `Box<string> text` and `new Box<int>(2)`.
        for place in [(4, 18), (10, 18), (10, 30), (27, 8), (28, 23)] {
            assert_eq!(
                kinds_at(&all, "Box", place),
                [SymbolKind::Record],
                "{place:?}"
            );
        }
    }

    #[test]
    fn a_bare_name_reaches_the_type_without_type_parameters_only() {
        let all = resolved();
        // `Box.Wrap(1)` in a static class and in the generic record, `nameof(Box)`: the bare name
        // is never `Box<T>`.
        for place in [(11, 35), (22, 18), (23, 26), (27, 27)] {
            assert_eq!(
                kinds_at(&all, "Box", place),
                [SymbolKind::Class],
                "{place:?}"
            );
        }
    }

    #[test]
    fn typeof_counts_the_parameters_of_an_unbound_name() {
        let all = resolved();
        assert_eq!(kinds_at(&all, "Box", (24, 26)), [SymbolKind::Record]);
        assert_eq!(kinds_at(&all, "Box", (25, 28)), [SymbolKind::Record]);
        assert_eq!(kinds_at(&all, "Pair", (26, 26)), [SymbolKind::Record]);
    }

    #[test]
    fn a_name_that_only_a_generic_type_bears_is_kept() {
        // `nameof(Only)` names no type of that arity, but nothing else is meant: no candidate is
        // dropped when that would leave none.
        let all = resolved();
        assert_eq!(kinds_at(&all, "Only", (29, 27)), [SymbolKind::Class]);
    }

    #[test]
    fn a_generic_attribute_never_reaches_the_type_without_type_parameters() {
        // The pack reports no reference for an attribute name at all (level 1), so nothing can be
        // wrongly matched; the test guards that this stays true. `[Marker<int>]` is written on line 38 (0-based 37), `Marker` starts in column 1.
        let (facts, found) = resolved();
        let counts: Vec<Option<u16>> = found
            .iter()
            .filter(|r| r.span.start().line == 37 && r.span.start().column == 1)
            .filter_map(|reference| facts.symbols.iter().find(|s| s.id == reference.to))
            .filter(|target| target.name.as_str() == "Marker")
            .map(|target| target.type_parameters)
            .collect();
        assert_eq!(counts.iter().filter(|count| **count == Some(0)).count(), 0);
    }
}
