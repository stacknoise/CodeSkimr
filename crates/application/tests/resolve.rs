//! Tests of the level-1 reference resolver (blueprint 9.2) on a small symbol table.

#[cfg(test)]
mod tests {
    use std::collections::{HashMap, HashSet};

    use codeskimr_application::cancel::CancelToken;
    use codeskimr_application::ids::IdSequence;
    use codeskimr_application::ports::{
        PendingReference, Reach, Receiver, ReferenceResolver, Resolution,
    };
    use codeskimr_application::resolve::ScopedResolver;
    use codeskimr_domain::{
        Confidence, FileId, Position, QualifiedName, Reference, ReferenceKind, Span, Symbol,
        SymbolId, SymbolKind, SymbolName,
    };

    /// A symbol table that is built symbol by symbol; ids are handed out in order.
    #[derive(Default)]
    struct Table {
        symbols: Vec<Symbol>,
    }

    impl Table {
        /// A namespace with one class `Tool` in it.
        fn add_tool(&mut self, namespace: &str, file: u64) -> (SymbolId, SymbolId) {
            let outer = self.add(SymbolKind::Namespace, namespace, None, file);
            let class = format!("{namespace}.Tool");
            (
                outer,
                self.add(SymbolKind::Class, &class, Some(outer), file),
            )
        }

        /// A class `Shop.Fancy` with a method `Print`.
        fn add_fancy(&mut self) -> (SymbolId, SymbolId) {
            let class = self.add(SymbolKind::Class, "Shop.Fancy", None, 5);
            (
                class,
                self.add(SymbolKind::Method, "Shop.Fancy.Print", Some(class), 5),
            )
        }

        fn add(
            &mut self,
            kind: SymbolKind,
            qualified: &str,
            parent: Option<SymbolId>,
            file: u64,
        ) -> SymbolId {
            let id = SymbolId::new(u64::try_from(self.symbols.len()).expect("small") + 1);
            let name = qualified.rsplit('.').next().expect("name");
            let position = Position { line: 0, column: 0 };
            self.symbols.push(Symbol {
                is_test: false,
                is_entry: false,
                min_arguments: None,
                max_arguments: None,
                form: codeskimr_domain::CallForm::Member,
                return_type: None,
                type_parameters: None,
                id,
                file: FileId::new(file),
                kind,
                name: SymbolName::new(name).expect("name"),
                qualified_name: QualifiedName::new(qualified).expect("qualified"),
                parent,
                visibility: None,
                is_static: false,
                span: Span::new(position, position).expect("span"),
                signature: None,
                doc: None,
                origin: codeskimr_domain::SymbolOrigin::Syntax,
            });
            id
        }
    }

    fn occurrence(
        from: SymbolId,
        file: u64,
        kind: ReferenceKind,
        target: &str,
    ) -> PendingReference {
        let position = Position { line: 1, column: 1 };
        PendingReference {
            arguments: None,
            type_arguments: None,
            from,
            file: FileId::new(file),
            span: Span::new(position, position).expect("span"),
            kind,
            target: QualifiedName::new(target).expect("target"),
            receiver: None,
        }
    }

    fn typed(mut pending: PendingReference, type_name: &str) -> PendingReference {
        pending.receiver = Some(Receiver::Typed(
            QualifiedName::new(type_name).expect("type"),
        ));
        pending
    }

    fn resolve(table: &Table, pending: &[PendingReference]) -> Vec<Reference> {
        resolve_with_tests(table, pending, &HashSet::new())
    }

    fn resolve_with_tests(
        table: &Table,
        pending: &[PendingReference],
        test_files: &HashSet<FileId>,
    ) -> Vec<Reference> {
        resolution(table, pending, test_files).references
    }

    fn resolution(
        table: &Table,
        pending: &[PendingReference],
        test_files: &HashSet<FileId>,
    ) -> Resolution {
        ScopedResolver::default()
            .resolve(
                &table.symbols,
                pending,
                &Reach {
                    test_files: test_files.clone(),
                    ..Reach::default()
                },
                (&IdSequence::starting_at(1000), &CancelToken::new()),
            )
            .expect("resolves")
    }

    fn of_kind(references: &[Reference], kind: ReferenceKind) -> Vec<SymbolId> {
        references
            .iter()
            .filter(|reference| reference.kind == kind)
            .map(|reference| reference.to)
            .collect()
    }

    fn targets(references: &[Reference]) -> Vec<SymbolId> {
        references.iter().map(|reference| reference.to).collect()
    }

    /// `Shop` with `IPrinter`/`Printer` (both with `Print`) and `Order` with `Save`.
    struct Shop {
        table: Table,
        interface_print: SymbolId,
        printer: SymbolId,
        printer_print: SymbolId,
        order: SymbolId,
        save: SymbolId,
    }

    fn shop() -> Shop {
        let mut table = Table::default();
        let shop = table.add(SymbolKind::Namespace, "Shop", None, 1);
        let interface = table.add(SymbolKind::Interface, "Shop.IPrinter", Some(shop), 1);
        let interface_print = table.add(
            SymbolKind::Method,
            "Shop.IPrinter.Print",
            Some(interface),
            1,
        );
        let printer = table.add(SymbolKind::Class, "Shop.Printer", Some(shop), 1);
        let printer_print = table.add(SymbolKind::Method, "Shop.Printer.Print", Some(printer), 1);
        let order = table.add(SymbolKind::Class, "Shop.Order", Some(shop), 2);
        let save = table.add(SymbolKind::Method, "Shop.Order.Save", Some(order), 2);
        Shop {
            table,
            interface_print,
            printer,
            printer_print,
            order,
            save,
        }
    }

    #[test]
    fn a_type_of_the_same_namespace_is_certain() {
        let shop = shop();
        let found = resolve(
            &shop.table,
            &[occurrence(shop.save, 2, ReferenceKind::TypeUse, "Printer")],
        );
        assert_eq!(targets(&found), [shop.printer]);
        assert_eq!(found[0].confidence, Confidence::Certain);
    }

    #[test]
    fn a_member_of_the_enclosing_type_is_certain() {
        let shop = shop();
        let found = resolve(
            &shop.table,
            &[occurrence(shop.save, 2, ReferenceKind::Call, "Save")],
        );
        assert_eq!(targets(&found), [shop.save]);
        assert_eq!(found[0].confidence, Confidence::Certain);
    }

    #[test]
    fn uses_in_a_test_file_are_test_references_and_imports_stay_imports() {
        let mut shop = shop();
        let (elsewhere, tool) = shop.table.add_tool("Elsewhere", 3);
        let uses = [
            (2, ReferenceKind::Import, "Elsewhere"),
            (2, ReferenceKind::TypeUse, "Tool"),
            (2, ReferenceKind::Call, "Tool"),
            (7, ReferenceKind::TypeUse, "Tool"),
        ];
        let pending: Vec<_> = uses
            .iter()
            .map(|&(file, kind, name)| occurrence(shop.save, file, kind, name))
            .collect();
        let tests = HashSet::from([FileId::new(2)]);
        let found = resolve_with_tests(&shop.table, &pending, &tests);
        let kinds: Vec<_> = found.iter().map(|r| (r.to, r.file, r.kind)).collect();
        assert!(kinds.contains(&(elsewhere, FileId::new(2), ReferenceKind::Import)));
        assert!(kinds.contains(&(tool, FileId::new(2), ReferenceKind::Test)));
        // The same name in a file that is no test file keeps its kind.
        assert!(kinds.contains(&(tool, FileId::new(7), ReferenceKind::TypeUse)));
        assert!(!kinds.contains(&(tool, FileId::new(2), ReferenceKind::TypeUse)));
    }

    #[test]
    fn a_name_that_only_matches_globally_is_probable() {
        let mut shop = shop();
        let (_, tool) = shop.table.add_tool("Elsewhere", 3);
        let found = resolve(
            &shop.table,
            &[occurrence(shop.save, 2, ReferenceKind::TypeUse, "Tool")],
        );
        assert_eq!(targets(&found), [tool]);
        assert_eq!(found[0].confidence, Confidence::Probable);
    }

    #[test]
    fn a_helper_of_a_test_file_is_no_target_of_a_file_that_is_no_test_file() {
        let mut shop = shop();
        let (_, tool) = shop.table.add_tool("Elsewhere", 3);
        let tests = HashSet::from([FileId::new(3), FileId::new(4)]);
        let from_production = [occurrence(shop.save, 2, ReferenceKind::TypeUse, "Tool")];
        let found = resolve_with_tests(&shop.table, &from_production, &tests);
        assert_eq!(targets(&found), []);
        // A test file may use the helper, and so may the file that declares it.
        for file in [3, 4] {
            let from_test = [occurrence(shop.save, file, ReferenceKind::TypeUse, "Tool")];
            let found = resolve_with_tests(&shop.table, &from_test, &tests);
            assert_eq!(targets(&found), [tool]);
        }
    }

    /// Marks a symbol of the table as a test of its file (ADR 0141).
    fn mark_test(table: &mut Table, symbol: SymbolId) {
        let index = usize::try_from(symbol.get() - 1).expect("small");
        table.symbols[index].is_test = true;
    }

    #[test]
    fn a_use_from_a_symbol_marked_as_test_is_a_test_reference() {
        let mut shop = shop();
        let (_, tool) = shop.table.add_tool("Elsewhere", 3);
        mark_test(&mut shop.table, shop.save);
        let from_marked = [occurrence(shop.save, 7, ReferenceKind::TypeUse, "Tool")];
        let found = resolve(&shop.table, &from_marked);
        let kinds: Vec<_> = found.iter().map(|r| (r.to, r.kind)).collect();
        assert_eq!(kinds, [(tool, ReferenceKind::Test)]);
    }

    #[test]
    fn a_symbol_marked_as_test_is_no_target_of_production_code() {
        let mut shop = shop();
        let (_, tool) = shop.table.add_tool("Elsewhere", 3);
        mark_test(&mut shop.table, tool);
        let from_production = [occurrence(shop.save, 2, ReferenceKind::TypeUse, "Tool")];
        assert_eq!(targets(&resolve(&shop.table, &from_production)), []);
    }

    #[test]
    fn an_import_makes_the_name_certain() {
        let mut shop = shop();
        let (elsewhere, tool) = shop.table.add_tool("Elsewhere", 3);
        let pending = [
            occurrence(shop.save, 2, ReferenceKind::Import, "Elsewhere"),
            occurrence(shop.save, 2, ReferenceKind::TypeUse, "Tool"),
        ];
        let found = resolve(&shop.table, &pending);
        assert_eq!(targets(&found), [elsewhere, tool]);
        assert!(found.iter().all(|r| r.confidence == Confidence::Certain));
    }

    #[test]
    fn several_candidates_are_all_probable() {
        let mut shop = shop();
        let (_, first) = shop.table.add_tool("One", 3);
        let (_, second) = shop.table.add_tool("Two", 4);
        let found = resolve(
            &shop.table,
            &[occurrence(shop.save, 2, ReferenceKind::TypeUse, "Tool")],
        );
        assert_eq!(targets(&found), [first, second]);
        assert!(found.iter().all(|r| r.confidence == Confidence::Probable));
    }

    /// `Tool` and `Tool<T>` side by side, the use in `Shop.Order.Save`; the number of type
    /// parameters of each is `parameters` (ADR 0274).
    fn generic_tools(parameters: [Option<u16>; 2]) -> (Shop, [SymbolId; 2]) {
        let mut shop = shop();
        let (_, plain) = shop.table.add_tool("One", 3);
        let (_, generic) = shop.table.add_tool("Two", 4);
        for (id, count) in [plain, generic].into_iter().zip(parameters) {
            let symbol = shop
                .table
                .symbols
                .iter_mut()
                .find(|symbol| symbol.id == id)
                .expect("tool");
            symbol.type_parameters = count;
        }
        (shop, [plain, generic])
    }

    fn type_use_with(shop: &Shop, type_arguments: Option<u16>) -> Vec<SymbolId> {
        let mut pending = occurrence(shop.save, 2, ReferenceKind::TypeUse, "Tool");
        pending.type_arguments = type_arguments;
        targets(&resolve(&shop.table, &[pending]))
    }

    #[test]
    fn type_arguments_tell_a_generic_type_from_one_of_the_same_name() {
        let (shop, [plain, generic]) = generic_tools([Some(0), Some(1)]);
        assert_eq!(type_use_with(&shop, Some(1)), [generic]);
        assert_eq!(type_use_with(&shop, Some(0)), [plain]);
    }

    #[test]
    fn a_name_without_a_count_or_a_type_without_one_is_not_ruled_out() {
        let (shop, [plain, generic]) = generic_tools([Some(0), Some(1)]);
        assert_eq!(type_use_with(&shop, None), [plain, generic]);
        // A type of unknown arity stays a candidate; one that is known to differ goes.
        let (unknown, [plain, generic]) = generic_tools([Some(0), None]);
        assert_eq!(type_use_with(&unknown, Some(0)), [plain, generic]);
        assert_eq!(type_use_with(&unknown, Some(1)), [generic]);
    }

    #[test]
    fn no_candidate_is_dropped_when_none_would_be_left() {
        let (shop, [plain, generic]) = generic_tools([Some(2), Some(1)]);
        assert_eq!(type_use_with(&shop, Some(0)), [plain, generic]);
    }

    #[test]
    fn a_base_type_that_is_an_interface_is_implemented() {
        let shop = shop();
        let pending = [occurrence(
            shop.printer,
            1,
            ReferenceKind::Inherit,
            "IPrinter",
        )];
        let found = resolve(&shop.table, &pending);
        assert_eq!(found[0].kind, ReferenceKind::Implement);
    }

    #[test]
    fn a_call_through_an_interface_reaches_every_implementation() {
        let shop = shop();
        let pending = [
            occurrence(shop.printer, 1, ReferenceKind::Inherit, "IPrinter"),
            typed(
                occurrence(shop.save, 2, ReferenceKind::Call, "Print"),
                "IPrinter",
            ),
        ];
        let found = resolve(&shop.table, &pending);
        let calls: Vec<&Reference> = found
            .iter()
            .filter(|r| r.kind == ReferenceKind::Call)
            .collect();
        assert_eq!(
            calls.iter().map(|r| r.to).collect::<Vec<_>>(),
            [shop.interface_print, shop.printer_print]
        );
        assert!(calls.iter().all(|r| r.confidence == Confidence::Probable));
    }

    #[test]
    fn a_call_on_a_class_receiver_is_certain() {
        let shop = shop();
        let pending = [typed(
            occurrence(shop.save, 2, ReferenceKind::Call, "Print"),
            "Printer",
        )];
        let found = resolve(&shop.table, &pending);
        assert_eq!(targets(&found), [shop.printer_print]);
        assert_eq!(found[0].confidence, Confidence::Certain);
    }

    #[test]
    fn a_member_of_an_outside_type_is_not_taken_for_a_project_symbol() {
        let shop = shop();
        let pending = [typed(
            occurrence(shop.save, 2, ReferenceKind::Call, "Print"),
            "TextWriter",
        )];
        assert_eq!(
            targets(&resolve(&shop.table, &pending)),
            Vec::<SymbolId>::new()
        );
    }

    #[test]
    fn an_inherited_member_is_found_through_the_base_type() {
        let mut shop = shop();
        let helper = shop.table.add(
            SymbolKind::Method,
            "Shop.Printer.Flush",
            Some(shop.printer),
            1,
        );
        let pending = [
            occurrence(shop.order, 2, ReferenceKind::Inherit, "Printer"),
            occurrence(shop.save, 2, ReferenceKind::Call, "Flush"),
        ];
        let mut with_own = pending.to_vec();
        with_own[1].receiver = Some(Receiver::Own);
        let found = resolve(&shop.table, &with_own);
        let call: Vec<&Reference> = found
            .iter()
            .filter(|r| r.kind == ReferenceKind::Call)
            .collect();
        assert_eq!(call.len(), 1);
        assert_eq!(
            (call[0].to, call[0].confidence),
            (helper, Confidence::Certain)
        );
    }

    #[test]
    fn an_override_points_to_the_base_member_and_not_to_itself() {
        let mut shop = shop();
        let (derived, fancy_print) = shop.table.add_fancy();
        let pending = [
            occurrence(derived, 5, ReferenceKind::Inherit, "Printer"),
            occurrence(fancy_print, 5, ReferenceKind::Override, "Print"),
        ];
        let found = resolve(&shop.table, &pending);
        let overrides: Vec<&Reference> = found
            .iter()
            .filter(|r| r.kind == ReferenceKind::Override)
            .collect();
        assert_eq!(
            overrides.iter().map(|r| r.to).collect::<Vec<_>>(),
            [shop.printer_print]
        );
    }

    #[test]
    fn a_name_in_a_value_position_that_is_a_type_is_a_type_use() {
        let shop = shop();
        let found = resolve(
            &shop.table,
            &[occurrence(shop.save, 2, ReferenceKind::Read, "Printer")],
        );
        assert_eq!(
            (found[0].to, found[0].kind),
            (shop.printer, ReferenceKind::TypeUse)
        );
    }

    /// The targets of a read of `Crumb` from `Order.Save` when the project also declares one
    /// symbol of that name for each of `kinds`.
    fn read_of_crumb(kinds: &[SymbolKind]) -> (Vec<SymbolId>, Vec<SymbolId>) {
        let mut shop = shop();
        let declared: Vec<SymbolId> = kinds
            .iter()
            .map(|kind| shop.table.add(*kind, "Shop.Crumb", None, 1))
            .collect();
        let found = resolve(
            &shop.table,
            &[occurrence(shop.save, 2, ReferenceKind::Read, "Crumb")],
        );
        (declared, targets(&found))
    }

    #[test]
    fn a_name_in_a_value_position_prefers_a_function_to_an_interface_of_the_same_name() {
        // `<Crumb />` with `function Crumb` and `interface Crumb` (issue #611, point 2): an
        // interface has no value, so the function is the target.
        let (declared, found) = read_of_crumb(&[SymbolKind::Interface, SymbolKind::Function]);
        assert_eq!(found, [declared[1]]);
    }

    #[test]
    fn a_name_in_a_value_position_still_reaches_a_type_that_has_no_value_if_nothing_else_is_there()
    {
        for kind in [
            SymbolKind::Interface,
            SymbolKind::Trait,
            SymbolKind::TypeAlias,
        ] {
            let (declared, found) = read_of_crumb(&[kind]);
            assert_eq!(found, declared);
        }
    }

    #[test]
    fn a_class_and_a_function_of_the_same_name_keep_their_order_in_a_value_position() {
        let (declared, found) = read_of_crumb(&[SymbolKind::Function, SymbolKind::Class]);
        assert_eq!(found, [declared[1]]);
    }

    /// The targets of a call of `Add` with `given` arguments (`None`: not counted) from
    /// `Order.Save`, when the project has overloads `Add` with the argument ranges `ranges`.
    fn call_of_add(
        ranges: &[(Option<u16>, Option<u16>)],
        given: Option<u16>,
    ) -> (Vec<SymbolId>, Vec<Reference>) {
        let mut shop = shop();
        let overloads: Vec<SymbolId> = ranges
            .iter()
            .map(|(fewest, most)| {
                let id = shop
                    .table
                    .add(SymbolKind::Method, "Shop.Order.Add", Some(shop.order), 2);
                let symbol = shop.table.symbols.last_mut().expect("added");
                symbol.min_arguments = *fewest;
                symbol.max_arguments = *most;
                id
            })
            .collect();
        let mut call = occurrence(shop.save, 2, ReferenceKind::Call, "Add");
        call.arguments = given;
        (overloads, resolve(&shop.table, &[call]))
    }

    #[test]
    fn a_call_reaches_only_the_overloads_that_take_its_number_of_arguments() {
        let ranges = [(Some(1), Some(1)), (Some(2), Some(2)), (Some(1), Some(3))];
        let (overloads, found) = call_of_add(&ranges, Some(2));
        assert_eq!(targets(&found), [overloads[1], overloads[2]]);
    }

    #[test]
    fn one_fitting_overload_is_the_certain_target() {
        let ranges = [(Some(1), Some(1)), (Some(2), Some(2))];
        let (overloads, found) = call_of_add(&ranges, Some(2));
        assert_eq!(targets(&found), [overloads[1]]);
        assert_eq!(found[0].confidence, Confidence::Certain);
    }

    #[test]
    fn a_call_that_no_overload_takes_keeps_all_of_them() {
        let ranges = [(Some(1), Some(1)), (Some(2), Some(2))];
        let (overloads, found) = call_of_add(&ranges, Some(5));
        assert_eq!(targets(&found), overloads);
    }

    #[test]
    fn an_uncounted_call_and_an_overload_without_a_range_are_never_ruled_out() {
        let ranges = [(Some(1), Some(1)), (None, None)];
        let (overloads, found) = call_of_add(&ranges, None);
        assert_eq!(targets(&found), overloads);
        let (overloads, found) = call_of_add(&ranges, Some(4));
        assert_eq!(targets(&found), [overloads[1]]);
    }

    #[test]
    fn unknown_names_and_the_same_occurrence_twice_give_one_or_no_reference() {
        let shop = shop();
        let twice = occurrence(shop.save, 2, ReferenceKind::TypeUse, "Printer");
        let pending = [
            twice.clone(),
            twice,
            occurrence(shop.save, 2, ReferenceKind::TypeUse, "Nothing"),
        ];
        assert_eq!(resolve(&shop.table, &pending).len(), 1);
    }

    /// The targets of one occurrence when the files belong to these language families.
    fn targets_in_families(
        table: &Table,
        occurrence: &PendingReference,
        families: &[(u64, &str)],
    ) -> Vec<SymbolId> {
        let families: HashMap<FileId, String> = families
            .iter()
            .map(|(file, family)| (FileId::new(*file), (*family).to_owned()))
            .collect();
        ScopedResolver::default()
            .resolve(
                &table.symbols,
                std::slice::from_ref(occurrence),
                &Reach {
                    families,
                    ..Reach::default()
                },
                (&IdSequence::starting_at(1000), &CancelToken::new()),
            )
            .expect("resolves")
            .references
            .iter()
            .map(|reference| reference.to)
            .collect()
    }

    /// The targets of one occurrence, all files of one family.
    fn targets_of(table: &Table, occurrence: &PendingReference) -> Vec<SymbolId> {
        resolve(table, std::slice::from_ref(occurrence))
            .iter()
            .map(|reference| reference.to)
            .collect()
    }

    #[test]
    fn a_name_reaches_only_symbols_of_its_own_language_family() {
        let mut table = Table::default();
        // The Rust struct `Panel` (file 1) comes first in every kind group, the component
        // `Panel` of the `.tsx` file (file 2) is the function the JSX tag means.
        table.add(SymbolKind::Struct, "model.Panel", None, 1);
        let component = table.add(SymbolKind::Function, "view.Panel", None, 2);
        let screen = table.add(SymbolKind::Function, "view.Screen", None, 2);
        let tag = occurrence(screen, 2, ReferenceKind::Read, "Panel");
        let targets = targets_in_families(&table, &tag, &[(1, "rust"), (2, "tsx")]);
        assert_eq!(targets, [component]);
    }

    /// The confidences of the references to `zcl_box`, used from file 1, when the files do or do
    /// not write their names in a flat namespace (ADR 0178).
    fn flat_namespace_confidences(classes: &[u64], global: bool) -> Vec<Confidence> {
        let mut table = Table::default();
        let user = table.add(SymbolKind::Module, "zuse", None, 1);
        for file in classes {
            let module = table.add(SymbolKind::Module, &format!("module{file}"), None, *file);
            table.add(SymbolKind::Class, "zcl_box", Some(module), *file);
        }
        let reach = Reach {
            global_files: if global {
                (1..=3).map(FileId::new).collect()
            } else {
                HashSet::new()
            },
            ..Reach::default()
        };
        ScopedResolver::default()
            .resolve(
                &table.symbols,
                &[occurrence(user, 1, ReferenceKind::TypeUse, "zcl_box")],
                &reach,
                (&IdSequence::starting_at(1000), &CancelToken::new()),
            )
            .expect("resolves")
            .references
            .iter()
            .map(|reference| reference.confidence)
            .collect()
    }

    #[test]
    fn a_flat_namespace_makes_the_only_top_level_name_certain() {
        // Without the flat namespace a name that no scope reaches is the last resort.
        assert_eq!(
            flat_namespace_confidences(&[2], false),
            [Confidence::Probable]
        );
        assert_eq!(
            flat_namespace_confidences(&[2], true),
            [Confidence::Certain]
        );
        // Two classes of that name: still a guess, and both are kept.
        assert_eq!(
            flat_namespace_confidences(&[2, 3], true),
            [Confidence::Probable, Confidence::Probable]
        );
    }

    /// The targets of one occurrence when file 1 is in package 0, file 2 in package 1 and file 3 in
    /// package 2, and package 0 uses package 1 only.
    fn targets_in_packages(table: &Table, occurrence: &PendingReference) -> Vec<SymbolId> {
        let reach = Reach {
            package_of: HashMap::from([
                (FileId::new(1), 0),
                (FileId::new(2), 1),
                (FileId::new(3), 2),
            ]),
            units: vec![
                HashSet::from([0, 1]),
                HashSet::from([1]),
                HashSet::from([2]),
            ],
            ..Reach::default()
        };
        ScopedResolver::default()
            .resolve(
                &table.symbols,
                std::slice::from_ref(occurrence),
                &reach,
                (&IdSequence::starting_at(1000), &CancelToken::new()),
            )
            .expect("resolves")
            .references
            .iter()
            .map(|reference| reference.to)
            .collect()
    }

    #[test]
    fn a_method_name_reaches_only_packages_that_the_calling_package_may_use() {
        let mut table = Table::default();
        let caller = table.add(SymbolKind::Function, "app.run", None, 1);
        let used = table.add(SymbolKind::Function, "core.finish", None, 2);
        table.add(SymbolKind::Function, "other.finish", None, 3);
        let call = occurrence(caller, 1, ReferenceKind::Call, "finish");
        assert_eq!(targets_in_packages(&table, &call), [used]);
    }

    #[test]
    fn a_file_of_no_package_and_a_name_of_no_package_reach_each_other() {
        let mut table = Table::default();
        let caller = table.add(SymbolKind::Function, "tool.run", None, 9);
        let found = table.add(SymbolKind::Function, "core.finish", None, 2);
        let call = occurrence(caller, 9, ReferenceKind::Call, "finish");
        assert_eq!(targets_in_packages(&table, &call), [found]);
    }

    #[test]
    fn a_name_that_the_own_file_declares_wins_over_a_preferred_kind_elsewhere() {
        let mut table = Table::default();
        table.add(SymbolKind::Struct, "other.Panel", None, 1);
        let view = table.add(SymbolKind::Module, "view", None, 2);
        let component = table.add(SymbolKind::Function, "view.Panel", Some(view), 2);
        let screen = table.add(SymbolKind::Function, "view.Screen", Some(view), 2);
        let tag = occurrence(screen, 2, ReferenceKind::Read, "Panel");
        let targets = targets_of(&table, &tag);
        assert_eq!(targets, [component]);
    }

    #[test]
    fn a_method_of_an_impl_block_in_another_module_belongs_to_the_type() {
        let mut table = Table::default();
        let store = table.add(SymbolKind::Struct, "store.Store", None, 1);
        let go = table.add(SymbolKind::Method, "store.Store.go", Some(store), 1);
        let jobs = table.add(SymbolKind::Module, "jobs", None, 2);
        let forget = table.add(SymbolKind::Method, "jobs.Store.job_forget", Some(jobs), 2);
        let mut call = occurrence(go, 1, ReferenceKind::Call, "job_forget");
        call.receiver = Some(Receiver::Own);
        let targets = targets_of(&table, &call);
        assert_eq!(targets, [forget]);
    }

    #[test]
    fn an_import_reaches_only_a_namespace_of_its_own_language_family() {
        let mut table = Table::default();
        let own = table.add(SymbolKind::Namespace, "Shared", None, 1);
        table.add(SymbolKind::Namespace, "Shared", None, 2);
        let caller = table.add(SymbolKind::Function, "App.run", None, 3);
        let import = occurrence(caller, 3, ReferenceKind::Import, "Shared");
        let families = [(1, "ecmascript"), (2, "rust"), (3, "ecmascript")];
        let targets = targets_in_families(&table, &import, &families);
        assert_eq!(targets, [own]);
    }

    fn unknown(mut pending: PendingReference) -> PendingReference {
        pending.receiver = Some(Receiver::Unknown);
        pending
    }

    #[test]
    fn a_receiver_of_unknown_type_is_probable_for_one_type_and_keeps_every_unrelated_type() {
        let mut table = Table::default();
        let one = table.add(SymbolKind::Interface, "Demo.IOne", None, 1);
        let one_close = table.add(SymbolKind::Method, "Demo.IOne.Close", Some(one), 1);
        let caller = table.add(SymbolKind::Method, "Demo.Client.Go", None, 3);
        let call = unknown(occurrence(caller, 3, ReferenceKind::Call, "Close"));
        let found = resolve(&table, std::slice::from_ref(&call));
        assert_eq!(targets(&found), [one_close]);
        assert_eq!(found[0].confidence, Confidence::Probable);
        let two = table.add(SymbolKind::Interface, "Demo.ITwo", None, 2);
        let two_close = table.add(SymbolKind::Method, "Demo.ITwo.Close", Some(two), 2);
        let both = resolve(&table, &[call]);
        assert_eq!(targets(&both), [one_close, two_close]);
        assert!(
            both.iter()
                .all(|r| r.confidence == Confidence::Probable && !r.verified)
        );
    }

    #[test]
    fn a_bare_member_name_in_a_script_of_node_means_no_typescript_member() {
        let mut table = Table::default();
        let shape = table.add(SymbolKind::Interface, "web.Shape", None, 1);
        table.add(SymbolKind::Property, "web.Shape.length", Some(shape), 1);
        let helper = table.add(SymbolKind::Class, "tools.Rows", None, 2);
        let own = table.add(SymbolKind::Property, "tools.Rows.length", Some(helper), 2);
        let caller = table.add(SymbolKind::Function, "tools.run", None, 3);
        let read = unknown(occurrence(caller, 3, ReferenceKind::Read, "length"));
        // One family: both properties are candidates, as before.
        let one = [(1, "ecmascript"), (2, "ecmascript"), (3, "ecmascript")];
        assert_eq!(targets_in_families(&table, &read, &one).len(), 2);
        // The script and its helper are files of Node, the interface is TypeScript.
        let split = [(1, "ecmascript"), (2, "node"), (3, "node")];
        assert_eq!(targets_in_families(&table, &read, &split), [own]);
    }

    /// The targets of a call of `Close` on a receiver of unknown type from file 3 when the given
    /// files are examples; the interfaces of file 1 and 2 each have such a method.
    fn close_targets_with_examples(examples: &[u64]) -> Vec<SymbolId> {
        let mut table = Table::default();
        let one = table.add(SymbolKind::Interface, "Demo.IOne", None, 1);
        let one_close = table.add(SymbolKind::Method, "Demo.IOne.Close", Some(one), 1);
        let two = table.add(SymbolKind::Interface, "Demo.ITwo", None, 2);
        let two_close = table.add(SymbolKind::Method, "Demo.ITwo.Close", Some(two), 2);
        let caller = table.add(SymbolKind::Method, "Demo.Client.Go", None, 3);
        let call = unknown(occurrence(caller, 3, ReferenceKind::Call, "Close"));
        let reach = Reach {
            example_files: examples.iter().map(|file| FileId::new(*file)).collect(),
            ..Reach::default()
        };
        let found = ScopedResolver::default()
            .resolve(
                &table.symbols,
                &[call],
                &reach,
                (&IdSequence::starting_at(1000), &CancelToken::new()),
            )
            .expect("resolves")
            .references;
        let all = [one_close, two_close];
        assert!(found.iter().all(|reference| all.contains(&reference.to)));
        found.iter().map(|reference| reference.to).collect()
    }

    #[test]
    fn code_does_not_mean_a_member_of_an_example_by_the_bare_name_of_a_member() {
        // Without examples both interfaces are candidates of the call.
        assert_eq!(close_targets_with_examples(&[]).len(), 2);
        // File 2 is an example: code never calls into it through a name alone.
        assert_eq!(close_targets_with_examples(&[2]).len(), 1);
        // Every candidate is an example: the call means none of them, and no other kind of symbol
        // of the name is tried instead.
        assert_eq!(close_targets_with_examples(&[1, 2]).len(), 0);
        // The call is in an example itself: it may mean the examples next to it.
        assert_eq!(close_targets_with_examples(&[1, 2, 3]).len(), 2);
    }

    /// `count` unrelated interfaces, each with a method `Close`, and a caller of `Close`.
    fn many_closers(count: u64) -> (Table, PendingReference) {
        let mut table = Table::default();
        for number in 1..=count {
            let owner = table.add(
                SymbolKind::Interface,
                &format!("Demo.I{number}"),
                None,
                number,
            );
            table.add(
                SymbolKind::Method,
                &format!("Demo.I{number}.Close"),
                Some(owner),
                number,
            );
        }
        let caller = table.add(SymbolKind::Method, "Demo.Client.Go", None, 99);
        let call = unknown(occurrence(caller, 99, ReferenceKind::Call, "Close"));
        (table, call)
    }

    fn limited(limit: usize, table: &Table, call: &PendingReference) -> Resolution {
        ScopedResolver::new(limit)
            .resolve(
                &table.symbols,
                std::slice::from_ref(call),
                &Reach::default(),
                (&IdSequence::starting_at(1000), &CancelToken::new()),
            )
            .expect("resolves")
    }

    #[test]
    fn a_name_that_reaches_more_symbols_than_the_limit_is_given_up_and_counted() {
        let (table, call) = many_closers(3);
        let found = limited(2, &table, &call);
        assert_eq!(
            found,
            Resolution {
                references: Vec::new(),
                given_up: 1
            }
        );
    }

    #[test]
    fn a_name_that_reaches_exactly_the_limit_keeps_every_candidate() {
        let (table, call) = many_closers(3);
        let found = limited(3, &table, &call);
        assert_eq!(found.references.len(), 3);
        assert_eq!(found.given_up, 0);
    }

    #[test]
    fn a_name_that_the_enclosing_scope_finds_is_never_given_up_however_many_candidates_it_has() {
        let mut table = Table::default();
        let owner = table.add(SymbolKind::Class, "Demo.Owner", None, 1);
        for _ in 0..3 {
            table.add(SymbolKind::Method, "Demo.Owner.Close", Some(owner), 1);
        }
        let caller = table.add(SymbolKind::Method, "Demo.Owner.Go", Some(owner), 1);
        let call = occurrence(caller, 1, ReferenceKind::Call, "Close");
        let found = limited(1, &table, &call);
        assert_eq!(found.references.len(), 3);
        assert_eq!(found.given_up, 0);
    }

    #[test]
    fn a_name_that_an_import_makes_visible_is_never_given_up_however_many_candidates_it_has() {
        let mut table = Table::default();
        let (first, _) = table.add_tool("First", 1);
        let (second, _) = table.add_tool("Second", 2);
        table.add_tool("Third", 3);
        let caller = table.add(SymbolKind::Method, "Demo.Client.Go", None, 9);
        let pending = [
            occurrence(caller, 9, ReferenceKind::Import, "First"),
            occurrence(caller, 9, ReferenceKind::Import, "Second"),
            occurrence(caller, 9, ReferenceKind::TypeUse, "Tool"),
        ];
        let found = ScopedResolver::new(1)
            .resolve(
                &table.symbols,
                &pending,
                &Reach::default(),
                (&IdSequence::starting_at(1000), &CancelToken::new()),
            )
            .expect("resolves");
        let tools = found
            .references
            .iter()
            .filter(|r| r.kind == ReferenceKind::TypeUse)
            .count();
        assert_eq!((tools, found.given_up), (2, 0));
        assert!(found.references.iter().any(|r| r.to == first));
        assert!(found.references.iter().any(|r| r.to == second));
    }

    #[test]
    fn a_typed_receiver_is_never_given_up_however_many_symbols_share_the_name() {
        let (table, mut call) = many_closers(3);
        call.receiver = Some(Receiver::Typed(QualifiedName::new("I1").expect("type")));
        let found = limited(1, &table, &call);
        assert_eq!(found.references.len(), 1);
        assert_eq!(found.given_up, 0);
    }

    #[test]
    fn a_receiver_of_unknown_type_keeps_sibling_overrides_of_one_base() {
        let mut table = Table::default();
        table.add(SymbolKind::Class, "Demo.Animal", None, 1);
        let dog = table.add(SymbolKind::Class, "Demo.Dog", None, 2);
        let cat = table.add(SymbolKind::Class, "Demo.Cat", None, 3);
        let dog_speak = table.add(SymbolKind::Method, "Demo.Dog.Speak", Some(dog), 2);
        let cat_speak = table.add(SymbolKind::Method, "Demo.Cat.Speak", Some(cat), 3);
        let caller = table.add(SymbolKind::Method, "Demo.Zoo.Go", None, 4);
        let bases = [
            occurrence(dog, 2, ReferenceKind::Inherit, "Animal"),
            occurrence(cat, 3, ReferenceKind::Inherit, "Animal"),
        ];
        let call = unknown(occurrence(caller, 4, ReferenceKind::Call, "Speak"));
        let found = resolve(&table, &[bases[0].clone(), bases[1].clone(), call]);
        let calls = of_kind(&found, ReferenceKind::Call);
        assert_eq!(calls.len(), 2);
        assert!(calls.contains(&dog_speak) && calls.contains(&cat_speak));
    }

    #[test]
    fn a_receiver_of_unknown_type_ignores_members_of_the_enclosing_type() {
        let mut table = Table::default();
        let client = table.add(SymbolKind::Class, "Demo.Client", None, 3);
        table.add(SymbolKind::Method, "Demo.Client.Close", Some(client), 3);
        let go = table.add(SymbolKind::Method, "Demo.Client.Go", Some(client), 3);
        let call = unknown(occurrence(go, 3, ReferenceKind::Call, "Close"));
        let found = resolve(&table, &[call]);
        assert_eq!(found[0].confidence, Confidence::Probable);
    }

    fn named(mut pending: PendingReference, name: &str) -> PendingReference {
        pending.receiver = Some(Receiver::Named(QualifiedName::new(name).expect("name")));
        pending
    }

    #[test]
    fn a_type_of_an_enclosing_namespace_is_certain() {
        let mut shop = shop();
        let inner = shop
            .table
            .add(SymbolKind::Namespace, "Shop.Orders", None, 6);
        let cart = shop
            .table
            .add(SymbolKind::Class, "Shop.Orders.Cart", Some(inner), 6);
        let found = resolve(
            &shop.table,
            &[occurrence(cart, 6, ReferenceKind::TypeUse, "Printer")],
        );
        assert_eq!(targets(&found), [shop.printer]);
        assert_eq!(found[0].confidence, Confidence::Certain);
    }

    #[test]
    fn a_call_on_the_base_reaches_the_base_member_only() {
        let mut shop = shop();
        let (derived, fancy_print) = shop.table.add_fancy();
        let mut call = occurrence(fancy_print, 5, ReferenceKind::Call, "Print");
        call.receiver = Some(Receiver::Base);
        let pending = [
            occurrence(derived, 5, ReferenceKind::Inherit, "Printer"),
            call,
        ];
        let found = resolve(&shop.table, &pending);
        let calls = of_kind(&found, ReferenceKind::Call);
        assert_eq!(calls, [shop.printer_print]);
    }

    #[test]
    fn a_receiver_name_that_no_project_symbol_bears_is_outside() {
        let shop = shop();
        let call = named(
            occurrence(shop.save, 2, ReferenceKind::Call, "Print"),
            "Console",
        );
        assert_eq!(
            targets(&resolve(&shop.table, &[call])),
            Vec::<SymbolId>::new()
        );
    }

    #[test]
    fn a_receiver_name_of_unknown_type_keeps_every_unrelated_type_as_probable() {
        let mut shop = shop();
        shop.table
            .add(SymbolKind::Field, "Shop.Order.sink", Some(shop.order), 2);
        let call = named(
            occurrence(shop.save, 2, ReferenceKind::Call, "Print"),
            "sink",
        );
        // `Print` exists in two unrelated types: both are kept, probable and unchecked.
        let found = resolve(&shop.table, &[call]);
        assert_eq!(found.len(), 2);
        assert!(
            found
                .iter()
                .all(|r| r.confidence == Confidence::Probable && !r.verified)
        );
    }

    #[test]
    fn a_member_call_on_a_named_receiver_is_not_certain_for_a_local_of_the_same_name() {
        let mut table = Table::default();
        let module = table.add(SymbolKind::Module, "Demo.model", None, 1);
        table.add(SymbolKind::Constant, "Demo.model.keys", Some(module), 1);
        let walk = table.add(SymbolKind::Function, "Demo.model.walk", Some(module), 3);
        table.add(SymbolKind::Function, "Demo.model.walk.room", Some(walk), 4);
        // `keys.room()` is a member of `keys`, not the local function `room` of the same name.
        let call = named(occurrence(walk, 5, ReferenceKind::Call, "room"), "keys");
        let found = resolve(&table, &[call]);
        assert_eq!(found.len(), 1);
        assert!(found[0].confidence == Confidence::Probable && !found[0].verified);
    }

    /// Two classes `Shop.Cmd` and `Shop.Tool`, both with a method `Next`; `Cmd.Next` returns
    /// `Cmd`, `Tool.Next` returns `Tool`, and `Cmd.Make` returns `Cmd`. `Run` is a method of both.
    fn chain_table() -> (Table, SymbolId, SymbolId, SymbolId) {
        let mut table = Table::default();
        let cmd = table.add(SymbolKind::Class, "Shop.Cmd", None, 1);
        let tool = table.add(SymbolKind::Class, "Shop.Tool", None, 1);
        let make = table.add(SymbolKind::Method, "Shop.Cmd.Make", Some(cmd), 1);
        let next = table.add(SymbolKind::Method, "Shop.Cmd.Next", Some(cmd), 1);
        let tool_next = table.add(SymbolKind::Method, "Shop.Tool.Next", Some(tool), 1);
        let run = table.add(SymbolKind::Method, "Shop.Cmd.Run", Some(cmd), 1);
        table.add(SymbolKind::Method, "Shop.Tool.Run", Some(tool), 1);
        for (id, returns) in [(make, "Cmd"), (next, "Cmd"), (tool_next, "Tool")] {
            if let Some(symbol) = table.symbols.iter_mut().find(|s| s.id == id) {
                symbol.return_type = Some(returns.to_owned());
            }
        }
        let caller = table.add(SymbolKind::Method, "Shop.Cmd.Use", Some(cmd), 2);
        (table, caller, run, next)
    }

    fn chained(mut pending: PendingReference, calls: &[&str]) -> PendingReference {
        pending.receiver = Some(Receiver::Chain(
            calls
                .iter()
                .map(|call| QualifiedName::new(*call).expect("call"))
                .collect(),
        ));
        pending
    }

    #[test]
    fn a_chain_looks_each_call_up_among_the_members_of_the_type_before_it() {
        let (table, caller, run, _) = chain_table();
        // `Make().Next().Run()`: `Next` alone is ambiguous (Cmd and Tool disagree), but `Make`
        // returns `Cmd`, so `Next` is `Cmd.Next`, which returns `Cmd`, so `Run` is `Cmd.Run`.
        let call = chained(
            occurrence(caller, 2, ReferenceKind::Call, "Run"),
            &["Make", "Next"],
        );
        let found = resolve(&table, &[call]);
        assert_eq!(targets(&found), [run]);
    }

    /// Two pages `Shop.OrderPage` and `Shop.ListPage`, each with a property `Model` of its own
    /// type (`OrderModel`, `ListModel`); both models have a property `Title`.
    fn page_table() -> (Table, SymbolId, SymbolId) {
        let mut table = Table::default();
        let order = table.add(SymbolKind::Class, "Shop.OrderPage", None, 1);
        let list = table.add(SymbolKind::Class, "Shop.ListPage", None, 1);
        let order_model = table.add(SymbolKind::Class, "Shop.OrderModel", None, 1);
        let list_model = table.add(SymbolKind::Class, "Shop.ListModel", None, 1);
        let models = [
            (order, "Shop.OrderPage.Model", "OrderModel"),
            (list, "Shop.ListPage.Model", "ListModel"),
        ];
        for (owner, name, declared) in models {
            let id = table.add(SymbolKind::Property, name, Some(owner), 1);
            if let Some(symbol) = table.symbols.iter_mut().find(|s| s.id == id) {
                symbol.return_type = Some(declared.to_owned());
            }
        }
        let wanted = table.add(
            SymbolKind::Property,
            "Shop.OrderModel.Title",
            Some(order_model),
            1,
        );
        table.add(
            SymbolKind::Property,
            "Shop.ListModel.Title",
            Some(list_model),
            1,
        );
        let markup = table.add(SymbolKind::Method, "Shop.OrderPage.Load", Some(order), 2);
        (table, markup, wanted)
    }

    fn on_page(mut pending: PendingReference, path: &[&str]) -> PendingReference {
        pending.receiver = Some(Receiver::Page(
            path.iter()
                .map(|name| QualifiedName::new(*name).expect("name"))
                .collect(),
        ));
        pending
    }

    #[test]
    fn a_name_in_a_page_binding_is_read_from_the_class_and_the_types_on_the_way() {
        let (table, from, title) = page_table();
        // `{x:Bind Model.Title}` on `OrderPage`: `Model` is `OrderPage.Model`, of type
        // `OrderModel`, so `Title` is `OrderModel.Title`, not the one of `ListModel`.
        let read = on_page(
            occurrence(from, 2, ReferenceKind::Read, "Title"),
            &["OrderPage", "Model"],
        );
        let found = resolve(&table, &[read]);
        assert_eq!(targets(&found), [title]);
    }

    #[test]
    fn the_first_name_of_a_page_binding_is_a_member_of_the_class() {
        let (table, from, _) = page_table();
        let read = on_page(
            occurrence(from, 2, ReferenceKind::Read, "Model"),
            &["OrderPage"],
        );
        let found = resolve(&table, &[read]);
        assert_eq!(found.len(), 1);
        assert_eq!(found[0].confidence, Confidence::Certain);
    }

    #[test]
    fn a_page_binding_through_an_unknown_type_falls_back_to_the_name() {
        let (table, from, _) = page_table();
        let read = on_page(
            occurrence(from, 2, ReferenceKind::Read, "Title"),
            &["OrderPage", "Missing"],
        );
        // Nothing is known about `Missing`: both `Title` stay candidates.
        assert_eq!(resolve(&table, &[read]).len(), 2);
    }

    #[test]
    fn a_type_parameter_as_the_declared_type_of_a_member_keeps_every_candidate() {
        // `box.Value.count` where `Value` of the generic `Box` is declared as `T`: `T` is no
        // project type and no outside type, so nothing is known about the member behind it.
        let mut table = Table::default();
        let boxed = table.add(SymbolKind::Class, "tools.Box", None, 1);
        let value = table.add(SymbolKind::Property, "tools.Box.Value", Some(boxed), 1);
        for symbol in &mut table.symbols {
            if symbol.id == boxed {
                symbol.type_parameters = Some(1);
            }
            if symbol.id == value {
                symbol.return_type = Some("T".to_owned());
            }
        }
        let inner = table.add(SymbolKind::Struct, "tools.Inner", None, 1);
        let other = table.add(SymbolKind::Struct, "tools.Other", None, 1);
        let wanted = table.add(SymbolKind::Field, "tools.Inner.count", Some(inner), 1);
        let rival = table.add(SymbolKind::Field, "tools.Other.count", Some(other), 1);
        let caller = table.add(SymbolKind::Method, "tools.Box.total", Some(boxed), 2);
        let read = behind(occurrence(caller, 2, ReferenceKind::Read, "count"), "Value");
        let found = resolve(&table, &[read]);
        assert_eq!(targets(&found), [wanted, rival]);
    }

    /// A struct `tools.Outer` with a field `inner` of type `Inner` and a field `name` of type
    /// `String`; `tools.Inner` and `tools.Other` both have a field `count` and a method `len`.
    fn field_table() -> (Table, SymbolId, SymbolId, SymbolId) {
        let mut table = Table::default();
        let outer = table.add(SymbolKind::Struct, "tools.Outer", None, 1);
        let inner = table.add(SymbolKind::Struct, "tools.Inner", None, 1);
        let other = table.add(SymbolKind::Struct, "tools.Other", None, 1);
        let field = table.add(SymbolKind::Field, "tools.Outer.inner", Some(outer), 1);
        let name = table.add(SymbolKind::Field, "tools.Outer.name", Some(outer), 1);
        let count = table.add(SymbolKind::Field, "tools.Inner.count", Some(inner), 1);
        table.add(SymbolKind::Field, "tools.Other.count", Some(other), 1);
        table.add(SymbolKind::Method, "tools.Inner.len", Some(inner), 1);
        for (id, declared) in [(field, "Inner"), (name, "String")] {
            if let Some(symbol) = table.symbols.iter_mut().find(|s| s.id == id) {
                symbol.return_type = Some(declared.to_owned());
            }
        }
        let caller = table.add(SymbolKind::Method, "tools.Outer.total", Some(outer), 2);
        (table, caller, count, inner)
    }

    fn behind(mut pending: PendingReference, field: &str) -> PendingReference {
        pending.receiver = Some(Receiver::Call(QualifiedName::new(field).expect("field")));
        pending
    }

    #[test]
    fn the_declared_type_of_a_field_tells_the_member_behind_it() {
        let (table, caller, count, _) = field_table();
        // `self.inner.count`: `inner` is declared as `Inner`, so `count` is `Inner.count`.
        let read = behind(occurrence(caller, 2, ReferenceKind::Read, "count"), "inner");
        let found = resolve(&table, &[read]);
        assert_eq!(targets(&found), [count]);
        assert_eq!(found[0].confidence, Confidence::Certain);
    }

    #[test]
    fn a_field_without_a_declared_type_does_not_hide_the_method_of_the_same_name() {
        let (mut table, caller, run, _) = chain_table();
        // A field `Make` of another class that reports no type (a pack without field types).
        let holder = table.add(SymbolKind::Class, "Shop.Holder", None, 1);
        table.add(SymbolKind::Field, "Shop.Holder.Make", Some(holder), 1);
        let call = chained(
            occurrence(caller, 2, ReferenceKind::Call, "Run"),
            &["Make", "Next"],
        );
        assert_eq!(targets(&resolve(&table, &[call])), [run]);
    }

    #[test]
    fn a_field_of_a_type_outside_the_project_leaves_the_members_of_the_project_alone() {
        let (table, caller, _, _) = field_table();
        // `self.name.len()`: `name` is a `String`, not the project type with a `len` method.
        let call = behind(occurrence(caller, 2, ReferenceKind::Call, "len"), "name");
        assert_eq!(resolve(&table, &[call]).len(), 0);
    }

    #[test]
    fn a_chain_whose_link_is_unknown_leaves_the_receiver_unknown() {
        let (table, caller, _, _) = chain_table();
        // `Missing` is no callable: nothing is known, so both `Run` methods are candidates.
        let call = chained(
            occurrence(caller, 2, ReferenceKind::Call, "Run"),
            &["Make", "Missing"],
        );
        let found = resolve(&table, &[call]);
        assert_eq!(found.len(), 2);
        assert!(found.iter().all(|r| r.confidence == Confidence::Probable));
    }

    #[test]
    fn a_call_through_a_module_qualifier_resolves_by_scope_as_before() {
        let mut table = Table::default();
        let module = table.add(SymbolKind::Module, "Demo.util", None, 1);
        let helper = table.add(SymbolKind::Function, "Demo.util.helper", Some(module), 1);
        let caller = table.add(SymbolKind::Function, "Demo.util.run", Some(module), 3);
        // `util.helper()` inside the module: `util` is a module, not a variable.
        let call = named(occurrence(caller, 4, ReferenceKind::Call, "helper"), "util");
        let found = resolve(&table, &[call]);
        assert_eq!(targets(&found), [helper]);
        assert_eq!(found[0].confidence, Confidence::Certain);
    }

    /// Two modules of one package: a class `pkg.entry.Entry`, and a function `pkg.log.write` in
    /// another file that names the class in a type annotation.
    fn two_modules() -> (Table, SymbolId, SymbolId) {
        let mut table = Table::default();
        let entry = table.add(SymbolKind::Module, "pkg.entry", None, 1);
        let class = table.add(SymbolKind::Class, "pkg.entry.Entry", Some(entry), 1);
        let log = table.add(SymbolKind::Module, "pkg.log", None, 2);
        let write = table.add(SymbolKind::Function, "pkg.log.write", Some(log), 2);
        (table, class, write)
    }

    #[test]
    fn a_type_of_an_imported_module_is_certain() {
        let (table, class, write) = two_modules();
        let import = occurrence(write, 2, ReferenceKind::Import, "pkg.entry");
        let type_use = occurrence(write, 2, ReferenceKind::TypeUse, "Entry");
        let found = resolve(&table, &[import, type_use]);
        let uses: Vec<&Reference> = found
            .iter()
            .filter(|reference| reference.kind == ReferenceKind::TypeUse)
            .collect();
        assert_eq!(uses.len(), 1);
        assert_eq!(
            (uses[0].to, uses[0].confidence),
            (class, Confidence::Certain)
        );
    }

    #[test]
    fn a_type_of_a_module_that_is_not_imported_stays_probable() {
        let (table, class, write) = two_modules();
        let type_use = occurrence(write, 2, ReferenceKind::TypeUse, "Entry");
        let found = resolve(&table, &[type_use]);
        assert_eq!(targets(&found), [class]);
        assert_eq!(found[0].confidence, Confidence::Probable);
    }

    /// A class `Demo.Box` with a field `count` and a method `run`, and a free read of `count`.
    fn box_with_count() -> (Table, SymbolId, PendingReference) {
        let mut table = Table::default();
        let class = table.add(SymbolKind::Class, "Demo.Box", None, 1);
        table.add(SymbolKind::Field, "Demo.Box.count", Some(class), 1);
        let method = table.add(SymbolKind::Method, "Demo.Box.run", Some(class), 1);
        let mut read = occurrence(method, 1, ReferenceKind::Read, "count");
        read.receiver = Some(Receiver::Free);
        (table, method, read)
    }

    #[test]
    fn a_free_name_in_a_function_never_means_a_member_of_the_enclosing_type() {
        let (mut table, _, read) = box_with_count();
        let module_level = table.add(SymbolKind::Constant, "Demo.count", None, 1);
        let found = resolve(&table, &[read]);
        // The field is no candidate; the constant outside the class is, by the last resort only.
        assert_eq!(targets(&found), [module_level]);
        assert_eq!(found[0].confidence, Confidence::Probable);
    }

    #[test]
    fn a_free_name_with_only_members_of_that_name_gives_no_hit() {
        let (table, method, read) = box_with_count();
        assert_eq!(targets(&resolve(&table, &[read])), []);
        // The same name without that knowledge still finds the field of the own type.
        let plain = occurrence(method, 1, ReferenceKind::Read, "count");
        assert_eq!(resolve(&table, &[plain]).len(), 1);
    }

    #[test]
    fn a_free_name_never_means_a_method_even_if_the_pack_nests_it_in_a_module() {
        let mut table = Table::default();
        let module = table.add(SymbolKind::Module, "demo", None, 1);
        // The `impl` of Rust has no symbol: the method sits in the module.
        table.add(SymbolKind::Method, "demo.from", Some(module), 1);
        let caller = table.add(SymbolKind::Function, "demo.run", Some(module), 1);
        let mut read = occurrence(caller, 1, ReferenceKind::Read, "from");
        read.receiver = Some(Receiver::Free);
        assert_eq!(targets(&resolve(&table, &[read])), []);
    }

    #[test]
    fn the_name_in_the_declaration_of_a_field_is_no_use_of_it() {
        let mut table = Table::default();
        let class = table.add(SymbolKind::Class, "Demo.Box", None, 1);
        let field = table.add(SymbolKind::Field, "Demo.Box.count", Some(class), 1);
        let other = table.add(SymbolKind::Field, "Demo.Other.count", None, 2);
        let mut write = occurrence(class, 1, ReferenceKind::Write, "count");
        // The occurrence starts where the field does: `count: int` in a class body.
        let at = Position { line: 0, column: 0 };
        write.span = Span::new(at, at).expect("span");
        let found = resolve(&table, &[write]);
        assert_eq!(targets(&found), [], "{field:?} {other:?}");
    }

    #[test]
    fn a_call_of_an_interface_member_is_probable_even_without_implementer() {
        let shop = shop();
        let call = typed(
            occurrence(shop.save, 2, ReferenceKind::Call, "Print"),
            "IPrinter",
        );
        let found = resolve(&shop.table, &[call]);
        assert_eq!(targets(&found), [shop.interface_print]);
        assert_eq!(found[0].confidence, Confidence::Probable);
    }

    #[test]
    fn base_lists_of_stored_names_still_tell_the_hierarchy() {
        let shop = shop();
        let seed = occurrence(shop.printer, 1, ReferenceKind::Implement, "IPrinter");
        let call = typed(
            occurrence(shop.save, 2, ReferenceKind::Call, "Print"),
            "IPrinter",
        );
        let found = resolve(&shop.table, &[seed, call]);
        let calls = of_kind(&found, ReferenceKind::Call);
        assert_eq!(calls, [shop.interface_print, shop.printer_print]);
    }

    #[test]
    fn the_result_does_not_depend_on_the_number_of_workers() {
        let shop = shop();
        let pending: Vec<PendingReference> = (0..6000_u32)
            .flat_map(|line| {
                let mut one = occurrence(shop.save, 2, ReferenceKind::TypeUse, "Printer");
                let at = Position { line, column: 1 };
                one.span = Span::new(at, at).expect("span");
                let call = typed(
                    occurrence(shop.save, 2, ReferenceKind::Call, "Print"),
                    "IPrinter",
                );
                [one.clone(), one, call]
            })
            .collect();
        let run = |workers: usize| {
            ScopedResolver::default()
                .with_workers(workers)
                .resolve(
                    &shop.table.symbols,
                    &pending,
                    &Reach::default(),
                    (&IdSequence::starting_at(1), &CancelToken::new()),
                )
                .expect("resolves")
        };
        let single = run(1);
        assert!(single.references.len() > 6000);
        for workers in [2, 4, 8] {
            assert_eq!(run(workers), single, "{workers} workers");
        }
    }

    /// Two modules `cost` and `strategy`, each with a function `round` (a name two modules share)
    /// and `strategy` with a function `round_to_ten` that no other module has.
    fn qualified_modules() -> (Table, SymbolId, SymbolId, SymbolId) {
        let mut table = Table::default();
        let cost = table.add(SymbolKind::Module, "cost", None, 1);
        let price = table.add(SymbolKind::Function, "cost.price", Some(cost), 1);
        table.add(SymbolKind::Function, "cost.round", Some(cost), 1);
        let strategy = table.add(SymbolKind::Module, "strategy", None, 2);
        let ten = table.add(
            SymbolKind::Function,
            "strategy.round_to_ten",
            Some(strategy),
            2,
        );
        let round = table.add(SymbolKind::Function, "strategy.round", Some(strategy), 2);
        (table, price, ten, round)
    }

    #[test]
    fn a_name_behind_a_module_is_certain_if_the_module_declares_it() {
        let (table, price, ten, _) = qualified_modules();
        let call = named(
            occurrence(price, 1, ReferenceKind::Call, "round_to_ten"),
            "strategy",
        );
        let found = resolve(&table, &[call]);
        assert_eq!(targets(&found), [ten]);
        assert_eq!(found[0].confidence, Confidence::Certain);
    }

    #[test]
    fn a_name_behind_a_module_picks_the_module_among_equal_names() {
        let (table, price, _, round) = qualified_modules();
        let call = named(
            occurrence(price, 1, ReferenceKind::Call, "round"),
            "strategy",
        );
        let found = resolve(&table, &[call]);
        assert_eq!(targets(&found), [round]);
        assert_eq!(found[0].confidence, Confidence::Certain);
    }

    #[test]
    fn a_name_that_the_module_does_not_declare_stays_with_the_scopes() {
        let (table, price, _, _) = qualified_modules();
        let call = named(
            occurrence(price, 1, ReferenceKind::Call, "round_to_ten"),
            "cost",
        );
        let found = resolve(&table, &[call]);
        assert_eq!(found[0].confidence, Confidence::Probable);
    }

    #[test]
    fn two_modules_with_one_name_in_different_folders_stay_uncertain() {
        let (mut table, price, _, _) = qualified_modules();
        let first = table.add(SymbolKind::Module, "util", None, 3);
        let one = table.add(SymbolKind::Function, "util.run", Some(first), 3);
        let second = table.add(SymbolKind::Module, "util", None, 4);
        let two = table.add(SymbolKind::Function, "util.run", Some(second), 4);
        let call = named(occurrence(price, 1, ReferenceKind::Call, "run"), "util");
        let found = resolve(&table, &[call]);
        let mut hit = targets(&found);
        hit.sort();
        let mut want = [one, two];
        want.sort();
        assert_eq!(hit, want);
        assert_eq!(found[0].confidence, Confidence::Probable);
    }

    /// A repository type `Node` with a method `id`, a caller in file 2 and a call `id` on a
    /// receiver of the type `Node`; `import` is the import of file 2, if it has one.
    fn call_on_node(import: Option<(&str, &str)>) -> (Vec<Reference>, SymbolId) {
        call_on_node_with(import, false)
    }

    /// Like `call_on_node`; `unmanifested`: the scan holds no manifest, so no package is known.
    fn call_on_node_with(
        import: Option<(&str, &str)>,
        unmanifested: bool,
    ) -> (Vec<Reference>, SymbolId) {
        let mut table = Table::default();
        let node = table.add(SymbolKind::Struct, "tools.Node", None, 1);
        let id = table.add(SymbolKind::Method, "tools.Node.id", Some(node), 1);
        let caller = table.add(SymbolKind::Function, "app.run", None, 2);
        let call = typed(occurrence(caller, 2, ReferenceKind::Call, "id"), "Node");
        let mut pending = vec![call];
        if let Some((target, root)) = import {
            let mut used = occurrence(caller, 2, ReferenceKind::Import, target);
            used.receiver = Some(Receiver::Root(QualifiedName::new(root).expect("root")));
            pending.insert(0, used);
        }
        let reach = if unmanifested {
            Reach {
                unmanifested_files: HashSet::from([FileId::new(2)]),
                ..Reach::default()
            }
        } else {
            Reach {
                package_names: HashSet::from(["tools".to_owned()]),
                ..Reach::default()
            }
        };
        let resolved = ScopedResolver::default()
            .resolve(
                &table.symbols,
                &pending,
                &reach,
                (&IdSequence::starting_at(1000), &CancelToken::new()),
            )
            .expect("resolves");
        (resolved.references, id)
    }

    #[test]
    fn a_type_imported_from_a_library_is_not_replaced_by_a_project_type_of_the_same_name() {
        let (found, _) = call_on_node(Some(("tree_sitter::Node", "tree_sitter")));
        assert_eq!(of_kind(&found, ReferenceKind::Call).len(), 0);
    }

    #[test]
    fn a_field_behind_a_member_of_unknown_type_reaches_every_field_of_that_name_as_probable() {
        let mut table = Table::default();
        let inner = table.add(SymbolKind::Struct, "tools.Inner", None, 1);
        let first = table.add(SymbolKind::Field, "tools.Inner.count", Some(inner), 1);
        let other = table.add(SymbolKind::Struct, "tools.Other", None, 1);
        let second = table.add(SymbolKind::Field, "tools.Other.count", Some(other), 1);
        let caller = table.add(SymbolKind::Function, "app.run", None, 2);
        let mut read = occurrence(caller, 2, ReferenceKind::Read, "count");
        read.receiver = Some(Receiver::Unknown);
        let found = resolve(&table, &[read]);
        let mut hit = targets(&found);
        hit.sort();
        let mut want = [first, second];
        want.sort();
        assert_eq!(hit, want);
        assert!(
            found
                .iter()
                .all(|reference| reference.confidence == Confidence::Probable)
        );
    }

    #[test]
    fn a_type_use_of_the_own_object_names_the_type_that_holds_it_whatever_its_name() {
        let mut table = Table::default();
        let node = table.add(SymbolKind::Struct, "tools.Node", None, 1);
        let build = table.add(SymbolKind::Method, "tools.Node.build", Some(node), 1);
        let mut own = occurrence(build, 1, ReferenceKind::TypeUse, "Self");
        own.receiver = Some(Receiver::Own);
        let found = resolve(&table, &[own]);
        assert_eq!(targets(&found), vec![node]);
        assert_eq!(found[0].confidence, Confidence::Certain);
    }

    /// Two functions of different files; the first holds the local function `state`.
    fn two_components() -> (Table, SymbolId, SymbolId, SymbolId) {
        let mut table = Table::default();
        let row = table.add(SymbolKind::Function, "ui.Row", None, 1);
        let state = table.add(SymbolKind::Function, "ui.Row.state", Some(row), 1);
        let button = table.add(SymbolKind::Function, "ui.Button", None, 2);
        (table, row, state, button)
    }

    #[test]
    fn a_local_function_is_seen_from_inside_its_function_only() {
        let (table, row, state, button) = two_components();
        let inside = resolve(&table, &[occurrence(row, 1, ReferenceKind::Call, "state")]);
        assert_eq!(targets(&inside), [state]);
        assert_eq!(inside[0].confidence, Confidence::Certain);
        // `state()` in another function is that function's own variable, not the local function
        // of `Row` (issue 2149).
        let outside = resolve(
            &table,
            &[occurrence(button, 2, ReferenceKind::Call, "state")],
        );
        assert_eq!(targets(&outside), Vec::<SymbolId>::new());
    }

    #[test]
    fn a_type_use_of_the_own_object_outside_any_type_names_nothing() {
        let mut table = Table::default();
        let helper = table.add(SymbolKind::Function, "tools.helper", None, 1);
        table.add(SymbolKind::Struct, "tools.Self", None, 1);
        let mut own = occurrence(helper, 1, ReferenceKind::TypeUse, "Self");
        own.receiver = Some(Receiver::Own);
        assert_eq!(resolve(&table, &[own]).len(), 0);
    }

    #[test]
    fn an_import_without_any_known_manifest_is_not_taken_for_a_library() {
        let (found, id) = call_on_node_with(Some(("tools::Node", "tools")), true);
        assert_eq!(of_kind(&found, ReferenceKind::Call), vec![id]);
    }

    #[test]
    fn a_type_without_an_import_still_reaches_the_project_type_by_its_name() {
        let (found, id) = call_on_node(None);
        assert_eq!(of_kind(&found, ReferenceKind::Call), vec![id]);
    }

    #[test]
    fn a_type_imported_from_a_package_of_the_project_keeps_its_certain_hit() {
        // The import names the package, not the folder path: it maps onto no symbol.
        let (found, id) = call_on_node(Some(("tools::Node", "tools")));
        let calls: Vec<&Reference> = found
            .iter()
            .filter(|reference| reference.kind == ReferenceKind::Call)
            .collect();
        assert_eq!(calls.len(), 1);
        assert_eq!(
            (calls[0].to, calls[0].confidence),
            (id, Confidence::Certain)
        );
    }

    /// A package `shop_codes` with the declarations `names` of the kind `kind` and a file of
    /// another package that imports `imported` from `root`; the names are those of Rust (ADR 0287).
    /// `blind`: the importing package may not use the other one.
    fn package_import(
        (names, kind, blind): (&[&str], SymbolKind, bool),
        imported: &str,
        root: &str,
    ) -> (Vec<Reference>, Vec<SymbolId>) {
        let mut table = Table::default();
        let caller = table.add(SymbolKind::Function, "shop_app::run", None, 2);
        let mut declared = Vec::new();
        for (file, qualified) in (3..).zip(names) {
            let id = table.add(kind, qualified, None, file);
            if let Some(symbol) = table.symbols.last_mut() {
                let last = qualified.rsplit("::").next().expect("name");
                symbol.name = SymbolName::new(last).expect("name");
            }
            declared.push(id);
        }
        let mut used = occurrence(caller, 2, ReferenceKind::Import, imported);
        used.receiver = Some(Receiver::Root(QualifiedName::new(root).expect("root")));
        let mut reach = Reach {
            package_names: HashSet::from(["shop_codes".to_owned(), "shop_app".to_owned()]),
            ..Reach::default()
        };
        if blind {
            reach.package_of = (2..5)
                .map(|file| (FileId::new(file), usize::from(file > 2)))
                .collect();
            reach.units = vec![HashSet::from([0]), HashSet::from([1])];
        }
        let resolved = ScopedResolver::default()
            .resolve(
                &table.symbols,
                &[used],
                &reach,
                (&IdSequence::starting_at(1000), &CancelToken::new()),
            )
            .expect("resolves");
        (resolved.references, declared)
    }

    fn structs<'n>(names: &'n [&'n str]) -> (&'n [&'n str], SymbolKind, bool) {
        (names, SymbolKind::Struct, false)
    }

    #[test]
    fn an_import_of_a_package_names_the_declaration_in_any_module_of_it() {
        let (found, declared) = package_import(
            structs(&["shop_codes::errors::ErrorCode"]),
            "ErrorCode",
            "shop_codes",
        );
        assert_eq!(targets(&found), declared);
        assert_eq!(found[0].confidence, Confidence::Certain);
    }

    #[test]
    fn an_import_that_two_declarations_of_the_package_bear_stays_unresolved() {
        let (found, _) = package_import(
            structs(&["shop_codes::errors::Error", "shop_codes::io::Error"]),
            "Error",
            "shop_codes",
        );
        assert_eq!(found.len(), 0);
    }

    #[test]
    fn an_import_never_names_a_declaration_of_another_package() {
        let (found, _) = package_import(
            structs(&["shop_codes::errors::ErrorCode"]),
            "ErrorCode",
            "shop_app",
        );
        assert_eq!(found.len(), 0);
    }

    #[test]
    fn an_import_never_names_a_member_of_a_type() {
        let (found, _) = package_import(
            (
                &["shop_codes::errors::Tool::new"],
                SymbolKind::Method,
                false,
            ),
            "new",
            "shop_codes",
        );
        assert_eq!(found.len(), 0);
    }

    #[test]
    fn an_import_names_nothing_of_a_package_that_the_importing_package_may_not_use() {
        let (found, _) = package_import(
            (&["shop_codes::errors::ErrorCode"], SymbolKind::Struct, true),
            "ErrorCode",
            "shop_codes",
        );
        assert_eq!(found.len(), 0);
    }

    /// The targets of an unknown-receiver read of `length` in file 3, which imports `web.Shape`
    /// only, when the language goes by reach first or not (ADR 0309).
    fn reached_length_targets(by_reach: bool) -> (Vec<SymbolId>, SymbolId, SymbolId) {
        let mut table = Table::default();
        let shape = table.add(SymbolKind::Class, "web.Shape", None, 1);
        let imported = table.add(SymbolKind::Property, "web.Shape.length", Some(shape), 1);
        let rows = table.add(SymbolKind::Class, "tools.Rows", None, 2);
        let other = table.add(SymbolKind::Property, "tools.Rows.length", Some(rows), 2);
        let caller = table.add(SymbolKind::Function, "app.run", None, 3);
        let pending = [
            occurrence(caller, 3, ReferenceKind::Import, "web.Shape"),
            unknown(occurrence(caller, 3, ReferenceKind::Read, "length")),
        ];
        let reach = Reach {
            reached_member_files: if by_reach {
                HashSet::from([FileId::new(3)])
            } else {
                HashSet::new()
            },
            ..Reach::default()
        };
        let found = ScopedResolver::default()
            .resolve(
                &table.symbols,
                &pending,
                &reach,
                (&IdSequence::starting_at(1000), &CancelToken::new()),
            )
            .expect("resolves")
            .references;
        (of_kind(&found, ReferenceKind::Read), imported, other)
    }

    #[test]
    fn a_member_of_unknown_receiver_goes_by_the_symbols_that_the_file_reaches() {
        let (all, imported, other) = reached_length_targets(false);
        assert_eq!(all, [imported, other]);
        let (reached, imported, _) = reached_length_targets(true);
        assert_eq!(reached, [imported]);
    }

    #[test]
    fn a_member_of_unknown_receiver_keeps_every_candidate_if_the_file_reaches_none() {
        let mut table = Table::default();
        let rows = table.add(SymbolKind::Class, "tools.Rows", None, 2);
        let first = table.add(SymbolKind::Property, "tools.Rows.length", Some(rows), 2);
        let grid = table.add(SymbolKind::Class, "tools.Grid", None, 4);
        let second = table.add(SymbolKind::Property, "tools.Grid.length", Some(grid), 4);
        let caller = table.add(SymbolKind::Function, "app.run", None, 3);
        let read = unknown(occurrence(caller, 3, ReferenceKind::Read, "length"));
        let reach = Reach {
            reached_member_files: HashSet::from([FileId::new(3)]),
            ..Reach::default()
        };
        let found = ScopedResolver::default()
            .resolve(
                &table.symbols,
                &[read],
                &reach,
                (&IdSequence::starting_at(1000), &CancelToken::new()),
            )
            .expect("resolves")
            .references;
        assert_eq!(of_kind(&found, ReferenceKind::Read), [first, second]);
    }

    #[test]
    fn a_member_in_the_file_itself_or_below_an_imported_module_is_reached() {
        let mut table = Table::default();
        let module = table.add(SymbolKind::Module, "web", None, 1);
        let shape = table.add(SymbolKind::Class, "web.Shape", Some(module), 1);
        let deep = table.add(SymbolKind::Property, "web.Shape.length", Some(shape), 1);
        let rows = table.add(SymbolKind::Class, "tools.Rows", None, 2);
        table.add(SymbolKind::Property, "tools.Rows.length", Some(rows), 2);
        let caller = table.add(SymbolKind::Class, "app.Run", None, 3);
        let own = table.add(SymbolKind::Property, "app.Run.length", Some(caller), 3);
        let user = table.add(SymbolKind::Function, "page.show", None, 4);
        let reach = Reach {
            reached_member_files: HashSet::from([FileId::new(3), FileId::new(4)]),
            ..Reach::default()
        };
        let resolve_in = |pending: &[PendingReference]| {
            let found = ScopedResolver::default()
                .resolve(
                    &table.symbols,
                    pending,
                    &reach,
                    (&IdSequence::starting_at(1000), &CancelToken::new()),
                )
                .expect("resolves")
                .references;
            of_kind(&found, ReferenceKind::Read)
        };
        // The file declares a `length` itself: only that one.
        let read = unknown(occurrence(caller, 3, ReferenceKind::Read, "length"));
        assert_eq!(resolve_in(&[read]), [own]);
        // Another file imports the module `web`: the property two levels below it is reached.
        let pending = [
            occurrence(user, 4, ReferenceKind::Import, "web"),
            unknown(occurrence(user, 4, ReferenceKind::Read, "length")),
        ];
        assert_eq!(resolve_in(&pending), [deep]);
    }
}
