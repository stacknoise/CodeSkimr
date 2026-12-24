//! Issue #2164: what a scan of Rust code does with an import whose first segment is no package
//! of the project, with and without the manifest (`Cargo.toml`) that names the packages.

use std::fs;
use std::path::Path;

use codeskimr_application::ports::ProjectRepository;
use codeskimr_cli::GlobalOptions;
use codeskimr_domain::{ProjectId, ScanMode};

use crate::alert_tests::session;
use crate::config_files;
use crate::mcp_http_tests::locations;
use crate::wiring::open_store;

const PROJECT: ProjectId = ProjectId::new(1);

const MANIFEST: &str = "[package]\nname = \"tools\"\nversion = \"1.0.0\"\nedition = \"2021\"\n";
const LIBRARY: &str = "src/lib.rs";
const NODE: &str =
    "pub struct Node;\nimpl Node {\n    pub fn id(&self) -> u8 {\n        1\n    }\n}\n";
const MODULES: &str = "pub mod node;\npub mod run;\n";

/// The caller: it imports `Node` from `root` and calls `id` on a value of that type.
fn caller(root: &str) -> String {
    format!("use {root}::Node;\n\npub fn go(node: &Node) -> u8 {{\n    node.id()\n}}\n")
}

/// The calls of the method `id` that the scan of the project found, as `from -> to`.
fn calls_of_id(root: &Path, name: &str, import: &str, with_manifest: bool) -> Vec<String> {
    let folder = root.join(name);
    fs::create_dir_all(folder.join("src")).unwrap();
    if with_manifest {
        fs::write(folder.join("Cargo.toml"), MANIFEST).unwrap();
    }
    fs::write(folder.join(LIBRARY), MODULES).unwrap();
    fs::write(folder.join("src/node.rs"), NODE).unwrap();
    fs::write(folder.join("src/run.rs"), caller(import)).unwrap();
    let data = locations(&root.join(format!("{name}-data")));
    session(&folder, &data).scan_quick(ScanMode::Full).unwrap();
    let config = config_files::load(&data, &GlobalOptions::default(), None).unwrap();
    let store = open_store(&data, &config).unwrap();
    let state = store.latest_state(PROJECT).unwrap();
    let name_of = |id| {
        state
            .symbols
            .iter()
            .find(|symbol| symbol.id == id)
            .map(|symbol| symbol.qualified_name.as_str().to_owned())
            .unwrap_or_default()
    };
    store
        .latest_index(PROJECT)
        .unwrap()
        .references
        .iter()
        .filter(|reference| reference.kind.label() == "call")
        .map(|reference| format!("{} -> {}", name_of(reference.from), name_of(reference.to)))
        .filter(|line| line.ends_with("::id"))
        .collect()
}

#[test]
fn an_import_from_a_package_of_the_project_reaches_the_type_with_and_without_the_manifest() {
    let root = tempfile::tempdir().unwrap();
    let with = calls_of_id(root.path(), "with", "tools", true);
    let without = calls_of_id(root.path(), "without", "tools", false);
    assert_eq!(with.len(), 1, "{with:?}");
    // With the manifest the names start with the package (ADR 0287); without it they cannot.
    let unqualified: Vec<String> = with
        .iter()
        .map(|line| line.replace("tools::", ""))
        .collect();
    assert_eq!(unqualified, without);
}

#[test]
fn an_import_from_a_library_leaves_the_type_of_the_project_alone_when_the_packages_are_known() {
    let root = tempfile::tempdir().unwrap();
    let calls = calls_of_id(root.path(), "library", "tree_sitter", true);
    assert_eq!(calls.len(), 0, "{calls:?}");
}

#[test]
fn without_a_manifest_no_import_counts_as_one_from_a_library() {
    let root = tempfile::tempdir().unwrap();
    let calls = calls_of_id(root.path(), "unknown", "tree_sitter", false);
    assert_eq!(calls.len(), 1, "{calls:?}");
}
