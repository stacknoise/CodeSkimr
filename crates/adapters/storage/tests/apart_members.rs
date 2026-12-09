//! A member written apart from its type gets the type as parent (issue #1320).

#[cfg(test)]
mod common;

use codeskimr_application::ports::CodeOutline;
use codeskimr_domain::{SnapshotId, SymbolId, SymbolKind};
use common::{scanned, symbol};

const SNAPSHOT: SnapshotId = SnapshotId::new(10);

#[cfg(test)]
fn members_of(store: &codeskimr_storage::ProjectDb, owner: u64) -> Vec<String> {
    store
        .member_rows(SNAPSHOT, SymbolId::new(owner))
        .unwrap()
        .into_iter()
        .map(|row| row.name.to_string())
        .collect()
}

#[test]
fn a_method_whose_qualified_name_names_a_type_becomes_its_member() {
    let module = symbol(40, 11, SymbolKind::Module, "Shop", None);
    let cart = symbol(41, 11, SymbolKind::Class, "Shop.Cart", Some(40));
    let apart = symbol(42, 11, SymbolKind::Method, "Shop.Cart.Add", Some(40));
    let own = symbol(43, 11, SymbolKind::Method, "Shop.Cart.Remove", Some(41));
    let store = scanned(&[], vec![module, cart, apart, own], vec![], vec![]);
    assert_eq!(members_of(&store, 41), ["Add", "Remove"]);
}

#[test]
fn a_name_that_two_types_bear_leaves_the_method_where_it_is() {
    let module = symbol(40, 11, SymbolKind::Module, "Shop", None);
    let first = symbol(41, 11, SymbolKind::Class, "Shop.Cart", Some(40));
    let second = symbol(42, 11, SymbolKind::Class, "Shop.Cart", Some(40));
    let apart = symbol(43, 11, SymbolKind::Method, "Shop.Cart.Add", Some(40));
    let store = scanned(&[], vec![module, first, second, apart], vec![], vec![]);
    assert!(members_of(&store, 41).is_empty());
    assert!(members_of(&store, 42).is_empty());
    assert!(members_of(&store, 40).contains(&"Add".to_owned()));
}
