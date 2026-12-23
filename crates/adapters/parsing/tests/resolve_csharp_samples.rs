//! C# samples whose references the resolver must keep apart: types of one name that differ in their
//! type parameters (ADR 0274) and the labels of named arguments (ADR 0276).

#[cfg(test)]
mod common;
#[cfg(test)]
mod resolving;

/// Analyzes and resolves one sample file of the C# pack.
#[cfg(test)]
fn sample(
    file: &str,
) -> (
    codeskimr_application::ports::FileFacts,
    Vec<codeskimr_domain::Reference>,
) {
    let root =
        std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../languages/csharp/tests");
    let (mut facts, found) = resolving::resolve_files(&root.to_string_lossy(), "csharp", &[file]);
    (facts.remove(0), found)
}

#[cfg(test)]
mod generics {
    use codeskimr_application::ports::FileFacts;
    use codeskimr_domain::{Reference, SymbolKind};

    /// Analyzes and resolves the sample file of the pack.
    fn resolved() -> (FileFacts, Vec<Reference>) {
        super::sample("generic_arity.cs")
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

#[cfg(test)]
mod named_arguments {
    use codeskimr_application::ports::FileFacts;
    use codeskimr_domain::Reference;

    /// Analyzes and resolves the sample file of the pack.
    fn resolved() -> (FileFacts, Vec<Reference>) {
        super::sample("named_arguments.cs")
    }

    /// The qualified names of the symbols that the reference at `(line, column)` (0-based) reaches.
    fn targets_at(line: u32, column: u32) -> Vec<String> {
        let (facts, found) = resolved();
        let mut names: Vec<String> = found
            .iter()
            .filter(|r| r.span.start().line == line && r.span.start().column == column)
            .filter_map(|reference| facts.symbols.iter().find(|s| s.id == reference.to))
            .map(|target| target.qualified_name.as_str().to_owned())
            .collect();
        names.sort();
        names
    }

    #[test]
    fn a_label_of_a_typed_creation_reaches_the_property_of_that_type() {
        assert_eq!(targets_at(8, 44).len(), 1);
        assert!(targets_at(8, 44)[0].ends_with("Item.Flag"));
        assert_eq!(targets_at(10, 46).len(), 1);
        assert!(targets_at(10, 46)[0].ends_with("Entry.Flag"));
    }

    #[test]
    fn a_label_of_a_creation_without_a_type_keeps_every_property_of_that_name() {
        assert_eq!(targets_at(12, 41).len(), 2);
    }

    #[test]
    fn a_label_of_a_method_call_names_no_property() {
        assert_eq!(targets_at(14, 37).len(), 0);
    }
}
