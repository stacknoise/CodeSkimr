//! The index that `tools/abaplint-scip` writes for its fixture (regenerate it with the command in
//! `tools/abaplint-scip/README.md`) is read by the decoder, and what abaplint resolved is in it.

use codeskimr_scip::{ScipIndex, decode_index};

use crate::common::LIMIT;

const FIXTURE: &[u8] = include_bytes!("../../../../../tools/abaplint-scip/tests/expected.scip");
const PREFIX: &str = "scip-abap abapgit abapgit v1 src/pkg/";

/// The definitions and uses of a symbol in the document of `path`: (is definition, line).
fn uses(path: &str, symbol: &str) -> Vec<(bool, u32)> {
    let index = decode_index(FIXTURE, LIMIT).expect("decodes");
    let document = index
        .documents
        .iter()
        .find(|document| document.path.as_str() == path)
        .expect("document");
    let wanted = format!("{PREFIX}{symbol}");
    document
        .occurrences
        .iter()
        .filter(|occurrence| index.symbol(occurrence.symbol) == Some(wanted.as_str()))
        .map(|occurrence| (occurrence.is_definition(), occurrence.range.start().line))
        .collect()
}

/// Every symbol that an occurrence of the fixture index names.
fn all_symbols(index: &ScipIndex) -> Vec<&str> {
    index
        .documents
        .iter()
        .flat_map(|document| &document.occurrences)
        .filter_map(|occurrence| index.symbol(occurrence.symbol))
        .collect()
}

#[test]
fn a_static_call_is_a_use_of_the_method_of_the_class_it_names() {
    let found = uses("src/pkg/zcl_b.clas.abap", "zcl_a#create().");
    assert_eq!(found, [(false, 11)]);
}

#[test]
fn an_instance_call_and_a_constant_are_uses_of_their_definitions() {
    assert_eq!(
        uses("src/pkg/zcl_b.clas.abap", "zcl_a#run()."),
        [(false, 12)]
    );
    assert_eq!(
        uses("src/pkg/zcl_b.clas.abap", "zcl_a#c_limit."),
        [(false, 14)]
    );
    assert_eq!(
        uses("src/pkg/zcl_a.clas.abap", "zcl_a#c_limit."),
        [(true, 2)]
    );
}

#[test]
fn a_class_outside_the_project_has_no_occurrence() {
    let index = decode_index(FIXTURE, LIMIT).expect("decodes");
    let names = all_symbols(&index);
    assert_ne!(names.len(), 0);
    assert!(names.iter().all(|symbol| !symbol.contains("cl_outside")));
}

/// A SCIP symbol has four fields before its descriptors; with three the first descriptor is read as
/// the fourth field and the importer maps nothing (found by the first real run on abap2xlsx).
#[test]
fn every_symbol_has_the_four_header_fields_of_scip() {
    let index = decode_index(FIXTURE, LIMIT).expect("decodes");
    let symbols = all_symbols(&index);
    assert_ne!(symbols.len(), 0);
    for symbol in symbols {
        let fields: Vec<&str> = symbol.splitn(5, ' ').collect();
        assert_eq!(fields.len(), 5, "{symbol}");
        assert_eq!(
            fields[..4],
            ["scip-abap", "abapgit", "abapgit", "v1"],
            "{symbol}"
        );
        assert!(!fields[4].contains(' '), "{symbol}");
    }
}

/// Level 1 has a class method at its implementation, not at the declaration in the definition part;
/// the index defines it in the same place, or the importer cannot map the definition.
#[test]
fn a_class_method_is_defined_at_its_implementation() {
    assert_eq!(
        uses("src/pkg/zcl_a.clas.abap", "zcl_a#create()."),
        [(true, 11)]
    );
    assert_eq!(
        uses("src/pkg/zcl_a.clas.abap", "zcl_a#run()."),
        [(true, 14)]
    );
}

/// Level 1 has a field for `DATA` and a type alias for `TYPES` of a class (ADR 0204), so the index
/// defines them at their declaration and writes their uses (#1342); a use is where one is read or
/// written, or where the type is named.
#[test]
fn an_attribute_and_a_type_are_defined_and_used() {
    assert_eq!(
        uses("src/pkg/zcl_a.clas.abap", "zcl_a#mv_count."),
        [(true, 5), (false, 15), (false, 15)]
    );
    assert_eq!(
        uses("src/pkg/zcl_a.clas.abap", "zcl_a#ty_amount#"),
        [(true, 6), (false, 7)]
    );
}

#[test]
fn an_interface_method_is_defined_at_its_declaration_and_its_implementation_is_a_use() {
    assert_eq!(
        uses("src/pkg/zif_c.intf.abap", "zif_c#ping()."),
        [(true, 1)]
    );
    // `METHOD zif_c~ping` is a use of the method of the interface, not a second definition (#1399).
    assert_eq!(
        uses("src/pkg/zcl_c.clas.abap", "zif_c#ping()."),
        [(false, 6)]
    );
}

#[test]
fn the_class_and_its_method_implementation_name_the_interface() {
    // `INTERFACES zif_c` and the `zif_c` of `METHOD zif_c~ping`.
    assert_eq!(
        uses("src/pkg/zcl_c.clas.abap", "zif_c#"),
        [(false, 2), (false, 6)]
    );
}
