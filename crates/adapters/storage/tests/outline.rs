//! The explorer tree and the member table behind the `CodeOutline` port.

#[cfg(test)]
mod common;

use codeskimr_application::ports::CodeOutline;
use codeskimr_domain::{MetricKind, SnapshotId, SymbolId, SymbolKind};
use common::{data, file, header, metric, project, scanned, symbol};

const SNAPSHOT: SnapshotId = SnapshotId::new(10);

#[cfg(test)]
fn store() -> codeskimr_storage::ProjectDb {
    let namespace = symbol(40, 11, SymbolKind::Namespace, "Shop", None);
    let cart = symbol(41, 11, SymbolKind::Class, "Shop.Cart", Some(40));
    let add = symbol(42, 11, SymbolKind::Method, "Shop.Cart.Add", Some(41));
    let id = symbol(43, 11, SymbolKind::Field, "Shop.Cart.Id", Some(41));
    let item = symbol(44, 11, SymbolKind::Interface, "Shop.IItem", Some(40));
    let line = symbol(45, 11, SymbolKind::Class, "Shop.Cart.Line", Some(41));
    let measured = vec![metric(42, MetricKind::CyclomaticComplexity, 4.0)];
    scanned(
        &[],
        vec![namespace, cart, add, id, item, line],
        vec![],
        measured,
    )
}

#[test]
fn the_outline_holds_containers_and_types_but_no_members() {
    let nodes = store().outline(SNAPSHOT).unwrap();
    let names: Vec<_> = nodes.iter().map(|n| n.qualified_name.as_str()).collect();
    assert_eq!(names, ["Shop", "Shop.Cart", "Shop.Cart.Line", "Shop.IItem"]);
}

#[cfg(test)]
/// Saves a second project with one full scan (snapshot 20) next to the one of `store()`.
fn store_second_project(
    store: &codeskimr_storage::ProjectDb,
    folder: &str,
    files: Vec<codeskimr_domain::SourceFile>,
    symbols: Vec<codeskimr_domain::Symbol>,
) {
    use codeskimr_application::ports::SnapshotStore;
    use codeskimr_domain::{ProjectId, ScanMode};
    store.save_project(&project(2, folder, &[])).unwrap();
    let mut head = header(20, ScanMode::Full);
    head.project = ProjectId::new(2);
    let mut scan = data(head);
    scan.files = files;
    scan.symbols = symbols;
    store.persist(scan).unwrap();
}

/// The symbols of all projects share one table: those of another project are not in the tree, and
/// the tree is read through the files of its snapshot (the plan is checked next to the store).
#[test]
fn the_outline_is_the_same_next_to_another_project() {
    let store = store();
    store_second_project(
        &store,
        "/work/other",
        vec![file(20, 2001, "src/other.cs", "h")],
        vec![
            symbol(2100, 2001, SymbolKind::Namespace, "Other", None),
            symbol(2101, 2001, SymbolKind::Class, "Other.Thing", Some(2100)),
        ],
    );
    let nodes = store.outline(SNAPSHOT).unwrap();
    let names: Vec<_> = nodes.iter().map(|n| n.qualified_name.as_str()).collect();
    assert_eq!(names, ["Shop", "Shop.Cart", "Shop.Cart.Line", "Shop.IItem"]);
    let other = store.outline(SnapshotId::new(20)).unwrap();
    assert_eq!(other.len(), 2);
}

#[test]
fn a_node_names_the_language_of_its_file() {
    let nodes = store().outline(SNAPSHOT).unwrap();
    assert!(nodes.iter().all(|node| node.language.as_str() == "csharp"));
}

#[test]
fn a_node_knows_its_parent_and_its_member_count() {
    let nodes = store().outline(SNAPSHOT).unwrap();
    let cart = nodes.iter().find(|n| n.name.as_str() == "Cart").unwrap();
    assert_eq!(cart.parent, Some(SymbolId::new(40)));
    assert_eq!(cart.members, 3);
}

#[test]
fn member_rows_carry_complexity_and_lines() {
    let rows = store().member_rows(SNAPSHOT, SymbolId::new(41)).unwrap();
    assert_eq!(rows.len(), 3);
    assert_eq!(rows[2].name.as_str(), "Line");
    assert_eq!(rows[2].kind, SymbolKind::Class);
    assert_eq!(rows[0].name.as_str(), "Add");
    assert_eq!(rows[0].complexity, Some(4.0));
    assert_eq!(rows[1].complexity, None);
    assert_eq!(rows[0].usages, 0);
}

#[test]
fn an_unknown_symbol_has_no_member_rows() {
    let rows = store().member_rows(SNAPSHOT, SymbolId::new(999)).unwrap();
    assert!(rows.is_empty(), "{rows:?}");
}

/// A module is `named_by_file` when its qualified name is the path of its file, which a package
/// or a namespace is not (ADR 0119): the module of an ABAP file in a package is named after the
/// package, the one of a file in the project folder keeps its path.
/// A module is `named_by_file` when its qualified name is the path of its file, which a package
/// or a namespace is not (ADR 0119): the module of an ABAP file in a package is named after the
/// package, the one of a file in the project folder keeps its path.
#[test]
fn a_module_named_after_its_file_is_told_from_one_named_after_a_package() {
    let store = store();
    store_second_project(
        &store,
        "/work/sap",
        vec![
            file(20, 2001, "src/sub/zcl_a.clas.abap", "h1"),
            file(20, 2002, "zroot.prog.abap", "h2"),
        ],
        vec![
            symbol(2100, 2001, SymbolKind::Module, "sub", None),
            symbol(2101, 2002, SymbolKind::Module, "zroot.prog.abap", None),
        ],
    );
    let nodes = store.outline(SnapshotId::new(20)).unwrap();
    let named = |name: &str| {
        nodes
            .iter()
            .find(|node| node.qualified_name.as_str() == name)
            .map(|node| node.named_by_file)
    };
    assert_eq!(named("sub"), Some(false));
    assert_eq!(named("zroot.prog.abap"), Some(true));
}

#[cfg(test)]
/// The scope that the outline names for the module with this qualified name, in a project whose
/// module of a file keeps the whole path while the symbols inside it start with the shortened one
/// (ADR 0052).
fn member_scope_of(name: &str) -> Option<String> {
    let store = store();
    let files = [
        (2001, "src/plan/planner.rs"),
        (2002, "plan/other.rs"),
        (2003, "plan/empty.rs"),
    ];
    store_second_project(
        &store,
        "/work/rust",
        files.map(|(id, path)| file(20, id, path, "h")).to_vec(),
        vec![
            symbol(2100, 2001, SymbolKind::Module, "src.plan.planner", None),
            symbol(
                2101,
                2001,
                SymbolKind::Function,
                "plan.planner.run",
                Some(2100),
            ),
            symbol(2102, 2002, SymbolKind::Module, "plan.other", None),
            symbol(
                2103,
                2002,
                SymbolKind::Function,
                "plan.other.go",
                Some(2102),
            ),
            symbol(2104, 2003, SymbolKind::Module, "plan.empty", None),
        ],
    );
    let nodes = store.outline(SnapshotId::new(20)).unwrap();
    let node = nodes
        .iter()
        .find(|node| node.qualified_name.as_str() == name)
        .unwrap();
    node.member_scope.clone()
}

/// A module whose names inside start with the shortened path tells that start.
#[test]
fn a_module_tells_what_the_names_inside_it_start_with() {
    assert_eq!(
        member_scope_of("src.plan.planner").as_deref(),
        Some("plan.planner")
    );
}

/// Where the names inside are the module's own name, or there is nothing inside, it tells nothing.
#[test]
fn a_module_with_the_same_start_or_without_symbols_tells_nothing() {
    assert_eq!(member_scope_of("plan.other"), None);
    assert_eq!(member_scope_of("plan.empty"), None);
}
