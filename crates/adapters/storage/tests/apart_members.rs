//! A member written apart from its type is linked to the type, per snapshot (issue #1320).

#[cfg(test)]
mod common;

use codeskimr_application::ports::{CodeOutline, SnapshotStore};
use codeskimr_domain::{RelativePath, ScanMode, SnapshotId, SymbolId, SymbolKind};
use common::{data, file, header, registered_store, scanned, symbol};

const SNAPSHOT: SnapshotId = SnapshotId::new(10);

#[cfg(test)]
fn members_in(store: &codeskimr_storage::ProjectDb, snapshot: u64, owner: u64) -> Vec<String> {
    store
        .member_rows(SnapshotId::new(snapshot), SymbolId::new(owner))
        .unwrap()
        .into_iter()
        .map(|row| row.name.to_string())
        .collect()
}

#[cfg(test)]
fn members_of(store: &codeskimr_storage::ProjectDb, owner: u64) -> Vec<String> {
    members_in(store, SNAPSHOT.get(), owner)
}

#[test]
fn a_method_whose_qualified_name_names_a_type_becomes_its_member() {
    let module = symbol(40, 11, SymbolKind::Module, "Shop", None);
    let cart = symbol(41, 11, SymbolKind::Class, "Shop.Cart", Some(40));
    let apart = symbol(42, 11, SymbolKind::Method, "Shop.Cart.Add", Some(40));
    let own = symbol(43, 11, SymbolKind::Method, "Shop.Cart.Remove", Some(41));
    let store = scanned(&[], vec![module, cart, apart, own], vec![], vec![]);
    assert_eq!(members_of(&store, 41), ["Add", "Remove"]);
    let summary = store
        .type_summary(SNAPSHOT, SymbolId::new(41))
        .unwrap()
        .unwrap();
    assert_eq!(summary.members, 2);
}

#[test]
fn a_name_that_two_types_bear_leaves_the_method_where_it_is() {
    let module = symbol(40, 11, SymbolKind::Module, "Shop", None);
    let first = symbol(41, 11, SymbolKind::Class, "Shop.Cart", Some(40));
    let second = symbol(42, 11, SymbolKind::Class, "Shop.Cart", Some(40));
    let apart = symbol(43, 11, SymbolKind::Method, "Shop.Cart.Add", Some(40));
    let store = scanned(&[], vec![module, first, second, apart], vec![], vec![]);
    assert_eq!(members_of(&store, 41), Vec::<String>::new());
    assert_eq!(members_of(&store, 42), Vec::<String>::new());
    assert!(members_of(&store, 40).contains(&"Add".to_owned()));
}

/// The rows of the symbols are shared by the snapshots that hold their file: a later snapshot
/// without the file of the type shows the method under its module again, and the earlier one keeps
/// the link.
#[test]
fn another_snapshot_without_the_type_file_is_not_affected() {
    let store = registered_store();
    let mut first = data(header(10, ScanMode::Full));
    first.files = vec![file(10, 11, "a.cs", "ha"), file(10, 12, "b.cs", "hb")];
    first.symbols = vec![
        symbol(40, 11, SymbolKind::Module, "Shop", None),
        symbol(42, 11, SymbolKind::Method, "Shop.Cart.Add", Some(40)),
        symbol(41, 12, SymbolKind::Class, "Shop.Cart", None),
    ];
    store.persist(first).unwrap();
    let mut second = data(header(20, ScanMode::Incremental));
    second.removed = vec![RelativePath::new("b.cs").unwrap()];
    store.persist(second).unwrap();
    assert_eq!(members_in(&store, 10, 41), ["Add"]);
    assert!(members_in(&store, 20, 40).contains(&"Add".to_owned()));
}

/// The member count of the outline is the count of the view `symbols`: a member written apart
/// from its type counts for the type and no longer for the module that its row names as parent.
#[test]
fn the_outline_counts_a_linked_member_for_its_type_and_not_for_its_module() {
    let module = symbol(40, 11, SymbolKind::Module, "Shop", None);
    let cart = symbol(41, 11, SymbolKind::Class, "Shop.Cart", Some(40));
    let apart = symbol(42, 11, SymbolKind::Method, "Shop.Cart.Add", Some(40));
    let own = symbol(43, 11, SymbolKind::Method, "Shop.Cart.Remove", Some(41));
    let store = scanned(&[], vec![module, cart, apart, own], vec![], vec![]);
    let nodes = store.outline(SNAPSHOT).unwrap();
    let count = |name: &str| {
        nodes
            .iter()
            .find(|n| n.name.as_str() == name)
            .unwrap()
            .members
    };
    assert_eq!(count("Cart"), 2);
    assert_eq!(count("Shop"), 1);
    assert_eq!(count("Cart") as usize, members_of(&store, 41).len());
    assert_eq!(count("Shop") as usize, members_of(&store, 40).len());
}
