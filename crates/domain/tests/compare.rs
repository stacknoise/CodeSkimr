//! The comparison of the symbols of two snapshots (ADR 0097).

#[cfg(test)]
mod tests {
    use codeskimr_domain::{
        ChangeCause, ChangeFilter, ChangeReason, ContentHash, ImpactCause, QualifiedName,
        RelativePath, SymbolFact, SymbolId, SymbolKind, Visibility, compare_symbols,
    };

    fn fact(id: u64, kind: SymbolKind, name: &str, signature: Option<&str>) -> SymbolFact {
        SymbolFact {
            id: SymbolId::new(id),
            kind,
            qualified_name: QualifiedName::new(name).unwrap(),
            signature: signature.map(str::to_owned),
            visibility: Some(Visibility::Public),
            path: RelativePath::new("src/a.rs").unwrap(),
            content_hash: Some(ContentHash::new(format!("h:{name}")).unwrap()),
        }
    }

    fn method(id: u64, name: &str, signature: &str) -> SymbolFact {
        fact(id, SymbolKind::Method, name, Some(signature))
    }

    fn with_hash(mut fact: SymbolFact, hash: &str) -> SymbolFact {
        fact.content_hash = Some(ContentHash::new(hash).unwrap());
        fact
    }

    fn in_file(mut fact: SymbolFact, path: &str) -> SymbolFact {
        fact.path = RelativePath::new(path).unwrap();
        fact
    }

    #[test]
    fn equal_snapshots_have_no_difference() {
        let symbols = vec![
            method(1, "A.f", "int f(int a)"),
            method(2, "A.g", "void g()"),
        ];
        let other: Vec<SymbolFact> = symbols
            .iter()
            .cloned()
            .map(|mut fact| {
                fact.id = SymbolId::new(fact.id.get() + 100);
                fact
            })
            .collect();
        assert!(compare_symbols(&symbols, &other).is_empty());
    }

    #[test]
    fn a_symbol_only_one_side_has_is_added_or_removed() {
        let base = vec![method(1, "A.old", "void old()")];
        let target = vec![method(2, "A.fresh", "void fresh()")];
        let found = compare_symbols(&base, &target);
        assert_eq!(found.removed.len(), 1);
        assert_eq!(found.removed[0].qualified_name.as_str(), "A.old");
        assert_eq!(found.added.len(), 1);
        assert_eq!(found.added[0].qualified_name.as_str(), "A.fresh");
        assert!(found.changed.is_empty() && found.moved.is_empty());
    }

    #[test]
    fn overloads_are_told_apart_by_their_parameter_types() {
        let base = vec![
            method(1, "A.f", "void f(int a)"),
            method(2, "A.f", "void f(string a)"),
        ];
        let target = vec![method(3, "A.f", "void f(int a)")];
        let found = compare_symbols(&base, &target);
        assert_eq!(found.removed.len(), 1);
        assert_eq!(
            found.removed[0].signature.as_deref(),
            Some("void f(string a)")
        );
        assert!(found.added.is_empty() && found.changed.is_empty());
    }

    #[test]
    fn a_changed_return_type_is_a_signature_change() {
        let base = vec![method(1, "A.f", "int f(int a)")];
        let target = vec![with_hash(method(2, "A.f", "long f(int a)"), "h1")];
        let found = compare_symbols(&base, &target);
        assert_eq!(found.changed.len(), 1);
        assert_eq!(found.changed[0].reasons, vec![ChangeReason::Signature]);
    }

    #[test]
    fn a_narrower_visibility_is_marked() {
        let base = vec![method(1, "A.f", "void f()")];
        let mut narrower = method(2, "A.f", "void f()");
        narrower.visibility = Some(Visibility::Private);
        let found = compare_symbols(&base, &[narrower]);
        assert_eq!(
            found.changed[0].reasons,
            vec![ChangeReason::Visibility { narrowed: true }]
        );
        let mut wider = method(3, "A.f", "void f()");
        wider.visibility = Some(Visibility::Public);
        let mut private = method(4, "A.f", "void f()");
        private.visibility = Some(Visibility::Private);
        let found = compare_symbols(&[private], &[wider]);
        assert_eq!(
            found.changed[0].reasons,
            vec![ChangeReason::Visibility { narrowed: false }]
        );
    }

    #[test]
    fn only_the_content_hash_makes_a_content_change() {
        let base = vec![method(1, "A.f", "void f()")];
        let target = vec![with_hash(method(2, "A.f", "void f()"), "h1")];
        let found = compare_symbols(&base, &target);
        assert_eq!(found.changed[0].reasons, vec![ChangeReason::Content]);
        assert_eq!(found.impact_subjects().len(), 0);
    }

    #[test]
    fn a_symbol_without_a_hash_changes_by_signature_or_visibility_only() {
        let mut base = method(1, "A.f", "void f()");
        base.content_hash = None;
        let target = with_hash(method(2, "A.f", "void f()"), "h9");
        assert!(compare_symbols(&[base.clone()], &[target]).is_empty());
        let mut target = method(3, "A.f", "int f()");
        target.content_hash = None;
        let found = compare_symbols(&[base], &[target]);
        assert_eq!(found.changed[0].reasons, vec![ChangeReason::Signature]);
    }

    #[test]
    fn the_same_key_in_another_file_is_a_move() {
        let base = vec![method(1, "A.f", "void f()")];
        let target = vec![in_file(method(2, "A.f", "void f()"), "src/b.rs")];
        let found = compare_symbols(&base, &target);
        assert_eq!(found.moved.len(), 1);
        assert_eq!(found.moved[0].reasons.len(), 0);
        assert!(found.added.is_empty() && found.removed.is_empty() && found.changed.is_empty());
        assert_eq!(found.impact_subjects().len(), 0);
    }

    #[test]
    fn a_renamed_symbol_is_removed_and_added_and_its_usages_are_looked_at() {
        let base = vec![with_hash(method(1, "A.old", "void old()"), "same")];
        let target = vec![with_hash(method(2, "A.fresh", "void fresh()"), "same")];
        let found = compare_symbols(&base, &target);
        assert_eq!((found.removed.len(), found.added.len()), (1, 1));
        assert_eq!(found.moved.len(), 0);
        let subjects = found.impact_subjects();
        assert_eq!(subjects.len(), 1);
        assert_eq!(subjects[0].cause, ImpactCause::Removed);
    }

    #[test]
    fn namespaces_modules_parameters_and_aliases_take_no_part() {
        let kinds = [
            SymbolKind::Namespace,
            SymbolKind::Module,
            SymbolKind::Parameter,
            SymbolKind::TypeAlias,
        ];
        for (at, kind) in kinds.into_iter().enumerate() {
            let id = u64::try_from(at).unwrap() + 1;
            let found = compare_symbols(&[], &[fact(id, kind, "A.x", None)]);
            assert!(found.is_empty(), "{kind} must not take part");
        }
        let found = compare_symbols(&[], &[fact(1, SymbolKind::EnumMember, "E.A", None)]);
        assert_eq!(found.added.len(), 1);
    }

    #[test]
    fn the_same_key_twice_pairs_by_file_and_leaves_the_rest_alone() {
        let base = vec![
            method(1, "A.f", "void f()"),
            in_file(method(2, "A.f", "void f()"), "src/b.rs"),
        ];
        let target = vec![
            in_file(method(3, "A.f", "void f()"), "src/b.rs"),
            method(4, "A.f", "void f()"),
        ];
        assert!(compare_symbols(&base, &target).is_empty());
        let three = vec![
            method(5, "A.f", "void f()"),
            in_file(method(6, "A.f", "void f()"), "src/c.rs"),
            in_file(method(7, "A.f", "void f()"), "src/d.rs"),
        ];
        let found = compare_symbols(&base[..1], &three);
        assert_eq!(found.added.len(), 2);
        assert!(found.moved.is_empty() && found.removed.is_empty());
    }

    #[test]
    fn impact_subjects_are_removed_and_signature_or_visibility_changes() {
        let base = vec![
            method(1, "A.gone", "void gone()"),
            method(2, "A.sig", "int sig()"),
            method(3, "A.body", "void body()"),
        ];
        let target = vec![
            method(12, "A.sig", "long sig()"),
            with_hash(method(13, "A.body", "void body()"), "other"),
        ];
        let found = compare_symbols(&base, &target);
        let subjects = found.impact_subjects();
        let names: Vec<&str> = subjects
            .iter()
            .map(|subject| subject.symbol.qualified_name.as_str())
            .collect();
        assert_eq!(names, vec!["A.gone", "A.sig"]);
        let touched = found.touched_in_base();
        assert_eq!(touched.len(), 3);
        assert!(touched.contains(&SymbolId::new(3)));
    }

    #[test]
    fn the_lists_are_ordered_by_file_name_and_id() {
        let target = vec![
            in_file(method(1, "B.f", "void f()"), "src/z.rs"),
            method(2, "B.g", "void g()"),
            method(3, "A.h", "void h()"),
        ];
        let found = compare_symbols(&[], &target);
        let names: Vec<&str> = found
            .added
            .iter()
            .map(|fact| fact.qualified_name.as_str())
            .collect();
        assert_eq!(names, vec!["A.h", "B.g", "B.f"]);
    }

    /// Two removed, one added, one changed and one moved symbol, of kinds and visibilities that
    /// the filter tells apart.
    fn mixed() -> codeskimr_domain::Comparison {
        let mut private = method(3, "Core.hidden", "void hidden()");
        private.visibility = Some(Visibility::Private);
        let base = vec![
            method(1, "Core.Run", "void Run()"),
            fact(2, SymbolKind::Class, "Core.Old", None),
            private,
            method(4, "Core.edit", "int edit()"),
            method(5, "Core.mv", "void mv()"),
        ];
        let target = vec![
            method(14, "Core.edit", "long edit()"),
            in_file(method(15, "Core.mv", "void mv()"), "src/b.rs"),
            method(16, "Core.Fresh", "void Fresh()"),
        ];
        compare_symbols(&base, &target)
    }

    fn names(found: &codeskimr_domain::Comparison) -> Vec<&str> {
        let removed = found
            .removed
            .iter()
            .map(|fact| fact.qualified_name.as_str());
        let added = found.added.iter().map(|fact| fact.qualified_name.as_str());
        let changed = found
            .changed
            .iter()
            .map(|it| it.target.qualified_name.as_str());
        let moved = found
            .moved
            .iter()
            .map(|it| it.target.qualified_name.as_str());
        removed.chain(added).chain(changed).chain(moved).collect()
    }

    #[test]
    fn an_empty_filter_keeps_everything() {
        let found = mixed();
        assert_eq!(found.filtered(&ChangeFilter::default()), found);
    }

    #[test]
    fn the_name_is_searched_anywhere_ignoring_case() {
        let filter = ChangeFilter {
            name: " ED ".to_owned(),
            ..ChangeFilter::default()
        };
        assert_eq!(names(&mixed().filtered(&filter)), vec!["Core.edit"]);
    }

    #[test]
    fn a_cause_keeps_only_that_list() {
        let filter = ChangeFilter {
            cause: Some(ChangeCause::Removed),
            ..ChangeFilter::default()
        };
        assert_eq!(
            names(&mixed().filtered(&filter)),
            vec!["Core.Old", "Core.Run", "Core.hidden"]
        );
    }

    #[test]
    fn kind_and_visibility_narrow_every_list() {
        let kind = ChangeFilter {
            kind: Some(SymbolKind::Class),
            ..ChangeFilter::default()
        };
        assert_eq!(names(&mixed().filtered(&kind)), vec!["Core.Old"]);
        let public = ChangeFilter {
            public_only: true,
            ..ChangeFilter::default()
        };
        assert!(!names(&mixed().filtered(&public)).contains(&"Core.hidden"));
    }

    #[test]
    fn the_whole_difference_still_tells_what_counts_as_adapted() {
        let found = mixed();
        let filter = ChangeFilter {
            name: "Run".to_owned(),
            ..ChangeFilter::default()
        };
        let kept = found.filtered(&filter);
        assert_eq!(kept.impact_subjects().len(), 1);
        assert!(found.touched_in_base().len() > kept.touched_in_base().len());
    }

    fn kind_of(id: u64, kind: SymbolKind, name: &str, signature: &str) -> SymbolFact {
        fact(id, kind, name, Some(signature))
    }

    #[test]
    fn a_type_that_got_a_new_home_is_a_move_with_its_members() {
        let base = vec![
            kind_of(
                1,
                SymbolKind::Interface,
                "api.types.Order",
                "interface Order",
            ),
            kind_of(
                2,
                SymbolKind::Property,
                "api.types.Order.quantity",
                "quantity: number",
            ),
        ];
        let target = vec![
            kind_of(
                11,
                SymbolKind::Interface,
                "domain.order.Order",
                "interface Order",
            ),
            kind_of(
                12,
                SymbolKind::Property,
                "domain.order.Order.quantity",
                "quantity: number",
            ),
        ];
        let found = compare_symbols(&base, &target);
        assert!(found.removed.is_empty() && found.added.is_empty());
        assert_eq!(found.moved.len(), 2);
        assert!(found.moved.iter().all(|matched| matched.by_shape));
    }

    #[test]
    fn a_pair_by_shape_needs_to_be_unique_on_both_sides() {
        let base = vec![kind_of(
            1,
            SymbolKind::Interface,
            "a.Order",
            "interface Order",
        )];
        let target = vec![
            kind_of(11, SymbolKind::Interface, "b.Order", "interface Order"),
            kind_of(12, SymbolKind::Interface, "c.Order", "interface Order"),
        ];
        let found = compare_symbols(&base, &target);
        assert!(found.moved.is_empty() && (found.removed.len(), found.added.len()) == (1, 2));
    }

    #[test]
    fn another_signature_is_no_pair_for_a_type() {
        let base = vec![kind_of(
            1,
            SymbolKind::Interface,
            "a.Order",
            "interface Order",
        )];
        let target = vec![kind_of(
            2,
            SymbolKind::Interface,
            "b.Order",
            "interface Order<T>",
        )];
        let found = compare_symbols(&base, &target);
        assert_eq!((found.removed.len(), found.added.len()), (1, 1));
    }

    #[test]
    fn a_member_is_not_paired_without_its_holder() {
        let base = vec![kind_of(
            1,
            SymbolKind::Property,
            "a.Order.quantity",
            "quantity: number",
        )];
        let target = vec![kind_of(
            2,
            SymbolKind::Property,
            "b.Order.quantity",
            "quantity: number",
        )];
        let found = compare_symbols(&base, &target);
        assert!(found.moved.is_empty() && (found.removed.len(), found.added.len()) == (1, 1));
    }

    #[test]
    fn a_function_of_a_module_path_name_is_paired_by_shape() {
        let signature = "pub(crate) fn resolve(argument: &str) -> u64";
        let base = vec![kind_of(
            1,
            SymbolKind::Function,
            "app::export::resolve",
            signature,
        )];
        let target = vec![kind_of(
            2,
            SymbolKind::Function,
            "app::refs::resolve",
            signature,
        )];
        let found = compare_symbols(&base, &target);
        assert!(found.removed.is_empty() && found.added.is_empty());
        assert_eq!(found.moved.len(), 1);
        assert!(found.moved[0].by_shape);
    }

    #[test]
    fn a_member_of_a_module_path_type_follows_its_holder() {
        let base = vec![
            kind_of(1, SymbolKind::Struct, "a::Order", "struct Order"),
            kind_of(
                2,
                SymbolKind::Method,
                "a::Order::total",
                "fn total(&self) -> u64",
            ),
        ];
        let target = vec![
            kind_of(11, SymbolKind::Struct, "b::Order", "struct Order"),
            kind_of(
                12,
                SymbolKind::Method,
                "b::Order::total",
                "fn total(&self) -> u64",
            ),
        ];
        let found = compare_symbols(&base, &target);
        assert!(found.removed.is_empty() && found.added.is_empty());
        assert_eq!(found.moved.len(), 2);
    }

    #[test]
    fn two_functions_of_a_module_path_name_stay_unpaired_when_not_unique() {
        let signature = "fn resolve(a: &str) -> u64";
        let base = vec![kind_of(1, SymbolKind::Function, "a::resolve", signature)];
        let target = vec![
            kind_of(2, SymbolKind::Function, "b::resolve", signature),
            kind_of(3, SymbolKind::Function, "c::resolve", signature),
        ];
        let found = compare_symbols(&base, &target);
        assert!(found.moved.is_empty() && (found.removed.len(), found.added.len()) == (1, 2));
    }

    #[test]
    fn a_member_that_changed_on_the_way_carries_its_reasons() {
        let base = vec![
            kind_of(1, SymbolKind::Interface, "a.Order", "interface Order"),
            kind_of(
                2,
                SymbolKind::Property,
                "a.Order.quantity",
                "quantity: number",
            ),
        ];
        let target = vec![
            kind_of(11, SymbolKind::Interface, "b.Order", "interface Order"),
            kind_of(
                12,
                SymbolKind::Property,
                "b.Order.quantity",
                "quantity: string",
            ),
        ];
        let found = compare_symbols(&base, &target);
        let member = found.moved.iter().find(|m| m.base.id.get() == 2).unwrap();
        assert_eq!(member.reasons, vec![ChangeReason::Signature]);
    }

    #[test]
    fn a_pair_by_key_is_not_marked_as_by_shape() {
        let base = vec![in_file(method(1, "A.f", "void f()"), "src/a.rs")];
        let target = vec![in_file(method(2, "A.f", "void f()"), "src/b.rs")];
        let found = compare_symbols(&base, &target);
        assert!(!found.moved[0].by_shape);
    }

    fn constant(id: u64, signature: &str) -> SymbolFact {
        kind_of(id, SymbolKind::Constant, "app.ALLOWED", signature)
    }

    fn reasons_of_constant(before: &str, after: &str) -> Vec<ChangeReason> {
        let found = compare_symbols(&[constant(1, before)], &[constant(2, after)]);
        assert!(!found.changed.is_empty(), "{before} -> {after}: {found:?}");
        found.changed[0].reasons.clone()
    }

    #[test]
    fn a_constant_with_another_value_of_the_same_kind_changed_in_value_only() {
        let value = vec![ChangeReason::Value];
        assert_eq!(reasons_of_constant("ALLOWED = 'a'", "ALLOWED = 'b'"), value);
        assert_eq!(reasons_of_constant("ALLOWED = 1", "ALLOWED = 2.5"), value);
        assert_eq!(
            reasons_of_constant("ALLOWED = true", "ALLOWED = false"),
            value
        );
        assert_eq!(
            reasons_of_constant("ALLOWED = ['a'] as const", "ALLOWED = ['a', 'b'] as const"),
            value
        );
        assert_eq!(
            reasons_of_constant("ALLOWED: number = 1;", "ALLOWED: number = 2;"),
            value
        );
    }

    #[test]
    fn an_object_with_the_same_keys_changed_in_value_only() {
        let value = vec![ChangeReason::Value];
        assert_eq!(
            reasons_of_constant(
                "ALLOWED = { a: 1, 'b': [1, 2] }",
                "ALLOWED = { a: 3, b: [4] }"
            ),
            value
        );
        assert_eq!(
            reasons_of_constant("ALLOWED = { a, b: f(1, 2) }", "ALLOWED = { a, b: f(3) }"),
            value
        );
    }

    #[test]
    fn an_expression_or_a_word_is_no_text_and_no_number() {
        let signature = vec![ChangeReason::Signature];
        assert_eq!(
            reasons_of_constant("ALLOWED = 'a'", "ALLOWED = 'a' + x"),
            signature
        );
        assert_eq!(
            reasons_of_constant("ALLOWED = 'a' + 'b'", "ALLOWED = 'c' + f()"),
            signature
        );
        assert_eq!(
            reasons_of_constant("ALLOWED = 5", "ALLOWED = inf"),
            signature
        );
        assert_eq!(
            reasons_of_constant("ALLOWED = 5", "ALLOWED = nan"),
            signature
        );
        assert_eq!(
            reasons_of_constant("ALLOWED = 1_000", "ALLOWED = 2_000"),
            vec![ChangeReason::Value]
        );
    }

    #[test]
    fn another_type_or_kind_of_value_stays_a_signature_change() {
        let signature = vec![ChangeReason::Signature];
        assert_eq!(
            reasons_of_constant("ALLOWED = 'a'", "ALLOWED = 5"),
            signature
        );
        assert_eq!(
            reasons_of_constant("ALLOWED: number = 1", "ALLOWED: string = 1"),
            signature
        );
        assert_eq!(
            reasons_of_constant("ALLOWED = {a: 1}", "ALLOWED = {b: 1}"),
            signature
        );
        assert_eq!(
            reasons_of_constant("ALLOWED = f(1)", "ALLOWED = f(2)"),
            signature
        );
        assert_eq!(
            reasons_of_constant("ALLOWED = ['a'] as const", "ALLOWED = ['a']"),
            signature
        );
    }

    #[test]
    fn a_value_change_cannot_break_usages_and_is_no_impact_subject() {
        let found = compare_symbols(
            &[constant(1, "ALLOWED = 'a'")],
            &[constant(2, "ALLOWED = 'b'")],
        );
        assert!(!ChangeReason::Value.can_break_usages() && found.impact_subjects().is_empty());
    }

    #[test]
    fn a_function_is_paired_by_shape_and_is_an_impact_subject_of_the_cause_moved() {
        let base = vec![kind_of(
            1,
            SymbolKind::Function,
            "a.parse",
            "parse(x: string)",
        )];
        let target = vec![kind_of(
            2,
            SymbolKind::Function,
            "b.parse",
            "parse(x: string)",
        )];
        let found = compare_symbols(&base, &target);
        let subjects = found.impact_subjects();
        assert_eq!(subjects.len(), 1);
        assert_eq!(subjects[0].cause, ImpactCause::Moved);
        assert_eq!(subjects[0].moved_to.as_ref().map(|t| t.id.get()), Some(2));
    }

    #[test]
    fn one_removed_and_one_added_of_the_same_name_is_a_changed_signature() {
        let base = vec![method(1, "A.build", "Report build(int a, int b, int c)")];
        let target = vec![method(2, "A.build", "Report build(Options options)")];
        let found = compare_symbols(&base, &target);
        assert!(found.removed.is_empty() && found.added.is_empty());
        assert_eq!(found.changed.len(), 1);
        assert_eq!(found.changed[0].reasons, vec![ChangeReason::Signature]);
        assert!(!found.changed[0].by_shape);
        let subjects = found.impact_subjects();
        assert_eq!(subjects.len(), 1);
        assert!(matches!(subjects[0].cause, ImpactCause::Changed(_)));
    }

    #[test]
    fn two_candidates_on_one_side_are_not_paired_by_name() {
        let base = vec![
            method(1, "A.build", "void build(int a)"),
            method(2, "A.build", "void build(string a)"),
        ];
        let target = vec![method(3, "A.build", "void build(Options options)")];
        let found = compare_symbols(&base, &target);
        assert_eq!((found.removed.len(), found.added.len()), (2, 1));
        assert_eq!(found.changed, Vec::new());
    }

    #[test]
    fn a_pair_by_name_in_another_file_is_a_move_with_the_reason() {
        let base = vec![method(1, "A.build", "void build(int a)")];
        let target = vec![in_file(
            method(2, "A.build", "void build(Options o)"),
            "b.cs",
        )];
        let found = compare_symbols(&base, &target);
        assert_eq!(found.moved.len(), 1);
        assert_eq!(found.moved[0].reasons, vec![ChangeReason::Signature]);
    }
}
