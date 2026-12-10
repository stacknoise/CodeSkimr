//! The ABAP pack (ADR 0113): names are folded to lower case, an interface method is named after
//! the method, `WHEN OTHERS` is no decision and the grammar is compiled in.

#[cfg(test)]
mod common;

#[cfg(test)]
mod tests {
    use std::path::{Path, PathBuf};
    use std::{fs, time::Duration};

    use super::common::analyze_file;
    use codeskimr_application::{ids::IdSequence, ports::FileFacts};
    use codeskimr_domain::{FolderPath, ReferenceKind, SymbolKind};
    use codeskimr_parsing::{LanguagePacks, TreeSitterAnalyzer};

    const FILE: &str = "zcl_box.clas.abap";

    fn languages() -> PathBuf {
        Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../languages")
    }

    fn analyze(source: &str) -> FileFacts {
        let folder = tempfile::tempdir().expect("folder");
        fs::write(folder.path().join(FILE), source).expect("file");
        let analyzer = TreeSitterAnalyzer::new(
            LanguagePacks::load(&languages()).expect("packs load"),
            Duration::from_secs(10),
        );
        analyze_file(
            &analyzer,
            &IdSequence::starting_at(1),
            &FolderPath::new(folder.path().to_string_lossy()).expect("root"),
            FILE,
            "abap",
        )
    }

    fn names(facts: &FileFacts) -> Vec<String> {
        facts
            .symbols
            .iter()
            .map(|symbol| symbol.qualified_name.to_string())
            .collect()
    }

    #[test]
    fn names_are_folded_to_lower_case_and_methods_belong_to_their_class() {
        let facts = analyze(
            "CLASS ZCL_Box DEFINITION PUBLIC.\n  PUBLIC SECTION.\n    METHODS Run.\nENDCLASS.\n\
             CLASS zcl_BOX IMPLEMENTATION.\n  METHOD RUN.\n    Helper( ).\n    PERFORM Do_It.\n  ENDMETHOD.\nENDCLASS.\n\
             FORM DO_IT.\nENDFORM.\n",
        );
        assert_eq!(
            names(&facts),
            ["zcl_box.clas.abap", "zcl_box", "zcl_box=>run", "do_it"]
        );
        let targets: Vec<&str> = facts
            .pending
            .iter()
            .map(|reference| reference.target.as_str())
            .collect();
        // The method `run` names itself once as a possible override of a method of a base class.
        assert_eq!(targets, ["run", "helper", "do_it"]);
    }

    #[test]
    fn an_interface_method_is_named_after_the_method() {
        let facts = analyze(
            "CLASS zcl_box DEFINITION PUBLIC.\n  PUBLIC SECTION.\n    INTERFACES zif_shape.\nENDCLASS.\n\
             CLASS zcl_box IMPLEMENTATION.\n  METHOD zif_shape~area.\n    rv = 1.\n  ENDMETHOD.\nENDCLASS.\n",
        );
        assert!(names(&facts).contains(&"zcl_box=>area".to_owned()));
    }

    #[test]
    fn only_the_abap_pack_shows_the_folder_as_the_namespace() {
        let packs = LanguagePacks::load(&languages()).unwrap();
        let from_folder: Vec<_> = packs
            .iter()
            .filter(|pack| pack.namespace_from_folder())
            .map(|pack| pack.id().as_str().to_owned())
            .collect();
        assert_eq!(from_folder, ["abap"]);
    }

    #[test]
    fn when_others_is_no_decision() {
        let facts = analyze(
            "FORM f.\n  CASE x.\n    WHEN 1.\n      a = 1.\n    WHEN 2 OR 3.\n      a = 2.\n    WHEN OTHERS.\n      a = 3.\n  ENDCASE.\nENDFORM.\n",
        );
        let decisions = facts
            .counts
            .iter()
            .filter_map(|count| count.body.map(|body| body.decisions))
            .collect::<Vec<_>>();
        assert_eq!(decisions, [3]);
    }

    #[test]
    fn constants_are_symbols_with_their_value_as_signature() {
        let facts = analyze(
            "CLASS zcl_box DEFINITION PUBLIC.\n  PUBLIC SECTION.\n    CONSTANTS gc_max TYPE i VALUE 10.\n\
             \x20   CONSTANTS: gc_a TYPE string VALUE 'x', GC_B TYPE i VALUE 2.\n    DATA gv TYPE i.\nENDCLASS.\n",
        );
        let constants: Vec<(String, Option<&str>)> = facts
            .symbols
            .iter()
            .filter(|symbol| symbol.kind == SymbolKind::Constant)
            .map(|symbol| {
                (
                    symbol.qualified_name.to_string(),
                    symbol.signature.as_deref(),
                )
            })
            .collect();
        assert_eq!(
            constants,
            [
                ("zcl_box=>gc_max".to_owned(), Some("gc_max TYPE i VALUE 10")),
                (
                    "zcl_box=>gc_a".to_owned(),
                    Some("gc_a TYPE string VALUE 'x'")
                ),
                ("zcl_box=>gc_b".to_owned(), Some("GC_B TYPE i VALUE 2")),
            ]
        );
    }

    /// The attributes and types of a definition are symbols, a variable of a method is none, and a
    /// structure is grouped like the constants of ADR 0129 (ADR 0204).
    #[test]
    fn attributes_and_types_of_a_definition_are_symbols() {
        let facts = analyze(
            "CLASS zcl_box DEFINITION PUBLIC.\n  PUBLIC SECTION.\n    TYPES ty_a TYPE i.\n    DATA gv_x TYPE i.\n    \
             CLASS-DATA: gs_a TYPE i, gs_b TYPE string.\n    DATA: BEGIN OF gs_s,\n      width TYPE i,\n    END OF gs_s.\n    METHODS m.\nENDCLASS.\n\
             CLASS zcl_box IMPLEMENTATION.\n  METHOD m.\n    DATA lv TYPE i.\n    gv_x = 1.\n  ENDMETHOD.\nENDCLASS.\n",
        );
        let found: Vec<(String, SymbolKind)> = facts
            .symbols
            .iter()
            .filter(|symbol| matches!(symbol.kind, SymbolKind::Field | SymbolKind::TypeAlias))
            .map(|symbol| (symbol.qualified_name.to_string(), symbol.kind))
            .collect();
        let expected = [
            ("zcl_box=>ty_a", SymbolKind::TypeAlias),
            ("zcl_box=>gv_x", SymbolKind::Field),
            ("zcl_box=>gs_a", SymbolKind::Field),
            ("zcl_box=>gs_b", SymbolKind::Field),
            ("zcl_box=>gs_s", SymbolKind::Field),
            ("zcl_box=>gs_s-width", SymbolKind::Field),
        ];
        let expected: Vec<(String, SymbolKind)> = expected
            .into_iter()
            .map(|(name, kind)| (name.to_owned(), kind))
            .collect();
        assert_eq!(found, expected);
    }

    #[test]
    fn a_pasted_method_matches_the_same_method_in_a_file() {
        let body = "    IF iv_weight > 30 AND iv_weight < 90.\n      rv_fee = 5.\n    ELSEIF iv_weight = 0.\n      rv_fee = 0.\n    ELSE.\n      \
                    LOOP AT mt_items INTO DATA(ls_item).\n        rv_fee = rv_fee + ls_item-fee.\n      ENDLOOP.\n    ENDIF.\n";
        let config = codeskimr_application::config::Config::defaults().expect("defaults");
        let analyzer = TreeSitterAnalyzer::new(
            LanguagePacks::load(&languages()).expect("packs load"),
            Duration::from_secs(10),
        )
        .with_fingerprints(&config.similarity)
        .expect("params");
        let file = format!(
            "CLASS zcl_box IMPLEMENTATION.\n  METHOD calculate.\n{body}  ENDMETHOD.\nENDCLASS.\n"
        );
        let pasted = format!(
            "METHOD fee.\n{}ENDMETHOD.\n",
            body.replace("iv_weight", "weight")
        );
        let language = codeskimr_domain::LanguageId::new("abap").expect("language");
        let from_file = codeskimr_application::ports::SnippetFingerprinter::fingerprint(
            &analyzer, &language, &file,
        )
        .expect("file");
        let from_paste = codeskimr_application::ports::SnippetFingerprinter::fingerprint(
            &analyzer, &language, &pasted,
        )
        .expect("paste");
        assert!(!from_paste.is_empty());
        assert!(from_paste.similarity(&from_file) > 0.8);
    }

    #[test]
    fn a_structure_is_one_constant_and_its_components_are_named_after_it() {
        let facts = analyze(
            "CLASS zcl_box DEFINITION PUBLIC.\n  PUBLIC SECTION.\n    CONSTANTS: BEGIN OF c_style,\n        a TYPE i VALUE 1,\n      END OF c_style.\n\
             \x20   CONSTANTS BEGIN OF c_other.\n    CONSTANTS b TYPE i VALUE 2.\n    CONSTANTS END OF c_other.\nENDCLASS.\n",
        );
        let constants: Vec<String> = facts
            .symbols
            .iter()
            .filter(|symbol| symbol.kind == SymbolKind::Constant)
            .map(|symbol| symbol.qualified_name.to_string())
            .collect();
        assert_eq!(
            constants,
            [
                "zcl_box=>c_style",
                "zcl_box=>c_style-a",
                "zcl_box=>c_other",
                "zcl_box=>c_other-b"
            ]
        );
    }

    #[test]
    fn a_static_use_of_a_constant_is_a_read() {
        let facts = analyze(
            "CLASS zcl_box IMPLEMENTATION.\n  METHOD run.\n    rv = zcl_other=>gc_max + zif_a=>c_low.\n    zcl_other=>go( ).\n  ENDMETHOD.\nENDCLASS.\n",
        );
        let reads: Vec<&str> = facts
            .pending
            .iter()
            .filter(|reference| reference.kind == ReferenceKind::Read)
            .map(|reference| reference.target.as_str())
            .collect();
        assert_eq!(reads, ["gc_max", "c_low"]);
    }

    fn reads(facts: &FileFacts) -> Vec<&str> {
        let mut found: Vec<&str> = facts
            .pending
            .iter()
            .filter(|reference| reference.kind == ReferenceKind::Read)
            .map(|reference| reference.target.as_str())
            .collect();
        found.sort_unstable();
        found
    }

    #[test]
    fn a_bare_name_of_a_constant_of_the_file_is_a_read() {
        let facts = analyze(
            "CLASS zcl_box DEFINITION PUBLIC.\n  PUBLIC SECTION.\n    CONSTANTS gc_max TYPE i VALUE 10.\n\
             \x20   CONSTANTS: BEGIN OF c_style,\n        width TYPE i VALUE 1,\n      END OF c_style.\nENDCLASS.\n\
             CLASS zcl_box IMPLEMENTATION.\n  METHOD run.\n    rv = Gc_Max + c_style-width + other.\n    IF c_style-height > 1.\n    ENDIF.\n  ENDMETHOD.\nENDCLASS.\n",
        );
        assert_eq!(
            reads(&facts),
            ["c_style", "c_style", "c_style-width", "gc_max"]
        );
    }

    #[test]
    fn the_declaration_of_a_constant_is_no_read_of_it() {
        let facts = analyze(
            "CLASS zcl_box DEFINITION PUBLIC.\n  PUBLIC SECTION.\n    CONSTANTS gc_max TYPE i VALUE 10.\nENDCLASS.\n",
        );
        assert_eq!(reads(&facts).len(), 0);
    }

    /// A bare name that the file declares as an attribute is a read too (ADR 0204), but its
    /// declaration is not, and a variable of the method that is no attribute finds nothing.
    #[test]
    fn a_bare_name_of_an_attribute_of_the_file_is_a_read() {
        let facts = analyze(
            "CLASS zcl_box DEFINITION PUBLIC.\n  PUBLIC SECTION.\n    DATA gv_x TYPE i.\n    METHODS run.\nENDCLASS.\n\
             CLASS zcl_box IMPLEMENTATION.\n  METHOD run.\n    DATA lv_y TYPE i.\n    lv_y = Gv_X + 1.\n  ENDMETHOD.\nENDCLASS.\n",
        );
        assert_eq!(reads(&facts), ["gv_x"]);
    }

    /// A creation calls the `constructor` of the class named in it (ADR 0205); the receiver is the
    /// class, so the call finds the constructor of that class and no other.
    #[test]
    fn a_creation_is_a_call_of_the_constructor_of_its_class() {
        let facts = analyze(
            "CLASS zcl_box IMPLEMENTATION.\n  METHOD run.\n    DATA(lo) = NEW zcl_other( ).\n    CREATE OBJECT lo2 TYPE zcl_third.\n  ENDMETHOD.\nENDCLASS.\n",
        );
        let constructors: Vec<String> = facts
            .pending
            .iter()
            .filter(|reference| reference.target.as_str() == "constructor")
            .map(|reference| format!("{:?}", reference.receiver))
            .collect();
        assert_eq!(constructors.len(), 2, "{constructors:?}");
        assert!(constructors[0].contains("zcl_other"), "{constructors:?}");
        assert!(constructors[1].contains("zcl_third"), "{constructors:?}");
    }

    #[test]
    fn a_member_of_a_structure_of_another_class_is_a_read_of_both() {
        let facts = analyze(
            "CLASS zcl_box IMPLEMENTATION.\n  METHOD run.\n    rv = zcl_other=>c_style-width.\n  ENDMETHOD.\nENDCLASS.\n",
        );
        assert_eq!(reads(&facts), ["c_style", "c_style-width"]);
    }

    fn constants(facts: &FileFacts) -> Vec<String> {
        facts
            .symbols
            .iter()
            .filter(|symbol| symbol.kind == SymbolKind::Constant)
            .map(|symbol| symbol.qualified_name.to_string())
            .collect()
    }

    #[test]
    fn structures_can_be_nested() {
        let facts = analyze(
            "CLASS zcl_box DEFINITION PUBLIC.\n  PUBLIC SECTION.\n    CONSTANTS: BEGIN OF a,\n        BEGIN OF b,\n          x TYPE i VALUE 1,\n        END OF b,\n\
             \x20       y TYPE i VALUE 2,\n      END OF a.\n    CONSTANTS z TYPE i VALUE 3.\nENDCLASS.\n",
        );
        assert_eq!(
            constants(&facts),
            [
                "zcl_box=>a",
                "zcl_box=>a-b",
                "zcl_box=>a-b-x",
                "zcl_box=>a-y",
                "zcl_box=>z"
            ]
        );
    }

    #[test]
    fn a_structure_without_end_of_names_nothing_behind_its_block() {
        let facts = analyze(
            "CLASS zcl_one DEFINITION PUBLIC.\n  PUBLIC SECTION.\n    CONSTANTS: BEGIN OF c_open,\n        x TYPE i VALUE 1.\n    METHODS run.\nENDCLASS.\n\
             CLASS zcl_two DEFINITION PUBLIC.\n  PUBLIC SECTION.\n    CONSTANTS later TYPE i VALUE 2.\n    METHODS go.\nENDCLASS.\n\
             CLASS zcl_two IMPLEMENTATION.\n  METHOD go.\n  ENDMETHOD.\nENDCLASS.\n",
        );
        let found = constants(&facts);
        assert!(found.contains(&"zcl_two=>later".to_owned()), "{found:?}");
        let names = names(&facts);
        assert!(names.contains(&"zcl_two=>go".to_owned()), "{names:?}");
        assert!(!found.iter().any(|name| name.starts_with("zcl_two=>c_open")));
    }

    #[test]
    fn a_nested_member_is_a_read_of_every_prefix() {
        let facts = analyze(
            "CLASS zcl_box DEFINITION PUBLIC.\n  PUBLIC SECTION.\n    CONSTANTS: BEGIN OF a,\n        BEGIN OF b,\n          x TYPE i VALUE 1,\n        END OF b,\n      END OF a.\nENDCLASS.\n\
             CLASS zcl_box IMPLEMENTATION.\n  METHOD run.\n    rv = a-b-x.\n  ENDMETHOD.\nENDCLASS.\n",
        );
        assert_eq!(reads(&facts), ["a", "a-b", "a-b-x"]);
    }
}
