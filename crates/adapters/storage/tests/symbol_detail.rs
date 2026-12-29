//! The lookup of one symbol behind the `CodeIndex` port.

#[cfg(test)]
mod common;

use codeskimr_application::ports::{CodeIndex, SnapshotStore, SymbolKey};
use codeskimr_domain::{MetricKind, QualifiedName, ScanMode, SnapshotId, SymbolId, SymbolKind};
use common::{data, file, header, metric, scanned, symbol};

const SNAPSHOT: SnapshotId = SnapshotId::new(10);

#[cfg(test)]
fn store() -> codeskimr_storage::ProjectDb {
    let symbols = vec![
        symbol(21, 11, SymbolKind::Class, "App.Order", None),
        symbol(22, 11, SymbolKind::Method, "App.Order.Total", Some(21)),
        symbol(23, 11, SymbolKind::Field, "App.Order.Id", Some(21)),
    ];
    let metrics = vec![
        metric(21, MetricKind::Loc, 40.0),
        metric(21, MetricKind::MaintainabilityIndex, 70.5),
    ];
    scanned(&[], symbols, vec![], metrics)
}

#[test]
fn finds_a_symbol_by_id_with_members_and_metrics() {
    let found = store()
        .symbol(SNAPSHOT, &SymbolKey::Id(SymbolId::new(21)))
        .unwrap()
        .unwrap();
    assert_eq!(found.symbol.qualified_name.as_str(), "App.Order");
    assert_eq!(found.path.as_str(), "src/order.cs");
    assert_eq!(found.members.len(), 2);
    assert_eq!(found.members[0].name.as_str(), "Total");
    assert_eq!(found.metrics.len(), 2);
}

#[test]
fn a_symbol_names_the_language_of_its_file() {
    let found = store()
        .symbol(SNAPSHOT, &SymbolKey::Id(SymbolId::new(22)))
        .unwrap()
        .unwrap();
    assert_eq!(found.language.as_str(), "csharp");
}

#[test]
fn finds_a_symbol_by_qualified_name() {
    let key = SymbolKey::Qualified(QualifiedName::new("App.Order.Total").unwrap());
    let found = store().symbol(SNAPSHOT, &key).unwrap().unwrap();
    assert_eq!(found.symbol.id, SymbolId::new(22));
    assert_eq!(found.symbol.parent, Some(SymbolId::new(21)));
    assert_eq!(found.members, Vec::new());
}

#[test]
fn an_unknown_symbol_is_none() {
    let key = SymbolKey::Qualified(QualifiedName::new("App.Missing").unwrap());
    assert!(store().symbol(SNAPSHOT, &key).unwrap().is_none());
    assert!(
        store()
            .symbol(SNAPSHOT, &SymbolKey::Id(SymbolId::new(99)))
            .unwrap()
            .is_none()
    );
}

#[test]
fn a_name_two_symbols_share_gives_the_lowest_id_and_counts_the_others() {
    let symbols = vec![
        symbol(21, 11, SymbolKind::Class, "App.Order", None),
        symbol(24, 11, SymbolKind::Class, "App.Order", None),
        symbol(25, 11, SymbolKind::Class, "App.Price", None),
    ];
    let store = scanned(&[], symbols, vec![], vec![]);
    let key = SymbolKey::Qualified(QualifiedName::new("App.Order").unwrap());
    let found = store.symbol(SNAPSHOT, &key).unwrap().unwrap();
    assert_eq!((found.symbol.id, found.same_name), (SymbolId::new(21), 1));
    let other = store
        .symbol(SNAPSHOT, &SymbolKey::Id(SymbolId::new(24)))
        .unwrap()
        .unwrap();
    assert_eq!(other.same_name, 1);
    let alone = store
        .symbol(SNAPSHOT, &SymbolKey::Id(SymbolId::new(25)))
        .unwrap()
        .unwrap();
    assert_eq!(alone.same_name, 0);
}

#[test]
fn the_card_of_a_symbol_has_the_same_symbol_path_and_metrics_but_no_members_and_no_count() {
    let symbols = vec![
        symbol(21, 11, SymbolKind::Class, "App.Order", None),
        symbol(24, 11, SymbolKind::Class, "App.Order", None),
    ];
    let store = scanned(&[], symbols, vec![], vec![]);
    let id = SymbolId::new(24);
    let full = store.symbol(SNAPSHOT, &SymbolKey::Id(id)).unwrap().unwrap();
    let card = store.symbol_card(SNAPSHOT, id).unwrap().unwrap();
    assert_eq!(
        (&card.symbol, &card.path, &card.language, &card.metrics),
        (&full.symbol, &full.path, &full.language, &full.metrics)
    );
    assert_eq!((card.members.len(), card.same_name), (0, 0));
    assert!(
        store
            .symbol_card(SNAPSHOT, SymbolId::new(99))
            .unwrap()
            .is_none()
    );
}

#[test]
fn the_start_lines_of_many_symbols_come_from_one_lookup_and_match_the_cards() {
    let store = store();
    let ids = [21, 22, 23, 99].map(SymbolId::new);
    let lines = store.symbol_start_lines(SNAPSHOT, &ids).unwrap();
    assert_eq!(lines.len(), 3, "an unknown id is missing from the answer");
    for id in &ids[..3] {
        let card = store.symbol_card(SNAPSHOT, *id).unwrap().unwrap();
        assert_eq!(lines.get(id), Some(&card.symbol.span.start().line));
    }
    let other = store.symbol_start_lines(SnapshotId::new(11), &ids).unwrap();
    assert!(other.is_empty(), "a snapshot that holds none of them");
    assert!(store.symbol_start_lines(SNAPSHOT, &[]).unwrap().is_empty());
}

#[test]
fn a_symbol_that_two_snapshots_share_has_one_start_line_in_each() {
    let store = store();
    let mut next = data(header(20, ScanMode::Incremental));
    next.files = vec![file(20, 21, "src/other.cs", "h-other")];
    next.symbols = vec![symbol(200, 21, SymbolKind::Class, "App.Other", None)];
    store.persist(next).unwrap();
    let ids = [SymbolId::new(21), SymbolId::new(200)];
    let older = store.symbol_start_lines(SNAPSHOT, &ids).unwrap();
    let newer = store.symbol_start_lines(SnapshotId::new(20), &ids).unwrap();
    assert_eq!(older.keys().copied().collect::<Vec<_>>(), vec![ids[0]]);
    assert_eq!(
        newer.len(),
        2,
        "the carried symbol and the new one, once each"
    );
    assert_eq!(older.get(&ids[0]), newer.get(&ids[0]));
}

#[test]
fn the_mark_of_a_test_symbol_is_stored_and_read_back() {
    let mut marked = symbol(24, 11, SymbolKind::Method, "App.Order.Checks", Some(21));
    marked.is_test = true;
    let symbols = vec![symbol(21, 11, SymbolKind::Class, "App.Order", None), marked];
    let store = scanned(&[], symbols, vec![], vec![]);
    let is_test = |id: u64| {
        store
            .symbol(SNAPSHOT, &SymbolKey::Id(SymbolId::new(id)))
            .unwrap()
            .unwrap()
            .symbol
            .is_test
    };
    assert_eq!((is_test(21), is_test(24)), (false, true));
}

#[test]
fn the_symbols_of_a_file_come_in_the_order_of_their_start() {
    let path = codeskimr_domain::RelativePath::new("src/order.cs").unwrap();
    let found = store().file_symbols(SNAPSHOT, &path).unwrap();
    let ids: Vec<u64> = found.iter().map(|symbol| symbol.id.get()).collect();
    assert_eq!(ids, [21, 22, 23]);
    let other = codeskimr_domain::RelativePath::new("src/none.cs").unwrap();
    assert_eq!(store().file_symbols(SNAPSHOT, &other).unwrap().len(), 0);
}
