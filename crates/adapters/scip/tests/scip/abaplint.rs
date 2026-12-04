//! The index that `tools/abaplint-scip` writes for its fixture (regenerate it with the command in
//! `tools/abaplint-scip/README.md`) is read by the decoder, and what abaplint resolved is in it.

use codeskimr_scip::decode_index;

use crate::common::LIMIT;

const FIXTURE: &[u8] = include_bytes!("../../../../../tools/abaplint-scip/tests/expected.scip");
const PREFIX: &str = "scip-abap abapgit v1 src/pkg/";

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
    let names: Vec<&str> = index
        .documents
        .iter()
        .flat_map(|document| &document.occurrences)
        .filter_map(|occurrence| index.symbol(occurrence.symbol))
        .collect();
    assert_ne!(names.len(), 0);
    assert!(names.iter().all(|symbol| !symbol.contains("cl_outside")));
}

#[test]
fn an_interface_method_is_defined_at_its_declaration_only() {
    assert_eq!(
        uses("src/pkg/zif_c.intf.abap", "zif_c#ping()."),
        [(true, 1)]
    );
    assert_eq!(uses("src/pkg/zcl_c.clas.abap", "zif_c#ping()."), []);
}

#[test]
fn the_implementation_of_an_interface_method_is_a_use_of_the_interface() {
    // `INTERFACES zif_c` and `METHOD zif_c~ping` both name the interface; the second line gives
    // no definition of its own and no use of the method itself (a limit of the resolver, #1399).
    assert_eq!(
        uses("src/pkg/zcl_c.clas.abap", "zif_c#"),
        [(false, 2), (false, 6)]
    );
}
