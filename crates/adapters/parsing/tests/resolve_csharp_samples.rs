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
    fn a_label_of_a_creation_without_a_type_takes_the_type_from_where_it_stands() {
        // The body of a method that returns `Item` (ADR 0286).
        assert_eq!(targets_at(12, 41).len(), 1);
        assert!(targets_at(12, 41)[0].ends_with("Item.Flag"));
    }

    #[test]
    fn a_label_of_a_creation_whose_type_is_not_known_keeps_every_property_of_that_name() {
        // An argument of a call: the type of the parameter is not looked up.
        assert_eq!(targets_at(20, 45).len(), 2);
    }

    #[test]
    fn a_label_of_a_method_call_names_no_property() {
        assert_eq!(targets_at(14, 37).len(), 0);
    }
}

/// Where a `new(..)` stands tells its type, and a property in front of a member types it (ADR 0286).
#[cfg(test)]
mod target_typed {
    use codeskimr_domain::Confidence;

    /// The qualified names of the properties that the references at `line` (0-based) reach.
    fn reached(line: u32) -> Vec<(String, Confidence)> {
        let (facts, found) = super::sample("target_typed.cs");
        let by_id: std::collections::HashMap<_, _> = facts
            .symbols
            .iter()
            .map(|symbol| (symbol.id, symbol.qualified_name.to_string()))
            .collect();
        let mut names: Vec<(String, Confidence)> = found
            .iter()
            .filter(|r| r.span.start().line == line)
            .filter_map(|r| Some((by_id.get(&r.to)?.clone(), r.confidence)))
            .filter(|(name, _)| !name.ends_with("Notice") && !name.ends_with("Label"))
            .collect();
        names.sort();
        names
    }

    /// Every given line reaches properties of `Notice` only, and with certainty.
    fn all_certain_for_notice(lines: &[u32]) {
        for &line in lines {
            let names = reached(line);
            assert!(!names.is_empty(), "line {line}");
            assert!(
                names.iter().all(|(name, confidence)| {
                    name.starts_with("Shop.Targets.Notice.") && *confidence == Confidence::Certain
                }),
                "line {line}: {names:?}"
            );
        }
    }

    #[test]
    fn the_label_of_a_new_without_type_reaches_the_property_of_the_declared_type() {
        // Every place where the type follows from the body, the return or the declaration.
        all_certain_for_notice(&[13, 14, 15, 16, 17, 18, 19]);
    }

    #[test]
    fn a_creation_in_an_async_method_takes_the_type_inside_the_task() {
        // `Task<Notice>` with a body or a `return` (0-based lines 30 and 31); the type written with
        // its namespace (line 29) is not read.
        all_certain_for_notice(&[30, 31]);
    }

    #[test]
    fn a_member_of_a_type_parameter_keeps_every_candidate() {
        // `Box.Value.Id` where `Value` is a `T`: nothing is known about `T`, so `Id` of every
        // type stays a candidate, including the one of `Item` (line 25).
        let names = reached(25);
        let ids: Vec<&str> = names
            .iter()
            .map(|(name, _)| name.as_str())
            .filter(|name| name.ends_with(".Id"))
            .collect();
        assert!(ids.contains(&"Shop.Targets.Item.Id"), "{ids:?}");
        assert!(ids.contains(&"Shop.Targets.Entry.Id"), "{ids:?}");
    }

    #[test]
    fn a_lambda_parameter_and_a_foreach_variable_take_the_element_type_of_the_collection() {
        // Lambda over a parameter, `foreach` over an array, lambda over a local and a field, and a
        // lambda over a collection of another type (0-based lines 37 to 41; ADR 0293).
        let ids = |line| -> Vec<(String, Confidence)> {
            let mut found: Vec<_> = reached(line)
                .into_iter()
                .filter(|(name, _)| name.ends_with(".Id"))
                .collect();
            found.sort();
            found
        };
        for (line, owner) in [(37, "Entry"), (38, "Entry"), (40, "Entry"), (41, "Other")] {
            let expected = (format!("Shop.Targets.{owner}.Id"), Confidence::Certain);
            assert_eq!(ids(line), [expected], "line {line}");
        }
        // A type parameter as element type keeps every candidate; a collection of an outside type
        // rules the project types out; a generic type that is no collection is not read.
        let all = |line| {
            reached(line)
                .into_iter()
                .filter(|(n, _)| n.ends_with(".Id"))
                .count()
        };
        assert_eq!(all(47), 3, "List<T> in a generic class");
        assert_eq!(all(52), 0, "List<Version>");
        assert_eq!(
            all(53),
            6,
            "Repository<Entry> is no collection (two reads of Id)"
        );
        // Line 39 also reads `Id` of the result of `First(..)`, whose type is not known.
        let first = ("Shop.Targets.Entry.Id".to_owned(), Confidence::Certain);
        assert!(ids(39).contains(&first));
    }

    #[test]
    fn a_property_in_front_of_a_member_gives_its_type() {
        let names = reached(20);
        assert!(
            names
                .iter()
                .any(|(name, _)| name == "Shop.Targets.Entry.Id")
        );
        assert!(
            names
                .iter()
                .all(|(name, _)| name != "Shop.Targets.Other.Id")
        );
    }
}

/// XAML bindings resolved through the class of the page (ADR 0284): two pages whose `Model`
/// properties have types of their own, each type with a property `Title`.
#[cfg(test)]
mod xaml_pages {
    use std::path::Path;

    use codeskimr_application::ports::FileFacts;
    use codeskimr_domain::{Confidence, Reference};

    /// The facts of the three files and the references that the resolver finds in them.
    fn resolved() -> (Vec<FileFacts>, Vec<Reference>) {
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/xaml_pages");
        let files = [
            ("Pages.cs", "csharp"),
            ("OrderPage.xaml", "xaml"),
            ("ListPage.xaml", "xaml"),
            ("Loose.xaml", "xaml"),
            ("Typed.xaml", "xaml"),
        ];
        super::resolving::resolve_mixed(&root.to_string_lossy(), &files)
    }

    /// The qualified names that the references of `file` at `line` (0-based) reach, with their
    /// confidence, for names that end in `.suffix`.
    fn reached(
        (facts, found): &(Vec<FileFacts>, Vec<Reference>),
        file: usize,
        line: u32,
        suffix: &str,
    ) -> Vec<(String, Confidence)> {
        let in_file: Vec<_> = facts[file].pending.iter().map(|p| p.file).collect();
        let file_id = in_file.first().copied();
        let mut names: Vec<(String, Confidence)> = found
            .iter()
            .filter(|r| Some(r.file) == file_id && r.span.start().line == line)
            .filter_map(|r| {
                facts
                    .iter()
                    .flat_map(|f| f.symbols.iter())
                    .find(|s| s.id == r.to)
                    .map(|s| (s.qualified_name.to_string(), r.confidence))
            })
            .filter(|(name, _)| name.ends_with(suffix))
            .collect();
        names.sort_by(|a, b| a.0.cmp(&b.0));
        names
    }

    #[test]
    fn a_binding_reaches_the_property_of_the_type_of_its_own_page() {
        let all = resolved();
        let order = reached(&all, 1, 4, ".Title");
        assert_eq!(
            order,
            [(
                "Shop.Pages.OrderModel.Title".to_owned(),
                Confidence::Certain
            )]
        );
        let list = reached(&all, 2, 4, ".Title");
        assert_eq!(
            list,
            [("Shop.Pages.ListModel.Title".to_owned(), Confidence::Certain)]
        );
    }

    #[test]
    fn the_class_of_the_page_is_not_confused_with_a_namespace_segment_of_its_name() {
        let all = resolved();
        let classes = reached(&all, 1, 0, ".App");
        assert!(classes.is_empty(), "{classes:?}");
        assert_eq!(reached(&all, 1, 0, ".OrderPage").len(), 1);
    }

    #[test]
    fn a_binding_inside_a_template_keeps_every_candidate() {
        let all = resolved();
        assert_eq!(reached(&all, 2, 8, ".Title").len(), 2);
    }

    #[test]
    fn a_name_in_markup_is_a_field_of_the_class_of_the_page() {
        // `x:Name="Caption"` makes a field of `OrderPage`: the read in its code behind reaches
        // that field and no property of another class of the name (ADR 0294).
        let all = resolved();
        let read = reached(&all, 0, 10, ".Caption");
        assert_eq!(
            read,
            [("OrderPage.Caption".to_owned(), Confidence::Certain)]
        );
        let fields: Vec<_> = all
            .0
            .iter()
            .flat_map(|f| f.symbols.iter())
            .filter(|s| s.name.as_str() == "Caption")
            .collect();
        assert!(
            fields
                .iter()
                .all(|s| s.kind != codeskimr_domain::SymbolKind::Field || s.is_entry)
        );
    }

    #[test]
    fn a_name_in_a_template_twice_or_without_a_class_gives_no_further_field() {
        let (facts, _) = resolved();
        let generated = |name: &str| {
            facts
                .iter()
                .flat_map(|f| f.symbols.iter())
                .filter(|s| {
                    s.name.as_str() == name && s.kind == codeskimr_domain::SymbolKind::Field
                })
                .count()
        };
        assert_eq!(
            generated("Caption"),
            1,
            "a name that stands twice counts once"
        );
        assert_eq!(
            generated("Hidden"),
            0,
            "a name in a template belongs to the template"
        );
        assert_eq!(generated("Stray"), 0, "a page without x:Class has no class");
        assert_eq!(
            generated("Header"),
            1,
            "a data type on the root keeps the page"
        );
    }
}

/// Names in markup that are written behind a namespace prefix (ADR 0306): two types of the same
/// name in two namespaces, each reached through its own prefix.
#[cfg(test)]
mod xaml_namespaces {
    use std::path::Path;

    use codeskimr_domain::Confidence;

    /// The qualified names that the references of the page at `line` (0-based) reach with their
    /// confidence, for names that end in `.suffix`.
    fn reached(line: u32, suffix: &str) -> Vec<(String, Confidence)> {
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/xaml_namespaces");
        let files = [("Cards.cs", "csharp"), ("CardPage.xaml", "xaml")];
        let (facts, found) = super::resolving::resolve_mixed(&root.to_string_lossy(), &files);
        let page = facts[1].pending.first().map(|pending| pending.file);
        let mut names: Vec<(String, Confidence)> = found
            .iter()
            .filter(|r| Some(r.file) == page && r.span.start().line == line)
            .filter_map(|r| {
                facts
                    .iter()
                    .flat_map(|f| f.symbols.iter())
                    .find(|s| s.id == r.to)
                    .map(|s| (s.qualified_name.to_string(), r.confidence))
            })
            .filter(|(name, _)| name.ends_with(suffix))
            .collect();
        names.sort_by(|a, b| a.0.cmp(&b.0));
        names
    }

    #[test]
    fn an_element_reaches_the_type_of_the_namespace_that_its_prefix_names() {
        assert_eq!(
            reached(7, ".Card"),
            [("Demo.Alpha.Card".to_owned(), Confidence::Certain)]
        );
        assert_eq!(
            reached(8, ".Card"),
            [("Demo.Beta.Card".to_owned(), Confidence::Certain)]
        );
        assert_eq!(
            reached(10, ".Card"),
            [("Demo.Beta.Card".to_owned(), Confidence::Certain)]
        );
    }

    #[test]
    fn a_namespace_that_the_project_does_not_declare_keeps_every_candidate_as_probable() {
        assert_eq!(
            reached(9, ".Card"),
            [
                ("Demo.Alpha.Card".to_owned(), Confidence::Probable),
                ("Demo.Beta.Card".to_owned(), Confidence::Probable),
            ]
        );
    }

    #[test]
    fn the_class_of_a_page_is_the_type_of_the_namespace_in_front_of_it() {
        assert_eq!(
            reached(0, ".CardPage"),
            [("Demo.Alpha.CardPage".to_owned(), Confidence::Certain)]
        );
    }
}
