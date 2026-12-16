//! What the ABAP pack and the resolver find together: types, base types, receivers, declared types,
//! function modules and overrides (ADR 0178).

#[cfg(test)]
mod common;
#[cfg(test)]
mod tests {
    use std::collections::{BTreeSet, HashSet};
    use std::path::Path;
    use std::time::Duration;

    use codeskimr_application::cancel::CancelToken;
    use codeskimr_application::ids::IdSequence;
    use codeskimr_application::ports::{FileAnalyzer, FileFacts, Reach, ReferenceResolver};
    use codeskimr_application::resolve::ScopedResolver;
    use codeskimr_domain::{Confidence, FolderPath, LanguageId, ReferenceKind};
    use codeskimr_parsing::{LanguagePacks, TreeSitterAnalyzer};

    const FILES: [&str; 9] = [
        "zcl_base.clas.abap",
        "zcl_child.clas.abap",
        "zcl_other.clas.abap",
        "zcl_user.clas.abap",
        "zcx_failure.clas.abap",
        "zif_shape.intf.abap",
        "zsend.prog.abap",
        "zmain.prog.abap",
        "zinc.prog.abap",
    ];

    /// One resolved reference: file, zero-based line, kind, confidence and qualified target.
    type Found = (String, u32, ReferenceKind, Confidence, String);

    /// Analyzes the fixture files with the packs of the repository.
    fn analyzed() -> (TreeSitterAnalyzer, Vec<FileFacts>) {
        let languages = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../languages");
        let root = languages.join("abap/tests/resolve");
        let analyzer = TreeSitterAnalyzer::new(
            LanguagePacks::load(&languages).expect("packs"),
            Duration::from_secs(10),
        );
        let root = FolderPath::new(root.to_string_lossy()).expect("root");
        let ids = IdSequence::starting_at(1);
        let facts = FILES
            .iter()
            .map(|file| super::common::analyze_file(&analyzer, &ids, &root, file, "abap"))
            .collect();
        (analyzer, facts)
    }

    /// Resolves the fixture files with the flat namespace of the pack switched on, as a scan does.
    fn resolved() -> Vec<Found> {
        let (analyzer, facts) = analyzed();
        let language = LanguageId::new("abap").expect("language");
        assert!(analyzer.names_are_global(&language));
        let symbols: Vec<_> = facts.iter().flat_map(|f| f.symbols.clone()).collect();
        let pending: Vec<_> = facts.iter().flat_map(|f| f.pending.clone()).collect();
        let reach = Reach {
            global_files: facts.iter().map(|f| f.file.id).collect::<HashSet<_>>(),
            ..Reach::default()
        };
        let ids = IdSequence::starting_at(1_000_000);
        let found = ScopedResolver::default()
            .resolve(&symbols, &pending, &reach, (&ids, &CancelToken::new()))
            .expect("resolves")
            .references;
        let name_of = |id| {
            symbols
                .iter()
                .find(|s| s.id == id)
                .map(|s| s.qualified_name.to_string())
                .unwrap_or_default()
        };
        let path_of = |id| {
            facts
                .iter()
                .find(|f| f.file.id == id)
                .map(|f| f.file.path.to_string())
                .unwrap_or_default()
        };
        found
            .iter()
            .map(|r| {
                (
                    path_of(r.file),
                    r.span.start().line,
                    r.kind,
                    r.confidence,
                    name_of(r.to),
                )
            })
            .collect()
    }

    /// The targets (qualified, with confidence) of the references of `kind` in `file` on `line`.
    fn at(found: &[Found], file: &str, line: u32, kind: ReferenceKind) -> BTreeSet<String> {
        found
            .iter()
            .filter(|(f, l, k, _, _)| f.ends_with(file) && *l == line && *k == kind)
            .map(|(.., confidence, target)| format!("{target}:{confidence:?}"))
            .collect()
    }

    fn set(items: &[&str]) -> BTreeSet<String> {
        items.iter().map(|item| (*item).to_owned()).collect()
    }

    #[test]
    fn a_class_or_interface_named_in_a_declaration_is_a_certain_type_use() {
        let found = resolved();
        // `RETURNING VALUE(ro_child) TYPE REF TO zcl_child`
        let line = at(&found, "zcl_base.clas.abap", 5, ReferenceKind::TypeUse);
        assert_eq!(line, set(&["zcl_child:Certain"]));
        // `NEW zcl_child( )` and `RAISE EXCEPTION TYPE zcx_failure`
        let created = at(&found, "zcl_base.clas.abap", 13, ReferenceKind::TypeUse);
        assert_eq!(created, set(&["zcl_child:Certain"]));
        let raised = at(&found, "zcl_child.clas.abap", 21, ReferenceKind::TypeUse);
        assert_eq!(raised, set(&["zcx_failure:Certain"]));
    }

    #[test]
    fn base_class_and_interface_are_found_and_methods_override() {
        let found = resolved();
        let base = at(&found, "zcl_child.clas.abap", 0, ReferenceKind::Inherit);
        assert_eq!(base, set(&["zcl_base:Certain"]));
        let interface = at(&found, "zcl_child.clas.abap", 2, ReferenceKind::Implement);
        assert_eq!(interface, set(&["zif_shape:Certain"]));
        let redefined = at(&found, "zcl_child.clas.abap", 9, ReferenceKind::Override);
        assert_eq!(redefined, set(&["zcl_base=>get_title:Certain"]));
        let implemented = at(&found, "zcl_child.clas.abap", 12, ReferenceKind::Override);
        assert!(
            implemented.contains("zif_shape=>area:Probable"),
            "{implemented:?}"
        );
    }

    #[test]
    fn the_declared_type_of_the_receiver_picks_the_method() {
        let found = resolved();
        // `lo_other->get_title( )`: three classes have this method, the declared type picks one.
        let other = at(&found, "zcl_base.clas.abap", 14, ReferenceKind::Call);
        assert_eq!(other, set(&["zcl_other=>get_title:Certain"]));
        // `me->get_title( )` and the bare `get_title( )` are the method of the own class.
        for line in [16, 17] {
            let own = at(&found, "zcl_base.clas.abap", line, ReferenceKind::Call);
            assert!(own.contains("zcl_base=>get_title:Probable"), "{own:?}");
        }
        // A parameter of the type `zcl_base` reaches the method of it.
        let parameter = at(&found, "zcl_child.clas.abap", 16, ReferenceKind::Call);
        assert!(
            parameter.contains("zcl_base=>get_title:Probable"),
            "{parameter:?}"
        );
        // `ro_child` is declared as `zcl_child`: its redefinition is found, and no subclass can
        // replace it, so the call is certain.
        let child = at(&found, "zcl_base.clas.abap", 15, ReferenceKind::Call);
        assert_eq!(child, set(&["zcl_child=>get_title:Certain"]));
        // A static call names its class.
        let static_call = at(&found, "zcl_child.clas.abap", 19, ReferenceKind::Call);
        assert_eq!(static_call, set(&["zcl_other=>get_title:Certain"]));
        // The constant of a class named in front of `=>`.
        let constant = at(&found, "zcl_child.clas.abap", 18, ReferenceKind::Read);
        assert_eq!(constant, set(&["zcl_base=>c_limit:Certain"]));
    }

    #[test]
    fn a_static_call_of_a_class_outside_the_project_is_no_use_of_a_same_named_method() {
        let found = resolved();
        // `cl_outside=>get_title( )`: the class stands in the call, the name alone proves nothing.
        let outside = at(&found, "zsend.prog.abap", 5, ReferenceKind::Call);
        assert!(outside.is_empty(), "{outside:?}");
        let inside = at(&found, "zsend.prog.abap", 6, ReferenceKind::Call);
        assert_eq!(inside, set(&["zcl_other=>get_title:Certain"]));
    }

    #[test]
    fn a_function_module_is_found_by_the_name_in_the_quotes() {
        let found = resolved();
        let module = at(&found, "zcl_child.clas.abap", 20, ReferenceKind::Call);
        assert_eq!(module, set(&["z_send_it:Certain"]));
    }

    #[test]
    fn a_creation_is_a_certain_call_of_the_constructor_of_its_class() {
        let found = resolved();
        // `NEW zcl_other( )` and `CREATE OBJECT go_third TYPE zcl_other` (ADR 0206)
        for line in [7, 8] {
            let created = at(&found, "zsend.prog.abap", line, ReferenceKind::Call);
            assert_eq!(created, set(&["zcl_other=>constructor:Certain"]), "{line}");
        }
    }

    #[test]
    fn events_and_handlers_are_found() {
        let found = resolved();
        // `RAISE EVENT clicked` in the class that declares the event.
        let raised = at(&found, "zcl_other.clas.abap", 14, ReferenceKind::Call);
        assert_eq!(raised, set(&["zcl_other=>clicked:Certain"]));
        // `METHODS on_click FOR EVENT clicked OF zcl_other`
        let handled = at(&found, "zsend.prog.abap", 13, ReferenceKind::Read);
        assert_eq!(handled, set(&["zcl_other=>clicked:Certain"]));
        // `SET HANDLER go_other->fire` and `SET HANDLER zcl_other=>get_title`
        let first = at(&found, "zsend.prog.abap", 9, ReferenceKind::Call);
        assert_eq!(first, set(&["zcl_other=>fire:Certain"]));
        let second = at(&found, "zsend.prog.abap", 10, ReferenceKind::Call);
        assert_eq!(second, set(&["zcl_other=>get_title:Certain"]));
    }

    #[test]
    fn a_program_or_include_is_reached_by_the_name_of_its_file() {
        let found = resolved();
        // `SUBMIT zmain AND RETURN.` and `INCLUDE zinc.`
        let submit = at(&found, "zsend.prog.abap", 15, ReferenceKind::Call);
        assert_eq!(submit, set(&["zmain:Certain"]));
        let include = at(&found, "zsend.prog.abap", 16, ReferenceKind::Call);
        assert_eq!(include, set(&["zinc:Certain"]));
        // `INCLUDE TYPE zs_row.` and an include that is no file of the project find nothing.
        assert!(at(&found, "zsend.prog.abap", 17, ReferenceKind::Call).is_empty());
        assert!(at(&found, "zsend.prog.abap", 18, ReferenceKind::Call).is_empty());
    }

    #[test]
    fn the_result_type_of_a_method_types_a_variable_and_a_chained_call() {
        let found = resolved();
        // `make_child` returns `zcl_child`, so `lo_child->get_title( )` is the redefinition of it
        // although three classes have a method of this name.
        let variable = at(&found, "zcl_user.clas.abap", 9, ReferenceKind::Call);
        assert_eq!(variable, set(&["zcl_child=>get_title:Certain"]));
        // The same for a call on the result of the call.
        let chained = at(&found, "zcl_user.clas.abap", 10, ReferenceKind::Call);
        assert_eq!(
            chained,
            set(&[
                "zcl_base=>make_child:Certain",
                "zcl_child=>get_title:Certain"
            ])
        );
        // A callable that no symbol of the project bears gives no type: the guess by name stays.
        let unknown = at(&found, "zcl_user.clas.abap", 12, ReferenceKind::Call);
        assert!(unknown.len() > 1, "{unknown:?}");
    }
}
