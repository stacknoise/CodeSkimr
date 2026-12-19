//! The statistics answer while a write of another connection holds the lock (issue 903).

#[cfg(test)]
mod common;

#[cfg(test)]
mod tests {
    use std::num::NonZeroU32;
    use std::time::Duration;

    use codeskimr_application::ports::{
        CodeStatistics, RankingRequest, SnapshotStore, StatisticsSetup,
    };
    use codeskimr_domain::{
        KindGroup, Ranking, RankingQuery, ReferenceKind, ScanMode, SnapshotId, SymbolKind,
        UsageOrder,
    };
    use codeskimr_storage::{ProjectDb, StoreOptions};
    use rusqlite::Connection;

    use super::common::{TempDb, data, file, header, project, reference, symbol};

    const SNAPSHOT: SnapshotId = SnapshotId::new(10);
    const NO_NAMES: &[String] = &[];

    fn setup() -> StatisticsSetup<'static> {
        StatisticsSetup {
            test_names: NO_NAMES,
            approximate: NO_NAMES,
        }
    }

    /// A project file with one scanned snapshot whose numbers are not counted yet, and a short
    /// busy timeout so that a blocked write fails quickly.
    fn uncounted(db: &TempDb) -> ProjectDb {
        let quick = Duration::from_millis(50);
        let options = StoreOptions {
            growth_limit_pages: None,
            busy_timeout: quick,
            ..StoreOptions::default()
        };
        let store = ProjectDb::open_with(&db.0, NonZeroU32::new(3).unwrap(), options).unwrap();
        let mut scan = data(header(10, ScanMode::Full));
        store.save_project(&project(1, "/work/app", &[])).unwrap();
        scan.symbols = vec![
            symbol(40, 11, SymbolKind::Class, "Shop.Cart", None),
            symbol(41, 11, SymbolKind::Method, "Shop.Run", None),
            symbol(42, 11, SymbolKind::Method, "Shop.Cart.Total", Some(40)),
        ];
        scan.files = vec![file(10, 11, "src/cart.cs", "h")];
        let mut call = reference(51, 11, 41, 42);
        call.kind = ReferenceKind::Call;
        scan.references = vec![call];
        store.persist(scan).unwrap();
        store
    }

    /// The project file with an uncounted snapshot and another connection that holds the write lock.
    fn blocked() -> (TempDb, ProjectDb, Connection) {
        let db = TempDb::new();
        let store = uncounted(&db);
        let blocker = Connection::open(&db.0).unwrap();
        blocker.execute_batch("BEGIN IMMEDIATE").unwrap();
        (db, store, blocker)
    }

    fn counted_snapshots(db: &TempDb) -> i64 {
        let conn = Connection::open(&db.0).unwrap();
        conn.query_row("SELECT COUNT(*) FROM snapshot_statistics", [], |row| {
            row.get(0)
        })
        .unwrap()
    }

    #[test]
    fn a_blocked_store_still_answers_without_storing() {
        let (db, store, blocker) = blocked();
        let query = RankingQuery {
            ranking: Ranking::MostUsed,
            kinds: KindGroup::All,
            language: None,
            include_tests: false,
            order: UsageOrder::Certain,
        };
        let ask = || {
            store
                .ranked(&RankingRequest {
                    snapshot: SNAPSHOT,
                    query: &query,
                    assessment: None,
                    limit: 10,
                    setup: setup(),
                })
                .unwrap()
        };
        let while_locked = ask();
        let summary = store.summary(SNAPSHOT, &query, setup()).unwrap();
        assert_eq!(counted_snapshots(&db), 0);
        assert_eq!(ask().rows.len(), while_locked.rows.len());

        blocker.execute_batch("ROLLBACK").unwrap();
        let free = ask();
        assert_eq!(counted_snapshots(&db), 1);
        assert_eq!(free.total, while_locked.total);
        let ids = |rows: &[codeskimr_domain::SymbolFacts]| -> Vec<u64> {
            rows.iter().map(|fact| fact.id.get()).collect()
        };
        assert_eq!(ids(&free.rows), ids(&while_locked.rows));
        assert_eq!(store.summary(SNAPSHOT, &query, setup()).unwrap(), summary);
    }

    #[test]
    fn the_unused_questions_answer_while_the_store_is_blocked_too() {
        let (db, store, blocker) = blocked();
        let query = RankingQuery {
            ranking: Ranking::Unused,
            kinds: KindGroup::All,
            language: None,
            include_tests: true,
            order: UsageOrder::All,
        };
        let ask = || {
            let facts = store.unused_facts(SNAPSHOT, &query, setup()).unwrap();
            let counts = store.unused_counts(SNAPSHOT, &query, setup()).unwrap();
            format!("{facts:?} {counts:?}")
        };
        let while_locked = ask();
        assert_eq!(counted_snapshots(&db), 0);
        blocker.execute_batch("ROLLBACK").unwrap();
        assert_eq!(ask(), while_locked);
        assert_eq!(counted_snapshots(&db), 1);
    }
}
