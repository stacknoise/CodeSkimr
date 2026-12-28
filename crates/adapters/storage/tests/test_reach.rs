//! The reach of the tests through the `TestReachIndex` port (ADR 0218).

#[cfg(test)]
mod common;

#[cfg(test)]
mod tests {
    use codeskimr_application::ports::{
        ReachColumn, ReachFilter, ReachSort, SnapshotStore, StatisticsSetup, TestReachIndex,
        UntestedQuery,
    };
    use codeskimr_domain::{
        Confidence, QualifiedName, ReachState, ScanMode, SnapshotId, SymbolId, SymbolKind,
    };

    use super::common::{self, reference, symbol};

    const SNAPSHOT: SnapshotId = SnapshotId::new(10);
    const TEST_FOLDERS: &[&str] = &["tests"];

    fn symbols() -> Vec<codeskimr_domain::Symbol> {
        let named = [
            (20, "Order.Place"),
            (21, "Order.Audit"),
            (22, "Order.Helper"),
            (23, "Order.Orphan"),
            (24, "Order.Deep"),
            (25, "Order.Deeper"),
            (26, "Order.Deepest"),
        ];
        let mut symbols: Vec<_> = named
            .iter()
            .map(|(id, name)| symbol(*id, 11, SymbolKind::Method, name, None))
            .collect();
        symbols.push(symbol(
            30,
            12,
            SymbolKind::Method,
            "OrderTests.PlaceWorks",
            None,
        ));
        symbols
    }

    /// A test calls `Place` (20) for certain and `Audit` (21) only probably. `Place` calls `Helper`
    /// (22) and `Deep` (24); `Deep` calls `Deeper` (25), which calls `Deepest` (26). `Orphan` (23)
    /// has no caller.
    fn store() -> codeskimr_storage::ProjectDb {
        let store = common::store(3);
        store
            .save_project(&common::project(1, "/work/app", &[]))
            .unwrap();
        let mut scan = common::data(common::header(10, ScanMode::Full));
        scan.files = vec![
            common::file(10, 11, "src/order.cs", "a"),
            common::file(10, 12, "tests/order_tests.cs", "b"),
        ];
        let symbols = symbols();
        scan.symbols = symbols;
        let mut audit = reference(41, 12, 30, 21);
        audit.confidence = Confidence::Probable;
        scan.references = vec![
            reference(40, 12, 30, 20),
            audit,
            reference(42, 11, 20, 22),
            reference(43, 11, 20, 24),
            reference(44, 11, 24, 25),
            reference(45, 11, 25, 26),
        ];
        store.persist(scan).unwrap();
        store
    }

    fn setup(names: &[String]) -> StatisticsSetup<'_> {
        StatisticsSetup {
            test_names: names,
            approximate: &[],
        }
    }

    fn names() -> Vec<String> {
        TEST_FOLDERS.iter().map(ToString::to_string).collect()
    }

    fn query(filter: ReachFilter, only_checked: bool) -> UntestedQuery {
        UntestedQuery {
            filter,
            visibility: None,
            language: None,
            only_checked,
            sort: None,
            offset: 0,
            limit: 100,
        }
    }

    fn ask(filter: ReachFilter, only_checked: bool) -> codeskimr_application::ports::UntestedPage {
        let names = names();
        let setup = StatisticsSetup {
            test_names: &names,
            approximate: &[],
        };
        store()
            .untested(SNAPSHOT, &query(filter, only_checked), setup)
            .unwrap()
    }

    fn ids(page: &codeskimr_application::ports::UntestedPage) -> Vec<u64> {
        let mut ids: Vec<u64> = page.rows.iter().map(|row| row.facts.id.get()).collect();
        ids.sort_unstable();
        ids
    }

    fn sorted(column: ReachColumn, descending: bool) -> Vec<u64> {
        let names = names();
        let mut asked = query(ReachFilter::All, false);
        asked.sort = Some(ReachSort { column, descending });
        let page = store().untested(SNAPSHOT, &asked, setup(&names)).unwrap();
        page.rows.iter().map(|row| row.facts.id.get()).collect()
    }

    #[test]
    fn the_unreached_ids_are_the_symbols_of_the_list_not_reached_in_one_pass() {
        let names = names();
        let store = store();
        let mut found: Vec<u64> = store
            .unreached_ids(SNAPSHOT, setup(&names))
            .unwrap()
            .expect("the reach was counted")
            .iter()
            .map(|id| id.get())
            .collect();
        found.sort_unstable();
        let listed = store
            .untested(
                SNAPSHOT,
                &query(ReachFilter::NotReached, false),
                setup(&names),
            )
            .unwrap();
        assert_eq!(found, ids(&listed));
        assert!(found.contains(&23), "the symbol no test reaches");
        assert!(!found.contains(&20), "a symbol a test calls");
    }

    #[test]
    fn a_sort_by_state_puts_the_worst_first_and_the_reverse_the_best() {
        let worst = sorted(ReachColumn::State, false);
        let best = sorted(ReachColumn::State, true);
        assert_eq!(worst[0], 23, "the symbol no test reaches comes first");
        assert_eq!(best.len(), worst.len());
        assert_eq!(best.last(), Some(&23));
    }

    #[test]
    fn a_sort_by_name_runs_before_the_cut_and_reverses() {
        let names = names();
        let mut asked = query(ReachFilter::All, false);
        asked.sort = Some(ReachSort {
            column: ReachColumn::Name,
            descending: true,
        });
        asked.limit = 2;
        let page = store().untested(SNAPSHOT, &asked, setup(&names)).unwrap();
        let mut all = sorted(ReachColumn::Name, false);
        all.reverse();
        let first: Vec<u64> = page.rows.iter().map(|row| row.facts.id.get()).collect();
        assert_eq!(first, all[..2]);
        assert_eq!(page.matching, all.len());
    }

    #[test]
    fn a_sort_by_file_visibility_or_usages_orders_every_row_and_reverses() {
        for column in [
            ReachColumn::Path,
            ReachColumn::Qualified,
            ReachColumn::Visibility,
            ReachColumn::Usages,
        ] {
            let up = sorted(column, false);
            let mut down = sorted(column, true);
            assert_eq!(up.len(), down.len(), "{column:?}");
            assert_ne!(up, Vec::<u64>::new());
            if column == ReachColumn::Qualified {
                down.reverse();
                assert_eq!(up, down);
            }
        }
        let usages = sorted(ReachColumn::Usages, true);
        let most_used = store()
            .untested(SNAPSHOT, &query(ReachFilter::All, false), setup(&names()))
            .unwrap();
        let top = most_used.rows.iter().map(|row| row.facts.usage.total).max();
        let first = most_used
            .rows
            .iter()
            .find(|r| r.facts.id.get() == usages[0])
            .unwrap();
        assert_eq!(Some(first.facts.usage.total), top);
    }

    #[test]
    fn a_small_snapshot_is_counted() {
        assert!(!ask(ReachFilter::All, false).not_counted);
    }

    #[test]
    fn a_count_that_worked_is_not_flagged_as_failed() {
        assert!(!ask(ReachFilter::All, false).count_failed);
    }

    #[test]
    fn the_totals_count_direct_indirect_and_not_reached_callables() {
        let page = ask(ReachFilter::All, false);
        let totals = page.totals;
        assert_eq!(
            (
                totals.symbols,
                totals.direct,
                totals.indirect,
                totals.not_reached,
                totals.tests
            ),
            (7, 4, 2, 1, 1)
        );
        assert_eq!(totals.not_reached_public, 1);
    }

    #[test]
    fn the_list_of_code_that_needs_a_test_holds_the_orphan_and_the_far_ones() {
        let page = ask(ReachFilter::NeedsTest, false);
        assert_eq!(ids(&page), [23, 25, 26]);
        assert_eq!(page.matching, 3);
        let deepest = page
            .rows
            .iter()
            .find(|row| row.facts.id.get() == 26)
            .unwrap();
        assert_eq!(
            (deepest.distance, deepest.checked, deepest.state),
            (Some(4), true, ReachState::Indirect)
        );
    }

    #[test]
    fn an_assumed_reach_counts_as_none_when_only_checked_is_asked_for() {
        let page = ask(ReachFilter::NotReached, true);
        assert_eq!(ids(&page), [21, 23]);
        let page = ask(ReachFilter::NotReached, false);
        assert_eq!(ids(&page), [23]);
    }

    #[test]
    fn the_tests_that_reach_a_symbol_come_with_distance_and_first_step() {
        let (total, hits) = store()
            .tests_for(SNAPSHOT, SymbolId::new(26), (false, 10), setup(&names()))
            .unwrap();
        assert_eq!(total, 1);
        let hit = &hits[0];
        assert_eq!(hit.qualified_name.as_str(), "OrderTests.PlaceWorks");
        assert_eq!((hit.distance, hit.checked), (4, true));
        assert_eq!(
            hit.first_step.as_ref().map(QualifiedName::as_str),
            Some("Order.Place")
        );
    }

    #[test]
    fn a_symbol_no_test_reaches_has_no_hit() {
        let (total, hits) = store()
            .tests_for(SNAPSHOT, SymbolId::new(23), (false, 10), setup(&names()))
            .unwrap();
        assert_eq!((total, hits.len()), (0, 0));
    }

    #[test]
    fn a_probable_way_is_an_assumed_hit_and_none_when_only_checked() {
        let store = store();
        let (_, assumed) = store
            .tests_for(SNAPSHOT, SymbolId::new(21), (false, 10), setup(&names()))
            .unwrap();
        assert_eq!(assumed.len(), 1);
        assert!(!assumed[0].checked);
        let (_, checked) = store
            .tests_for(SNAPSHOT, SymbolId::new(21), (true, 10), setup(&names()))
            .unwrap();
        assert_eq!(checked, Vec::new());
    }

    #[test]
    fn the_unreached_symbols_are_the_ids_of_the_code_no_test_reaches() {
        let config = codeskimr_application::config::Config::defaults().unwrap();
        let reach = codeskimr_application::test_reach::TestReach::new(
            std::sync::Arc::new(store()),
            &config,
        );
        let unreached = codeskimr_application::ports::UnreachedSymbols::unreached(&reach, SNAPSHOT)
            .unwrap()
            .expect("the reach is counted");
        assert_eq!(
            unreached,
            std::collections::HashSet::from([SymbolId::new(23)])
        );
    }
}
