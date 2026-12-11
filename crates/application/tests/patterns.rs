//! The patterns found in the facts of a snapshot (ADR 0152): types, bases, held types and
//! members are read from symbols and references, and only certain references count.

#[cfg(test)]
mod cases {
    use codeskimr_application::patterns::patterns_of;
    use codeskimr_domain::{
        Confidence, ContentHash, FileId, LanguageId, Loc, Position, QualifiedName, Reference,
        ReferenceId, ReferenceKind, RelativePath, SnapshotId, SourceFile, Span, Symbol, SymbolId,
        SymbolKind, SymbolName, SymbolOrigin,
    };

    fn file(id: u64, path: &str, language: &str) -> SourceFile {
        SourceFile {
            loc: Loc(10),
            syntax_problems: Vec::new(),
            legacy_text: false,
            language: LanguageId::new(language).unwrap(),
            path: RelativePath::new(path).unwrap(),
            snapshot: SnapshotId::new(1),
            content_hash: ContentHash::new("h").unwrap(),
            id: FileId::new(id),
        }
    }

    fn symbol(id: u64, name: &str, kind: SymbolKind, parent: Option<u64>) -> Symbol {
        let at = |line| Position { line, column: 0 };
        Symbol {
            id: SymbolId::new(id),
            file: FileId::new(1),
            kind,
            name: SymbolName::new(name).unwrap(),
            qualified_name: QualifiedName::new(name).unwrap(),
            parent: parent.map(SymbolId::new),
            visibility: None,
            is_static: false,
            span: Span::new(at(0), at(1)).unwrap(),
            signature: None,
            doc: None,
            origin: SymbolOrigin::Syntax,
            is_test: false,
            is_entry: false,
            min_arguments: None,
            max_arguments: None,
            form: codeskimr_domain::CallForm::Member,
        }
    }

    fn reference(
        id: u64,
        from: u64,
        to: u64,
        kind: ReferenceKind,
        confidence: Confidence,
    ) -> Reference {
        Reference {
            id: ReferenceId::new(id),
            from: SymbolId::new(from),
            to: SymbolId::new(to),
            file: FileId::new(1),
            span: Span::new(
                Position { line: 0, column: 0 },
                Position { line: 0, column: 1 },
            )
            .unwrap(),
            kind,
            confidence,
            verified: false,
        }
    }

    /// `Sink` with two implementers and a `Bus` whose method `subscribe` takes a `Sink`.
    fn observer_facts(confidence: Confidence) -> (Vec<Symbol>, Vec<Reference>) {
        let symbols = vec![
            symbol(1, "Sink", SymbolKind::Interface, None),
            symbol(2, "MailSink", SymbolKind::Class, None),
            symbol(3, "AuditSink", SymbolKind::Class, None),
            symbol(4, "Bus", SymbolKind::Class, None),
            symbol(5, "subscribe", SymbolKind::Method, Some(4)),
            symbol(6, "sink", SymbolKind::Parameter, Some(5)),
        ];
        let references = vec![
            reference(1, 2, 1, ReferenceKind::Implement, Confidence::Certain),
            reference(2, 3, 1, ReferenceKind::Implement, Confidence::Certain),
            reference(3, 6, 1, ReferenceKind::TypeUse, confidence),
        ];
        (symbols, references)
    }

    fn judged(languages: &[&str]) -> std::collections::BTreeSet<String> {
        languages
            .iter()
            .map(|language| (*language).to_owned())
            .collect()
    }

    #[test]
    fn a_parameter_of_a_method_counts_for_the_type_that_holds_the_method() {
        let (symbols, references) = observer_facts(Confidence::Certain);
        let out = patterns_of(
            (
                &symbols,
                &[file(1, "src/bus.ts", "typescript")],
                &references,
            ),
            &judged(&["typescript"]),
        );
        let observer: Vec<_> = out
            .places
            .iter()
            .filter(|p| p.pattern == "observer")
            .collect();
        assert_eq!(observer.len(), 4);
        assert!(
            observer
                .iter()
                .any(|p| p.role == "holder" && p.qualified_name == "Bus")
        );
        assert_eq!(out.not_judged, Vec::<String>::new());
        assert!(!out.truncated);
    }

    #[test]
    fn a_guessed_reference_makes_no_place() {
        let (symbols, references) = observer_facts(Confidence::Probable);
        let out = patterns_of(
            (
                &symbols,
                &[file(1, "src/bus.ts", "typescript")],
                &references,
            ),
            &judged(&["typescript"]),
        );
        assert_eq!(out.places, Vec::new());
    }

    #[test]
    fn a_language_without_the_facts_is_named_and_not_judged() {
        let (symbols, references) = observer_facts(Confidence::Certain);
        let out = patterns_of(
            (&symbols, &[file(1, "src/bus.abap", "abap")], &references),
            &judged(&["typescript"]),
        );
        assert_eq!(out.places, Vec::new());
        assert_eq!(out.not_judged, vec!["abap".to_string()]);
    }
}
