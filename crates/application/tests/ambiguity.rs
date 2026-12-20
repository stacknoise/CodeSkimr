//! How many places level 1 could not narrow down (`RES-301`).

#[cfg(test)]
mod tests {
    use codeskimr_application::ports::ReferencePlace;
    use codeskimr_application::resolve::{
        AmbiguousCollector, ambiguity_profile, ambiguous_occurrences,
    };
    use codeskimr_domain::{
        Confidence, FileId, Position, QualifiedName, Reference, ReferenceId, ReferenceKind,
        RelativePath, Span, SymbolId,
    };

    /// A call in file 1 at `line` of the symbol `to`.
    fn call(id: u64, line: u32, to: u64, confidence: Confidence, verified: bool) -> Reference {
        let at = Position { line, column: 0 };
        Reference {
            id: ReferenceId::new(id),
            from: SymbolId::new(1),
            to: SymbolId::new(to),
            file: FileId::new(1),
            span: Span::new(at, at).expect("span"),
            kind: ReferenceKind::Call,
            confidence,
            verified,
        }
    }

    #[test]
    fn a_place_with_several_unchecked_targets_counts_once() {
        let found = [
            call(1, 5, 10, Confidence::Probable, false),
            call(2, 5, 11, Confidence::Probable, false),
            call(3, 5, 12, Confidence::Probable, false),
            call(4, 9, 10, Confidence::Probable, false),
            call(5, 9, 11, Confidence::Probable, false),
        ];
        assert_eq!(ambiguous_occurrences(found.iter()), 2);
    }

    #[test]
    fn single_targets_and_checked_references_are_not_ambiguous() {
        let found = [
            // One probable target only (a global name): not several.
            call(1, 1, 10, Confidence::Probable, false),
            call(2, 2, 10, Confidence::Certain, false),
            // Two targets that level 2 checked.
            call(3, 3, 10, Confidence::Probable, true),
            call(4, 3, 11, Confidence::Probable, true),
        ];
        assert_eq!(ambiguous_occurrences(found.iter()), 0);
    }

    #[test]
    fn targets_of_different_kinds_in_one_place_are_one_place() {
        let mut type_use = call(2, 5, 11, Confidence::Probable, false);
        type_use.kind = ReferenceKind::TypeUse;
        let found = [call(1, 5, 10, Confidence::Probable, false), type_use];
        assert_eq!(ambiguous_occurrences(found.iter()), 1);
    }

    #[test]
    fn the_profile_counts_the_places_and_names_the_most_ambiguous_names() {
        let found = [
            call(1, 5, 10, Confidence::Probable, false),
            call(2, 5, 11, Confidence::Probable, false),
            call(3, 9, 11, Confidence::Probable, false),
            call(4, 9, 12, Confidence::Probable, false),
            call(5, 12, 10, Confidence::Probable, false),
            call(6, 12, 13, Confidence::Probable, false),
            call(7, 20, 14, Confidence::Certain, false),
        ];
        let name = |id: SymbolId| match id.get() {
            10 | 13 => Some("Get".to_owned()),
            11 | 12 => Some("Name".to_owned()),
            _ => None,
        };
        let profile = ambiguity_profile(found.iter(), name, 1);
        assert_eq!((profile.places, profile.total), (3, 4));
        // The count of the warning and the places of the profile are one calculation.
        assert_eq!(profile.places, ambiguous_occurrences(found.iter()));
        // "Get" is the first target of two places, "Name" of one: the more frequent comes first.
        assert_eq!(profile.names, ["Get"]);
    }

    /// A row of the store: the occurrence at `line` of `path`, inside `from`, meaning `to`.
    fn row(path: &str, line: u32, to: &str) -> ReferencePlace {
        let at = Position { line, column: 0 };
        ReferencePlace {
            path: RelativePath::new(path).expect("path"),
            span: Span::new(at, at).expect("span"),
            from: QualifiedName::new("app.run").expect("name"),
            to: QualifiedName::new(to).expect("name"),
        }
    }

    #[test]
    fn rows_of_one_place_make_one_site_and_single_rows_make_none() {
        let mut collector = AmbiguousCollector::new(10);
        for place in [
            row("a.rs", 1, "x.Get"),
            row("a.rs", 1, "y.Get"),
            row("a.rs", 4, "x.Name"),
            row("b.rs", 1, "x.Get"),
            row("b.rs", 1, "y.Get"),
            row("b.rs", 1, "z.Get"),
        ] {
            collector.push(place);
        }
        let found = collector.finish();
        assert_eq!(found.total, 2);
        let counts: Vec<usize> = found.shown.iter().map(|site| site.targets.len()).collect();
        assert_eq!(counts, [2, 3]);
        assert_eq!(found.shown[1].path.as_str(), "b.rs");
    }

    #[test]
    fn the_collector_counts_every_place_but_keeps_only_the_limit() {
        let mut collector = AmbiguousCollector::new(1);
        for line in [1, 2, 3] {
            collector.push(row("a.rs", line, "x.Get"));
            collector.push(row("a.rs", line, "y.Get"));
        }
        let found = collector.finish();
        assert_eq!((found.total, found.shown.len()), (3, 1));
    }
}
