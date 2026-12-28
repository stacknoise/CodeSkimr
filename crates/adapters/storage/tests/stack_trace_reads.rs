//! The two reads that map a stack trace onto a snapshot (ADR 0311): the files whose path ends
//! with a text and the symbols with one qualified name.

#[cfg(test)]
mod common;

use codeskimr_application::ports::{CodeIndex, SnapshotStore};
use codeskimr_domain::{QualifiedName, ScanMode, SnapshotId, SymbolKind};
use common::{data, file, header, project, store, symbol};

#[cfg(test)]
mod tests {
    use super::*;
    const SNAPSHOT: SnapshotId = SnapshotId::new(10);
    const LIMIT: u32 = 100;

    fn paths() -> codeskimr_storage::ProjectDb {
        let store = store(3);
        store.save_project(&project(1, "/work/app", &[])).unwrap();
        let mut scan = data(header(10, ScanMode::Full));
        scan.files = vec![
            file(10, 11, "src/Shop.Orders/OrderService.cs", "a"),
            file(10, 12, "tools/OrderService.cs", "b"),
            file(10, 13, "src/Shop_50%/Odd.cs", "c"),
            file(10, 14, "src/Shop.Orders/orderservice.cs", "d"),
        ];
        scan.symbols = vec![
            symbol(
                21,
                11,
                SymbolKind::Method,
                "Shop.Orders.OrderService.Find",
                None,
            ),
            symbol(
                22,
                11,
                SymbolKind::Method,
                "Shop.Orders.OrderService.Find",
                None,
            ),
            symbol(
                23,
                11,
                SymbolKind::Method,
                "Shop.Orders.OrderService.Other",
                None,
            ),
        ];
        store.persist(scan).unwrap();
        store
    }

    fn ending(tail: &str, ignore_case: bool) -> Vec<String> {
        paths()
            .files_ending_with(SNAPSHOT, tail, ignore_case, LIMIT)
            .unwrap()
            .iter()
            .map(|path| path.as_str().to_owned())
            .collect()
    }

    /// A snapshot with this many files, for the time of one query on a large project.
    const LARGE_PROJECT_FILES: u64 = 100_000;
    /// What one path query may take on it: the time budget of a trace is checked between queries,
    /// so one query is the most it can overrun by.
    const LARGE_QUERY_LIMIT: std::time::Duration = std::time::Duration::from_secs(1);

    #[test]
    fn one_path_query_on_a_large_project_stays_far_inside_the_time_budget() {
        let store = store(3);
        store.save_project(&project(1, "/work/app", &[])).unwrap();
        let mut scan = data(header(10, ScanMode::Full));
        scan.files = (0..LARGE_PROJECT_FILES)
            .map(|number| {
                let path = format!("src/part{}/module{number}/Service{number}.cs", number % 97);
                file(10, 1_000 + number, &path, "h")
            })
            .collect();
        store.persist(scan).unwrap();
        for (tail, ignore_case) in [("Service99999.cs", false), ("module77/service77.cs", true)] {
            let started = std::time::Instant::now();
            let found = store
                .files_ending_with(SNAPSHOT, tail, ignore_case, LIMIT)
                .unwrap();
            assert_eq!(found.len(), 1, "{tail}");
            assert!(
                started.elapsed() < LARGE_QUERY_LIMIT,
                "{:?}",
                started.elapsed()
            );
        }
    }

    #[test]
    fn files_are_found_by_the_end_of_the_path() {
        assert_eq!(
            ending("OrderService.cs", false),
            vec!["src/Shop.Orders/OrderService.cs", "tools/OrderService.cs"]
        );
        assert_eq!(
            ending("Shop.Orders/OrderService.cs", false),
            vec!["src/Shop.Orders/OrderService.cs"]
        );
    }

    #[test]
    fn percent_and_underscore_are_no_wildcards() {
        assert_eq!(ending("%.cs", false), Vec::<String>::new());
        assert_eq!(ending("Order_ervice.cs", false), Vec::<String>::new());
        assert_eq!(
            ending("Shop_50%/Odd.cs", false),
            vec!["src/Shop_50%/Odd.cs"]
        );
    }

    #[test]
    fn case_counts_unless_it_is_ignored() {
        assert_eq!(ending("ORDERSERVICE.CS", false), Vec::<String>::new());
        assert_eq!(ending("ORDERSERVICE.CS", true).len(), 3);
    }

    #[test]
    fn the_limit_cuts_the_list() {
        let found = paths()
            .files_ending_with(SNAPSHOT, "OrderService.cs", false, 1)
            .unwrap();
        assert_eq!(found.len(), 1);
    }

    #[test]
    fn every_symbol_of_a_name_comes_with_its_file() {
        let name = QualifiedName::new("Shop.Orders.OrderService.Find").unwrap();
        let found = paths().symbols_named(SNAPSHOT, &name, LIMIT).unwrap();
        assert_eq!(found.len(), 2);
        assert_eq!(found[0].1.as_str(), "src/Shop.Orders/OrderService.cs");
        let missing = QualifiedName::new("Shop.Orders.Nothing").unwrap();
        let none = paths().symbols_named(SNAPSHOT, &missing, LIMIT).unwrap();
        assert_eq!(none.len(), 0);
    }
}
