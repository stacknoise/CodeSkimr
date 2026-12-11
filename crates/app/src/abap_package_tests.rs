//! ADR 0119: the package of an ABAP file starts the names of its symbols, and nothing else about
//! the scan changes: the references of a project in packages are those of the same code in one
//! folder, and another `STARTING_FOLDER` makes the next scan a full one.

use std::fs;
use std::path::Path;

use codeskimr_application::ports::{CodeIndex, ProjectRepository};
use codeskimr_cli::GlobalOptions;
use codeskimr_domain::{ProjectId, ScanMode, SymbolKind};

use crate::alert_tests::session;
use crate::config_files;
use crate::locations::Locations;
use crate::mcp_http_tests::locations;
use crate::wiring::open_store;

const PROJECT: ProjectId = ProjectId::new(1);

const CONFIG: &str = "<?xml version=\"1.0\"?><abapGit><DATA>\
                      <STARTING_FOLDER>/src/</STARTING_FOLDER></DATA></abapGit>";

const CALLER: &str = "CLASS zcl_caller DEFINITION PUBLIC.\n  PUBLIC SECTION.\n    METHODS go.\nENDCLASS.\n\
    CLASS zcl_caller IMPLEMENTATION.\n  METHOD go.\n    zcl_target=>run( ).\n    PERFORM do_it.\n  ENDMETHOD.\nENDCLASS.\n";
const TARGET: &str = "CLASS zcl_target DEFINITION PUBLIC.\n  PUBLIC SECTION.\n    CLASS-METHODS run.\nENDCLASS.\n\
    CLASS zcl_target IMPLEMENTATION.\n  METHOD run.\n  ENDMETHOD.\nENDCLASS.\n";
const FORM: &str = "FORM do_it.\nENDFORM.\n";

/// The files of the project in packages, and the same files together in the starting folder.
const IN_PACKAGES: &[(&str, &str)] = &[
    ("src/zfoo/zcl_caller.clas.abap", CALLER),
    ("src/zfoo/zbar/zcl_target.clas.abap", TARGET),
    ("src/zbar/zprog.prog.abap", FORM),
];
const IN_ONE_FOLDER: &[(&str, &str)] = &[
    ("src/zcl_caller.clas.abap", CALLER),
    ("src/zcl_target.clas.abap", TARGET),
    ("src/zprog.prog.abap", FORM),
];

fn write_project(folder: &Path, files: &[(&str, &str)], config: &str) {
    fs::create_dir_all(folder).unwrap();
    fs::write(folder.join(".abapgit.xml"), config).unwrap();
    for (path, text) in files {
        let file = folder.join(path);
        fs::create_dir_all(file.parent().unwrap()).unwrap();
        fs::write(file, text).unwrap();
    }
}

/// The scanned project: its qualified names of types and members, and each reference as `from ->
/// to kind confidence` with the package taken off the names.
fn scanned(locations: &Locations) -> (Vec<String>, Vec<String>) {
    let config = config_files::load(locations, &GlobalOptions::default(), None).unwrap();
    let store = open_store(locations, &config).unwrap();
    let state = store.latest_state(PROJECT).unwrap();
    let mut names: Vec<String> = state
        .symbols
        .iter()
        .filter(|symbol| symbol.kind != SymbolKind::Module)
        .map(|symbol| symbol.qualified_name.as_str().to_owned())
        .collect();
    names.sort();
    let simple = |id| {
        let symbol = state.symbols.iter().find(|symbol| symbol.id == id).unwrap();
        let name = symbol.qualified_name.as_str();
        let own = name.rsplit_once("::").map_or(name, |(_, rest)| rest);
        (symbol.kind, own.to_owned())
    };
    let mut references: Vec<String> = store
        .latest_index(PROJECT)
        .unwrap()
        .references
        .iter()
        .map(|r| {
            let (from_kind, from) = simple(r.from);
            let (_, to) = simple(r.to);
            let from = if from_kind == SymbolKind::Module {
                String::new()
            } else {
                from
            };
            format!("{from} -> {to} {} {}", r.kind.label(), r.confidence.label())
        })
        .collect();
    references.sort();
    (names, references)
}

fn scan(root: &Path, name: &str, files: &[(&str, &str)]) -> (Vec<String>, Vec<String>) {
    let folder = root.join(name);
    write_project(&folder, files, CONFIG);
    let data = locations(&root.join(format!("{name}-data")));
    session(&folder, &data).scan_quick(ScanMode::Full).unwrap();
    scanned(&data)
}

#[test]
fn the_names_of_a_project_in_packages_start_with_the_package() {
    let root = tempfile::tempdir().unwrap();
    let (names, _) = scan(root.path(), "packages", IN_PACKAGES);
    // The program file `zprog.prog.abap` holds a symbol of its own (ADR 0206).
    let mut expected = [
        "zbar::do_it",
        "zbar::zprog",
        "zfoo.zbar::zcl_target",
        "zfoo.zbar::zcl_target=>run",
        "zfoo::zcl_caller",
        "zfoo::zcl_caller=>go",
    ];
    expected.sort_unstable();
    assert_eq!(names, expected);
}

#[test]
fn the_references_are_the_same_in_packages_and_in_one_folder() {
    let root = tempfile::tempdir().unwrap();
    let (_, in_packages) = scan(root.path(), "packages", IN_PACKAGES);
    let (_, in_one_folder) = scan(root.path(), "one", IN_ONE_FOLDER);
    assert!(!in_one_folder.is_empty(), "the control has usages");
    assert_eq!(in_packages, in_one_folder);
}

#[test]
fn another_starting_folder_makes_the_next_scan_a_full_scan_with_other_names() {
    let root = tempfile::tempdir().unwrap();
    let folder = root.path().join("project");
    write_project(&folder, IN_PACKAGES, CONFIG);
    let data = locations(&root.path().join("data"));
    let session = session(&folder, &data);
    session.scan_quick(ScanMode::Full).unwrap();
    session.scan_quick(ScanMode::Incremental).unwrap();
    assert_eq!(mode_of(&data), ScanMode::Incremental, "the same folder");

    fs::write(
        folder.join(".abapgit.xml"),
        CONFIG.replace("/src/", "/src/zfoo/"),
    )
    .unwrap();
    session.scan_quick(ScanMode::Incremental).unwrap();
    assert_eq!(mode_of(&data), ScanMode::Full, "another folder");
    let (names, _) = scanned(&data);
    assert!(names.contains(&"zbar::zcl_target".to_owned()), "{names:?}");
}

fn mode_of(locations: &Locations) -> ScanMode {
    let config = config_files::load(locations, &GlobalOptions::default(), None).unwrap();
    let store = open_store(locations, &config).unwrap();
    store.latest_snapshot(PROJECT).unwrap().unwrap().mode
}
