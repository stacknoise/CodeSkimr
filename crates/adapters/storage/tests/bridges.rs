//! The symbols that the bridge rules ask about, read through the `BridgeSymbols` port.

#[cfg(test)]
mod common;

#[cfg(test)]
mod tests {
    use super::common::{scanned, symbol};
    use codeskimr_application::ports::BridgeSymbols;
    use codeskimr_domain::{SnapshotId, SymbolKind};

    const SNAPSHOT: SnapshotId = SnapshotId::new(10);

    #[test]
    fn every_symbol_of_the_snapshot_comes_with_its_language_path_and_name() {
        let store = scanned(
            &[],
            vec![
                symbol(40, 11, SymbolKind::Namespace, "Shop", None),
                symbol(41, 11, SymbolKind::Class, "Shop.Cart", Some(40)),
            ],
            vec![],
            vec![],
        );
        let mut found = store.bridge_symbols(SNAPSHOT).unwrap();
        found.sort_by_key(|symbol| symbol.id);
        let names: Vec<_> = found
            .iter()
            .map(|symbol| symbol.qualified_name.as_str())
            .collect();
        assert_eq!(names, ["Shop", "Shop.Cart"]);
        assert!(found.iter().all(|symbol| symbol.language == "csharp"));
        assert!(found.iter().all(|symbol| !symbol.path.is_empty()));
    }

    #[test]
    fn a_snapshot_that_is_not_stored_has_no_symbols() {
        let store = scanned(&[], vec![], vec![], vec![]);
        assert!(
            store
                .bridge_symbols(SnapshotId::new(99))
                .unwrap()
                .is_empty()
        );
    }
}
