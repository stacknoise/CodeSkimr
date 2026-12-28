//! The patterns found in the facts of a snapshot (ADR 0152): types, bases, held types and
//! members are read from symbols and references, and only certain references count.

#[cfg(test)]
mod cases {
    use codeskimr_application::patterns::{patterns_of, patterns_sorted_of};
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
            return_type: None,
            type_parameters: None,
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

    /// `SinkObserver` with a method `notify`, two implementers that replace it and a `Bus` whose method `subscribe` takes a `SinkObserver`.
    fn observer_facts(confidence: Confidence) -> (Vec<Symbol>, Vec<Reference>) {
        let symbols = vec![
            symbol(1, "SinkObserver", SymbolKind::Interface, None),
            symbol(2, "MailSink", SymbolKind::Class, None),
            symbol(3, "AuditSink", SymbolKind::Class, None),
            symbol(4, "Bus", SymbolKind::Class, None),
            symbol(5, "subscribe", SymbolKind::Method, Some(4)),
            symbol(6, "sink", SymbolKind::Parameter, Some(5)),
            symbol(7, "notify", SymbolKind::Method, Some(1)),
            symbol(8, "notify", SymbolKind::Method, Some(2)),
            symbol(9, "notify", SymbolKind::Method, Some(3)),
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
            (&judged(&["typescript"]), &judged(&[])),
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

    /// `Troll` with a method `attack`, `ClubbedTroll` that implements it, replaces `attack` and has
    /// a field whose symbol starts at its name (Java, C#): the type written in front of it is a use
    /// that the extractor assigns to the class. `written` is where the use ends on its line.
    fn field_facts(written_end: u32) -> (Vec<Symbol>, Vec<Reference>) {
        let mut field = symbol(5, "decorated", SymbolKind::Field, Some(3));
        let at = |line, column| Position { line, column };
        field.span = Span::new(at(4, 20), at(4, 29)).unwrap();
        let symbols = troll_symbols(field);
        let mut written = reference(3, 3, 1, ReferenceKind::TypeUse, Confidence::Certain);
        written.span = Span::new(at(4, 14), at(4, written_end)).unwrap();
        let mut references = troll_references();
        references.push(written);
        (symbols, references)
    }

    /// `Troll` with a method `attack` and `ClubbedTroll` with `attack` and one more member.
    fn troll_symbols(member: Symbol) -> Vec<Symbol> {
        vec![
            symbol(1, "Troll", SymbolKind::Interface, None),
            symbol(2, "attack", SymbolKind::Method, Some(1)),
            symbol(3, "ClubbedTroll", SymbolKind::Class, None),
            symbol(4, "attack", SymbolKind::Method, Some(3)),
            member,
        ]
    }

    /// `ClubbedTroll` implements `Troll` and replaces `attack`.
    fn troll_references() -> Vec<Reference> {
        vec![
            reference(1, 3, 1, ReferenceKind::Implement, Confidence::Certain),
            reference(2, 4, 2, ReferenceKind::Override, Confidence::Certain),
        ]
    }

    fn decorators_in(language: &str, symbols: &[Symbol], references: &[Reference]) -> usize {
        patterns_of(
            (symbols, &[file(1, "src/Troll.src", language)], references),
            (&judged(&[language]), &judged(&[])),
        )
        .places
        .iter()
        .filter(|place| place.pattern == "decorator")
        .count()
    }

    fn decorators(symbols: &[Symbol], references: &[Reference]) -> usize {
        decorators_in("java", symbols, references)
    }

    #[test]
    fn the_type_in_front_of_a_field_counts_for_java_only() {
        // The same declaration in C#: a constructor is written there and its parameter counts.
        let (symbols, references) = field_facts(19);
        assert_eq!(decorators_in("csharp", &symbols, &references), 0);
    }

    #[test]
    fn a_type_written_in_front_of_the_name_of_a_field_is_what_the_class_keeps() {
        // `private final Troll decorated;`: the use ends at column 19, the name starts at 20.
        let (symbols, references) = field_facts(19);
        assert_eq!(decorators(&symbols, &references), 2);
    }

    #[test]
    fn a_name_that_does_not_follow_after_one_character_is_not_recognised() {
        // `private final Troll  decorated;` (two spaces): the use ends at 18, the name starts at 20.
        // A known limit that only misses a place and never invents one.
        let (symbols, references) = field_facts(18);
        assert_eq!(decorators(&symbols, &references), 0);
    }

    #[test]
    fn a_type_inside_the_type_of_a_field_is_not_kept_as_the_type_itself() {
        // `private final List<Troll> decorated;`: the use ends before the `>`, at column 17.
        let (symbols, references) = field_facts(17);
        assert_eq!(decorators(&symbols, &references), 0);
    }

    /// `Troll` with a method `attack`, `ClubbedTroll` that implements and replaces it and has a
    /// member of the kind `kind` (a C# property, or a method whose return type is the use).
    fn member_facts(kind: SymbolKind) -> (Vec<Symbol>, Vec<Reference>) {
        let symbols = troll_symbols(symbol(5, "Decorated", kind, Some(3)));
        let mut references = troll_references();
        references.push(reference(
            3,
            5,
            1,
            ReferenceKind::TypeUse,
            Confidence::Certain,
        ));
        (symbols, references)
    }

    #[test]
    fn a_property_of_the_base_type_is_what_the_class_keeps_and_a_method_is_not() {
        // `public Troll Decorated { get; set; }` keeps the instance, `public Troll Decorated()` returns it.
        let (symbols, references) = member_facts(SymbolKind::Property);
        assert_eq!(decorators_in("csharp", &symbols, &references), 2);
        let (symbols, references) = member_facts(SymbolKind::Method);
        assert_eq!(decorators_in("csharp", &symbols, &references), 0);
    }

    #[test]
    fn a_property_is_kept_in_csharp_only() {
        // The parameters of a Java record are its properties and made a tree node a decorator.
        let (symbols, references) = member_facts(SymbolKind::Property);
        assert_eq!(decorators_in("java", &symbols, &references), 0);
    }

    /// `LetterComposite` with two variants and a field of its own type (the list of its children):
    /// the use of the type stands at the class itself (Java) or at a field. `at_method` moves it to
    /// a method, as a method that takes its own type would.
    fn container_facts(at_method: bool) -> (Vec<Symbol>, Vec<Reference>) {
        let symbols = vec![
            symbol(1, "LetterComposite", SymbolKind::Class, None),
            symbol(2, "Word", SymbolKind::Class, None),
            symbol(3, "Sentence", SymbolKind::Class, None),
            symbol(4, "add", SymbolKind::Method, Some(1)),
        ];
        let from = if at_method { 4 } else { 1 };
        let references = vec![
            reference(1, 2, 1, ReferenceKind::Inherit, Confidence::Certain),
            reference(2, 3, 1, ReferenceKind::Inherit, Confidence::Certain),
            reference(3, from, 1, ReferenceKind::TypeUse, Confidence::Certain),
        ];
        (symbols, references)
    }

    fn composites(symbols: &[Symbol], references: &[Reference]) -> usize {
        patterns_of(
            (symbols, &[file(1, "src/Letter.java", "java")], references),
            (&judged(&["java"]), &judged(&[])),
        )
        .places
        .iter()
        .filter(|place| place.pattern == "composite")
        .count()
    }

    #[test]
    fn a_type_that_a_class_uses_for_its_own_children_makes_a_composite() {
        let (symbols, references) = container_facts(false);
        assert_eq!(composites(&symbols, &references), 3);
    }

    #[test]
    fn a_method_that_takes_its_own_type_makes_no_composite() {
        let (symbols, references) = container_facts(true);
        assert_eq!(composites(&symbols, &references), 0);
    }

    #[test]
    fn the_places_can_be_cut_to_the_files_of_one_language() {
        let (symbols, references) = observer_facts(Confidence::Certain);
        let files = [file(1, "src/bus.ts", "typescript")];
        let languages = (&judged(&["typescript"]), &judged(&[]));
        let places = |only: &str| {
            let only = LanguageId::new(only).unwrap();
            patterns_sorted_of(
                (&symbols, &files, &references),
                languages,
                (None, Some(&only)),
            )
            .places
            .len()
        };
        assert_eq!(places("typescript"), 4);
        assert_eq!(places("python"), 0);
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
            (&judged(&["typescript"]), &judged(&[])),
        );
        assert_eq!(out.places, Vec::new());
    }

    #[test]
    fn a_language_without_the_facts_is_named_and_not_judged() {
        let (symbols, references) = observer_facts(Confidence::Certain);
        let out = patterns_of(
            (&symbols, &[file(1, "src/bus.abap", "abap")], &references),
            (&judged(&["typescript"]), &judged(&[])),
        );
        assert_eq!(out.places, Vec::new());
        assert_eq!(out.not_judged, vec!["abap".to_string()]);
    }

    /// A protocol `Rule` with a method `apply`, two classes that have `apply` and name no base, a
    /// `Checkout` whose constructor takes a `Rule` and a `RuleFactory` whose `create` returns one.
    fn protocol_facts() -> (Vec<Symbol>, Vec<Reference>) {
        let symbols = vec![
            symbol(1, "Rule", SymbolKind::Interface, None),
            symbol(2, "apply", SymbolKind::Method, Some(1)),
            symbol(3, "Flat", SymbolKind::Class, None),
            symbol(4, "apply", SymbolKind::Method, Some(3)),
            symbol(5, "Sale", SymbolKind::Class, None),
            symbol(6, "apply", SymbolKind::Method, Some(5)),
            symbol(7, "Checkout", SymbolKind::Class, None),
            symbol(8, "__init__", SymbolKind::Constructor, Some(7)),
            symbol(9, "RuleFactory", SymbolKind::Class, None),
            symbol(10, "create", SymbolKind::Method, Some(9)),
            symbol(11, "make_rule", SymbolKind::Function, None),
        ];
        let references = vec![
            reference(1, 8, 1, ReferenceKind::TypeUse, Confidence::Certain),
            reference(2, 10, 1, ReferenceKind::TypeUse, Confidence::Certain),
            reference(3, 11, 1, ReferenceKind::TypeUse, Confidence::Certain),
        ];
        (symbols, references)
    }

    fn places_of(language_sets: (&[&str], &[&str]), pattern: &str) -> Vec<(String, String)> {
        let (symbols, references) = protocol_facts();
        let out = patterns_of(
            (&symbols, &[file(1, "rules.py", "python")], &references),
            (&judged(language_sets.0), &judged(language_sets.1)),
        );
        out.places
            .into_iter()
            .filter(|p| p.pattern == pattern)
            .map(|p| (p.qualified_name, p.role))
            .collect()
    }

    #[test]
    fn a_class_with_the_methods_of_a_protocol_is_its_variant_in_a_structural_language() {
        let strategy = places_of((&["python"], &["python"]), "strategy");
        assert!(strategy.contains(&("Flat".to_owned(), "variant".to_owned())));
        assert!(strategy.contains(&("Sale".to_owned(), "variant".to_owned())));
        assert!(strategy.contains(&("Checkout".to_owned(), "holder".to_owned())));
        // The factory is not a holder of the rule: it returns it.
        assert!(!strategy.contains(&("RuleFactory".to_owned(), "holder".to_owned())));
    }

    #[test]
    fn a_language_that_is_not_structural_needs_the_declared_base() {
        assert_eq!(places_of((&["python"], &[]), "strategy"), Vec::new());
    }

    #[test]
    fn a_member_that_returns_a_family_makes_a_factory() {
        let factory = places_of((&["python"], &["python"]), "factory-method");
        assert!(factory.contains(&("RuleFactory".to_owned(), "creator".to_owned())));
        assert!(factory.contains(&("Rule".to_owned(), "base".to_owned())));
    }

    #[test]
    fn a_free_function_that_returns_a_family_is_a_factory() {
        let factory = places_of((&["python"], &["python"]), "factory-method");
        assert!(factory.contains(&("make_rule".to_owned(), "creator".to_owned())));
    }
}

#[test]
fn a_sort_by_an_unknown_column_is_refused_and_a_known_one_is_read() {
    use codeskimr_application::compare::CompareSort;
    use codeskimr_application::patterns::place_sort;
    let wanted = |column: &str| CompareSort {
        column: column.to_owned(),
        descending: true,
    };
    let order = vec!["strategy".to_owned()];
    assert_eq!(
        (
            place_sort(Some(&wanted("nonsense")), &order).is_err(),
            place_sort(Some(&wanted("role")), &order).is_ok_and(|sort| sort.is_some()),
            place_sort(None, &order).is_ok_and(|sort| sort.is_none()),
        ),
        (true, true, true)
    );
}
