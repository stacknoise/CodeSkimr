//! The numbers of the statistics screen, counted when a snapshot is written (ADR 0091).
//!
//! `rebuild` counts the usages and measured values of every type and callable of a snapshot with
//! the calculation of [`load_facts`] and stores one row each in `symbol_statistics`. The rankings
//! then read their first rows through SQL, no matter how large the project is. A snapshot from
//! before the table existed, or counted for other test folders, is counted at its first question.

use std::collections::BTreeMap;
use std::sync::{Arc, PoisonError};

use codeskimr_application::error::CodedError;
use codeskimr_application::ports::{
    CodeStatistics, LanguageReferences, RankedRows, RankingRequest, StatisticsSetup,
    StatisticsSummary, UnusedCounts,
};
use codeskimr_domain::{
    Assessment, KindGroup, LanguageId, Ranking, RankingQuery, RelativePath, ReverseIndex,
    SnapshotId, SymbolFacts, SymbolId, TestReach, UsageOrder, Visibility, complexity_bars,
    reach_from_tests,
};
use rusqlite::{Connection, params};

use crate::codec::column_int;
use crate::consts::{
    COUNT_ATTEMPTS, FACET_FLAGS, LANGUAGE_FIRST_SUM_COLUMN, LANGUAGE_SUMS, LOG_REACH_NOT_COUNTED,
    LOG_REACH_SKIPPED, LOG_STATISTICS_NOT_STORED, NAME_SEPARATOR, PRAGMA_DATA_VERSION,
    STATE_CERTAIN_COLUMN, STATE_PROBABLE_COLUMN, STATE_TEST_CERTAIN_COLUMN,
    STATE_TEST_PROBABLE_COLUMN, TESTS_MAX_DEPTH, TESTS_MAX_REFERENCES,
};
use crate::counted_statistics::Counted;
use crate::error::StorageResult;
use crate::ranking_rows::{Filter, facts_of, file_facts, filter_of};
use crate::references::load_references;
use crate::sql;
use crate::statistics::load_facts;
use crate::store::{Build, ProjectDb};
use crate::temporary_statistics::with_temporary_tables;

impl ProjectDb {
    /// Makes sure the numbers of `snapshot` exist and were counted for `names`: counts them if
    /// not, once even if several callers ask at the same time.
    fn ensure_statistics(&self, snapshot: SnapshotId, names: &[String]) -> StorageResult<()> {
        let raw = column_int(snapshot.get())?;
        let key = test_key(names);
        if self.read(|conn| counted_for(conn, raw, &key))? {
            return Ok(());
        }
        let gate = self.build_gate(raw, Build::Facts);
        let _counting = gate.lock().unwrap_or_else(PoisonError::into_inner);
        if self.read(|conn| counted_for(conn, raw, &key))? {
            return Ok(());
        }
        self.count_and_store(raw, names)
    }

    /// Counts the numbers on a connection of their own, so the other screens are not held up by
    /// a count that takes long, and stores them in a short write. A write of this store or of
    /// another connection in between (a scan, level 2) may have changed the references that were
    /// counted: then they are counted again, and in the last attempt under the write lock.
    fn count_and_store(&self, snapshot: i64, names: &[String]) -> StorageResult<()> {
        for _ in 0..COUNT_ATTEMPTS {
            let (written, version) = (self.write_count(), self.data_version()?);
            let counted = self.read_apart(|conn| count(conn, snapshot, names))?;
            let stored = self.write(|tx| {
                let unchanged = self.unwritten_since(written) && tx_version(tx)? == version;
                if unchanged {
                    store(tx, snapshot, names, &counted)?;
                }
                Ok(unchanged)
            })?;
            if stored {
                return Ok(());
            }
        }
        self.write(|tx| {
            let counted = count(tx, snapshot, names)?;
            store(tx, snapshot, names, &counted)
        })
    }
}

/// Where a question reads the numbers once they exist.
#[derive(Clone, Copy)]
pub(crate) enum Reader {
    /// On the shared connection, for a short read.
    Shared,
    /// On a read connection of its own, for a read that takes long.
    Apart,
}

impl ProjectDb {
    /// Answers a question about the numbers of `snapshot` with `work`: from the stored numbers
    /// (counted and stored first if they do not exist), or, if another connection blocks the
    /// store (issue 903), from numbers that are counted for this answer only, into temporary
    /// tables of a read connection that hide the stored ones and are dropped with the answer.
    pub(crate) fn answer_statistics<T>(
        &self,
        snapshot: SnapshotId,
        names: &[String],
        reader: Reader,
        work: impl Fn(&Connection) -> StorageResult<T>,
    ) -> StorageResult<T> {
        match self.ensure_statistics(snapshot, names) {
            Ok(()) => {
                self.counted.clear();
                match reader {
                    Reader::Shared => self.read(&work),
                    Reader::Apart => self.read_apart(&work),
                }
            }
            Err(error) if error.is_blocked() => {
                tracing::info!(event = LOG_STATISTICS_NOT_STORED);
                let raw = column_int(snapshot.get())?;
                let counted = self.counted_while_blocked(snapshot, raw, names)?;
                self.read_apart(|conn| {
                    with_temporary_tables(conn, |tx| store(tx, raw, names, &counted), &work)
                })
            }
            Err(error) => Err(error),
        }
    }
}

impl ProjectDb {
    /// The numbers of `snapshot` for an answer while the store is blocked: the ones kept from the
    /// answer before if no connection has committed since, else counted now and kept (issue 936),
    /// so the several questions of one screen count once while the lock lasts.
    fn counted_while_blocked(
        &self,
        snapshot: SnapshotId,
        raw: i64,
        names: &[String],
    ) -> StorageResult<Arc<Counted>> {
        let key = test_key(names);
        let (written, version) = (self.write_count(), self.data_version()?);
        if let Some((kept_for, counted)) = self.counted.get(snapshot, version)
            && kept_for == key
        {
            return Ok(counted);
        }
        let counted = Arc::new(self.read_apart(|conn| count(conn, raw, names))?);
        self.counted
            .put((snapshot, version), &(key, Arc::clone(&counted)), || {
                self.unwritten_since(written)
            });
        Ok(counted)
    }
}

/// The `data_version` as the connection of a write sees it.
fn tx_version(conn: &Connection) -> StorageResult<i64> {
    Ok(conn.pragma_query_value(None, PRAGMA_DATA_VERSION, |row| row.get(0))?)
}

/// The names of the test folders as one text, to compare what the numbers were counted for.
fn test_key(names: &[String]) -> String {
    names.join(&NAME_SEPARATOR.to_string())
}

/// Whether the numbers of the snapshot exist and were counted for `key`.
fn counted_for(conn: &Connection, snapshot: i64, key: &str) -> StorageResult<bool> {
    let mut statement = conn.prepare_cached(sql::STATISTICS_STATE)?;
    let mut rows = statement.query(params![snapshot])?;
    Ok(match rows.next()? {
        Some(row) => row.get::<_, String>(0)? == key,
        None => false,
    })
}

/// Forgets the numbers of a snapshot, because its references changed; the next question counts
/// them again.
pub(crate) fn forget(conn: &Connection, snapshot: i64) -> StorageResult<()> {
    for delete in sql::STATISTICS_DELETE {
        conn.prepare_cached(delete)?.execute(params![snapshot])?;
    }
    Ok(())
}

/// The symbols of a snapshot with their usage counts and measured values, test code marked for
/// the test folders `names`.
fn count(conn: &Connection, snapshot: i64, names: &[String]) -> StorageResult<Counted> {
    let facts = load_facts(conn, snapshot, names)?;
    let (reach, reach_failed) = count_reach(conn, snapshot, &facts);
    Ok(Counted {
        facts,
        reach,
        reach_failed,
    })
}

/// Whether the snapshot has more references than the count of the reach walks, so that the reach
/// was not counted (`TESTS_MAX_REFERENCES`).
pub(crate) fn reach_skipped(conn: &Connection, snapshot: i64) -> StorageResult<bool> {
    let references: i64 = conn
        .prepare_cached(sql::SNAPSHOT_REFERENCES)?
        .query_row(params![snapshot], |row| row.get(0))?;
    Ok(references > TESTS_MAX_REFERENCES)
}

/// What the tests of the snapshot reach (ADR 0218): the callables of test code are the start. A
/// snapshot over the limit of references is not counted. A count that fails is logged and
/// flagged: the statistics and the scan do not depend on it, the table stays empty, and the
/// screens tell the failure from a real "not reached".
fn count_reach(conn: &Connection, snapshot: i64, facts: &[SymbolFacts]) -> (Vec<TestReach>, bool) {
    let tests: Vec<SymbolId> = facts
        .iter()
        .filter(|fact| fact.test && fact.kind.is_callable())
        .map(|fact| fact.id)
        .collect();
    if tests.is_empty() {
        return (Vec::new(), false);
    }
    let walk = || -> StorageResult<Vec<TestReach>> {
        if reach_skipped(conn, snapshot)? {
            tracing::info!(event = LOG_REACH_SKIPPED, snapshot);
            return Ok(Vec::new());
        }
        let index = ReverseIndex::new(load_references(conn, snapshot)?);
        Ok(reach_from_tests(&index, &tests, TESTS_MAX_DEPTH))
    };
    reach_outcome(walk())
}

/// The reach of a count and whether it failed: a failure is logged and leaves no rows.
fn reach_outcome(walk: StorageResult<Vec<TestReach>>) -> (Vec<TestReach>, bool) {
    match walk {
        Ok(reach) => (reach, false),
        Err(cause) => {
            tracing::warn!(event = LOG_REACH_NOT_COUNTED, %cause);
            (Vec::new(), true)
        }
    }
}

/// Whether the count of the reach of the snapshot failed; false if it is not counted yet.
pub(crate) fn reach_failed(conn: &Connection, snapshot: i64) -> StorageResult<bool> {
    let mut statement = conn.prepare_cached(sql::STATISTICS_REACH_FAILED)?;
    let mut rows = statement.query(params![snapshot])?;
    Ok(match rows.next()? {
        Some(row) => row.get::<_, i64>(0)? != 0,
        None => false,
    })
}

/// Stores the numbers of a snapshot, instead of the ones it had, as counted for `names`.
fn store(
    conn: &Connection,
    snapshot: i64,
    names: &[String],
    counted: &Counted,
) -> StorageResult<()> {
    let facts = &counted.facts;
    for delete in sql::STATISTICS_DELETE {
        conn.prepare_cached(delete)?.execute(params![snapshot])?;
    }
    let places = places(facts);
    let mut insert = conn.prepare_cached(sql::STATISTICS_ROW_INSERT)?;
    let mut groups = Groups::default();
    for (fact, place) in facts.iter().zip(places) {
        if KindGroup::All.holds(fact.kind) {
            insert_row(&mut insert, snapshot, place, fact)?;
            groups.count(fact);
        }
    }
    groups.store(conn, snapshot)?;
    store_reach(conn, snapshot, &counted.reach)?;
    let sum = |part: fn(&SymbolFacts) -> u32| facts.iter().map(|fact| i64::from(part(fact))).sum();
    let (certain, probable): (i64, i64) = (
        sum(|fact| fact.usage.certain),
        sum(|fact| fact.usage.probable()),
    );
    let (test_certain, test_probable): (i64, i64) = (
        sum(|fact| fact.test_usage.certain),
        sum(|fact| fact.test_usage.probable()),
    );
    conn.execute(
        sql::STATISTICS_STATE_INSERT,
        params![
            snapshot,
            test_key(names),
            certain,
            probable,
            test_certain,
            test_probable,
            counted.reach_failed
        ],
    )?;
    Ok(())
}

/// Stores the rows of what the tests reach.
fn store_reach(conn: &Connection, snapshot: i64, reach: &[TestReach]) -> StorageResult<()> {
    let mut insert = conn.prepare_cached(sql::TEST_REACH_INSERT)?;
    for row in reach {
        insert.execute(params![
            snapshot,
            column_int(row.symbol.get())?,
            row.distance,
            row.checked,
            column_int(row.test.get())?,
            column_int(row.first_step.get())?
        ])?;
    }
    Ok(())
}

/// What a group of the counts of the facets is told apart by: whether the symbol is a type, its
/// language and visibility, whether it is test code, whether it is used, whether no usage means
/// something for it, whether it has a complexity, a size and a coupling, and whether it is used
/// and whether no usage means something for it when the usages from test code count, too.
type FacetKey = (
    bool,
    String,
    Option<&'static str>,
    bool,
    [bool; FACET_FLAGS],
);

/// The references to a symbol in the order of the sums per language.
fn reference_sums(fact: &SymbolFacts) -> [i64; LANGUAGE_SUMS] {
    [
        i64::from(fact.usage.certain),
        i64::from(fact.usage.probable()),
        i64::from(fact.test_usage.certain),
        i64::from(fact.test_usage.probable()),
    ]
}

/// The references per language of a snapshot; tests are added if `include_tests` asks.
fn language_references(
    conn: &Connection,
    snapshot: i64,
    include_tests: bool,
) -> StorageResult<Vec<LanguageReferences>> {
    let mut statement = conn.prepare_cached(sql::STATISTICS_LANGUAGES)?;
    let rows = statement.query_map(params![snapshot], |row| {
        let mut sums = [i64::default(); LANGUAGE_SUMS];
        for (slot, column) in sums.iter_mut().zip(LANGUAGE_FIRST_SUM_COLUMN..) {
            *slot = row.get(column)?;
        }
        Ok((row.get::<_, String>(0)?, sums))
    })?;
    let mut out = Vec::new();
    for row in rows {
        let (language, [certain, probable, test_certain, test_probable]): (
            String,
            [i64; LANGUAGE_SUMS],
        ) = row?;
        let (certain, probable) = if include_tests {
            (
                certain.saturating_add(test_certain),
                probable.saturating_add(test_probable),
            )
        } else {
            (certain, probable)
        };
        out.push(LanguageReferences {
            language,
            certain: u64::try_from(certain).unwrap_or_default(),
            probable: u64::try_from(probable).unwrap_or_default(),
        });
    }
    Ok(out)
}

/// The counts per group that the questions of the overview read instead of counting rows.
#[derive(Default)]
struct Groups {
    facets: BTreeMap<FacetKey, i64>,
    /// The callables with a complexity per test code and complexity (its bits, to be a key).
    complexity: BTreeMap<(bool, u64), i64>,
    /// The references to the symbols of each language: certain and probable, then the same from
    /// test code.
    languages: BTreeMap<String, [i64; LANGUAGE_SUMS]>,
}

impl Groups {
    fn count(&mut self, fact: &SymbolFacts) {
        let measures = &fact.measures;
        let (production, all) = (fact.used(false), fact.used(true));
        let flags = [
            production.total > 0,
            production.total == 0 && !fact.is_indirect(),
            measures.complexity.is_some(),
            measures.loc.is_some(),
            measures.efferent.is_some(),
            all.total > 0,
            all.total == 0 && !fact.is_indirect(),
        ];
        let key = (
            KindGroup::Types.holds(fact.kind),
            fact.language.to_string(),
            fact.visibility.map(Visibility::label),
            fact.test,
            flags,
        );
        *self.facets.entry(key).or_default() += 1;
        let sums = self.languages.entry(fact.language.to_string()).or_default();
        for (sum, many) in sums.iter_mut().zip(reference_sums(fact)) {
            *sum += many;
        }
        if let (false, Some(complexity)) = (KindGroup::Types.holds(fact.kind), measures.complexity)
        {
            *self
                .complexity
                .entry((fact.test, complexity.to_bits()))
                .or_default() += 1;
        }
    }

    fn store(&self, conn: &Connection, snapshot: i64) -> StorageResult<()> {
        let mut facet = conn.prepare_cached(sql::STATISTICS_FACET_INSERT)?;
        for ((is_type, language, visibility, test, flags), many) in &self.facets {
            let [used, idle, complexity, loc, efferent, used_any, idle_any] = *flags;
            facet.execute(params![
                snapshot, is_type, language, visibility, test, used, idle, complexity, loc,
                efferent, many, used_any, idle_any
            ])?;
        }
        let mut sums = conn.prepare_cached(sql::STATISTICS_LANGUAGE_INSERT)?;
        for (language, [certain, probable, test_certain, test_probable]) in &self.languages {
            sums.execute(params![
                snapshot,
                language,
                certain,
                probable,
                test_certain,
                test_probable
            ])?;
        }
        let mut bars = conn.prepare_cached(sql::STATISTICS_COMPLEXITY_INSERT)?;
        for ((test, bits), many) in &self.complexity {
            bars.execute(params![snapshot, test, f64::from_bits(*bits), many])?;
        }
        Ok(())
    }
}

/// The position of each symbol in the order of path, qualified name and id.
fn places(facts: &[SymbolFacts]) -> Vec<i64> {
    let mut order: Vec<(usize, &SymbolFacts)> = facts.iter().enumerate().collect();
    order.sort_unstable_by(|(_, left), (_, right)| {
        (&left.path, &left.qualified_name, left.id).cmp(&(
            &right.path,
            &right.qualified_name,
            right.id,
        ))
    });
    let mut placed: Vec<(usize, i64)> = order
        .into_iter()
        .zip(0..)
        .map(|((index, _), place)| (index, place))
        .collect();
    placed.sort_unstable();
    placed.into_iter().map(|(_, place)| place).collect()
}

fn insert_row(
    insert: &mut rusqlite::CachedStatement<'_>,
    snapshot: i64,
    place: i64,
    fact: &SymbolFacts,
) -> StorageResult<()> {
    let indirect = fact.is_indirect();
    insert.execute(params![
        snapshot,
        column_int(fact.id.get())?,
        place,
        fact.kind.label(),
        KindGroup::Types.holds(fact.kind),
        fact.language.as_str(),
        fact.visibility.map(Visibility::label),
        fact.test,
        fact.overrides,
        indirect,
        fact.usage.certain,
        fact.usage.total,
        fact.measures.complexity,
        fact.measures.loc,
        fact.measures.maintainability,
        fact.measures.efferent,
        fact.measures.afferent,
        fact.test_usage.certain,
        fact.test_usage.total,
    ])?;
    Ok(())
}

impl CodeStatistics for ProjectDb {
    fn symbol_facts(
        &self,
        snapshot: SnapshotId,
        setup: StatisticsSetup<'_>,
    ) -> Result<Vec<SymbolFacts>, CodedError> {
        let raw = column_int(snapshot.get())?;
        // The load takes long for a large project: it runs on a connection of its own, so the
        // other screens are not held up by it.
        Ok(self
            .read_apart(|conn| count(conn, raw, setup.test_names))?
            .facts)
    }

    fn file_facts(
        &self,
        snapshot: SnapshotId,
        path: &RelativePath,
        setup: StatisticsSetup<'_>,
    ) -> Result<Vec<SymbolFacts>, CodedError> {
        let names = setup.test_names;
        let read = |conn: &Connection| file_facts(conn, snapshot, path);
        self.answer_statistics(snapshot, names, Reader::Shared, read)
            .map_err(CodedError::from)
    }

    fn prepare(&self, snapshot: SnapshotId, setup: StatisticsSetup<'_>) -> Result<(), CodedError> {
        Ok(self.ensure_statistics(snapshot, setup.test_names)?)
    }

    fn ranked(&self, request: &RankingRequest<'_>) -> Result<RankedRows, CodedError> {
        let names = request.setup.test_names;
        Ok(
            self.answer_statistics(request.snapshot, names, Reader::Shared, |conn| {
                ranked(conn, request)
            })?,
        )
    }

    fn unused_facts(
        &self,
        snapshot: SnapshotId,
        query: &RankingQuery,
        setup: StatisticsSetup<'_>,
    ) -> Result<Vec<SymbolFacts>, CodedError> {
        let filter = filter_of(&RankingRequest {
            snapshot,
            query,
            assessment: None,
            limit: 0,
            setup,
        });
        // The read takes long for a large project: it runs on a connection of its own.
        Ok(
            self.answer_statistics(snapshot, setup.test_names, Reader::Apart, |conn| {
                filter.unused_facts(conn)
            })?,
        )
    }

    fn unused_counts(
        &self,
        snapshot: SnapshotId,
        query: &RankingQuery,
        setup: StatisticsSetup<'_>,
    ) -> Result<UnusedCounts, CodedError> {
        Ok(
            self.answer_statistics(snapshot, setup.test_names, Reader::Shared, |conn| {
                unused_counts(conn, snapshot, query, setup)
            })?,
        )
    }

    fn summary(
        &self,
        snapshot: SnapshotId,
        query: &RankingQuery,
        setup: StatisticsSetup<'_>,
    ) -> Result<StatisticsSummary, CodedError> {
        let answer =
            self.answer_statistics(snapshot, setup.test_names, Reader::Shared, |conn| {
                summary(conn, snapshot, query)
            })?;
        Ok(answer)
    }
}

/// The statements of a ranking that is not the one of unused symbols: the ids of its first rows,
/// and how many rows it holds.
fn statements(query: &RankingQuery) -> (&'static str, &'static str) {
    match (query.ranking, query.order, query.include_tests) {
        (Ranking::MostUsed, UsageOrder::Certain, false) => {
            (sql::RANKED_MOST_USED_CERTAIN, sql::COUNT_MOST_USED)
        }
        (Ranking::MostUsed, UsageOrder::All, false) => {
            (sql::RANKED_MOST_USED_ALL, sql::COUNT_MOST_USED)
        }
        (Ranking::MostUsed, UsageOrder::Certain, true) => (
            sql::RANKED_MOST_USED_CERTAIN_WITH_TESTS,
            sql::COUNT_MOST_USED_WITH_TESTS,
        ),
        (Ranking::MostUsed, UsageOrder::All, true) => (
            sql::RANKED_MOST_USED_ALL_WITH_TESTS,
            sql::COUNT_MOST_USED_WITH_TESTS,
        ),
        (Ranking::Complexity, ..) => (sql::RANKED_COMPLEXITY, sql::COUNT_COMPLEXITY),
        (Ranking::Size, ..) => (sql::RANKED_SIZE, sql::COUNT_SIZE),
        (Ranking::Coupling | Ranking::Unused, ..) => (sql::RANKED_COUPLING, sql::COUNT_COUPLING),
    }
}

/// The assessments in the order the ranking of unused symbols lists them.
const ASSESSMENT_ORDER: &[Assessment] = &[
    Assessment::Likely,
    Assessment::Public,
    Assessment::Approximate,
];

fn ranked(conn: &Connection, request: &RankingRequest<'_>) -> StorageResult<RankedRows> {
    let mut filter = filter_of(request);
    let (ids, total) = if request.query.ranking == Ranking::Unused {
        (
            unused_ids(conn, request, &mut filter)?,
            unused_total(conn, request, &filter)?,
        )
    } else {
        let (ids_sql, count_sql) = statements(request.query);
        (filter.ids(conn, ids_sql)?, filter.count(conn, count_sql)?)
    };
    Ok(RankedRows {
        rows: facts_of(conn, request.snapshot, &ids)?,
        total,
    })
}

/// The ids of the first rows of the unused symbols: those of each assessment in the order of
/// their place, the very likely unused ones first, only the wanted assessment if one is asked.
fn unused_ids(
    conn: &Connection,
    request: &RankingRequest<'_>,
    filter: &mut Filter,
) -> StorageResult<Vec<i64>> {
    let mut ids = Vec::new();
    for &assessment in ASSESSMENT_ORDER {
        if request
            .assessment
            .is_some_and(|wanted| wanted != assessment)
        {
            continue;
        }
        let missing = request.limit.saturating_sub(ids.len());
        if missing == 0 {
            break;
        }
        filter.select(assessment, missing);
        ids.extend(filter.ids(conn, filter.unused_statement())?);
    }
    Ok(ids)
}

/// How many unused symbols the ranking holds, from the counts per group of visibility and
/// language, judged as the screen judges them.
fn unused_total(
    conn: &Connection,
    request: &RankingRequest<'_>,
    filter: &Filter,
) -> StorageResult<usize> {
    let mut total: usize = 0;
    for (visibility, language, test, many) in filter.unused_groups(conn)? {
        let approximate = request.setup.approximate.contains(&language);
        let kind = Assessment::of(visibility, approximate);
        let wanted = request.assessment.is_none_or(|wanted| wanted == kind);
        if wanted && (request.query.include_tests || !test) {
            total = total.saturating_add(usize::try_from(many).unwrap_or(usize::MAX));
        }
    }
    Ok(total)
}

fn unused_counts(
    conn: &Connection,
    snapshot: SnapshotId,
    query: &RankingQuery,
    setup: StatisticsSetup<'_>,
) -> StorageResult<UnusedCounts> {
    let filter = filter_of(&RankingRequest {
        snapshot,
        query,
        assessment: None,
        limit: 0,
        setup,
    });
    let mut counts = UnusedCounts::default();
    for (visibility, language, test, many) in filter.unused_groups(conn)? {
        let approximate = setup.approximate.contains(&language);
        let kind = Assessment::of(visibility, approximate);
        let slot = match kind {
            Assessment::Likely => &mut counts.likely,
            Assessment::Public => &mut counts.public,
            Assessment::Approximate => &mut counts.approximate,
        };
        if test && !query.include_tests {
            counts.tests_hidden = counts.tests_hidden.saturating_add(many);
        } else {
            *slot = slot.saturating_add(many);
        }
    }
    Ok(counts)
}

/// How many types and callables the filter holds.
fn ranked_count(conn: &Connection, filter: &Filter) -> StorageResult<u32> {
    Ok(u32::try_from(filter.count(conn, sql::COUNT_RANKED)?).unwrap_or(u32::MAX))
}

/// The certain and the probable references of one language.
fn references_in(languages: &[LanguageReferences], only: &LanguageId) -> (u64, u64) {
    languages
        .iter()
        .filter(|share| share.language == only.as_str())
        .fold((0, 0), |(certain, probable), share| {
            (certain + share.certain, probable + share.probable)
        })
}

/// The certain and the probable references of the whole project.
fn project_references(
    conn: &Connection,
    raw: i64,
    include_tests: bool,
) -> StorageResult<(u64, u64)> {
    let mut state = conn.prepare_cached(sql::STATISTICS_STATE)?;
    let (mut certain, mut probable): (i64, i64) = state.query_row(params![raw], |row| {
        Ok((
            row.get(STATE_CERTAIN_COLUMN)?,
            row.get(STATE_PROBABLE_COLUMN)?,
        ))
    })?;
    if include_tests {
        let (test_certain, test_probable): (i64, i64) = state.query_row(params![raw], |row| {
            Ok((
                row.get(STATE_TEST_CERTAIN_COLUMN)?,
                row.get(STATE_TEST_PROBABLE_COLUMN)?,
            ))
        })?;
        certain = certain.saturating_add(test_certain);
        probable = probable.saturating_add(test_probable);
    }
    Ok((
        u64::try_from(certain).unwrap_or_default(),
        u64::try_from(probable).unwrap_or_default(),
    ))
}

/// The files and the symbols of one language in a snapshot.
fn size_in(
    conn: &Connection,
    snapshot: SnapshotId,
    only: &LanguageId,
) -> StorageResult<(u32, u32)> {
    Ok(crate::catalog::languages(conn, snapshot)?
        .iter()
        .filter(|share| &share.language == only)
        .fold((0, 0), |(files, symbols), share| {
            (files + share.files, symbols + share.symbols)
        }))
}

fn summary(
    conn: &Connection,
    snapshot: SnapshotId,
    query: &RankingQuery,
) -> StorageResult<StatisticsSummary> {
    let raw = column_int(snapshot.get())?;
    let include_tests = query.include_tests;
    let filter = Filter::in_language(raw, include_tests, query.language.as_ref());
    let languages = language_references(conn, raw, include_tests)?;
    let size = match &query.language {
        Some(only) => Some(size_in(conn, snapshot, only)?),
        None => None,
    };
    let (certain, probable) = match &query.language {
        Some(only) => references_in(&languages, only),
        None => project_references(conn, raw, include_tests)?,
    };
    Ok(StatisticsSummary {
        ranked: ranked_count(conn, &filter)?,
        certain_references: certain,
        probable_references: probable,
        histogram: complexity_bars(filter.complexity(conn)?),
        languages,
        files: size.map(|(files, _)| files),
        symbols: size.map(|(_, symbols)| symbols),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_count_that_fails_is_flagged_and_leaves_no_rows() {
        let (rows, failed) = reach_outcome(Err(crate::error::StorageError::OutOfRange));
        assert_eq!((rows.len(), failed), (0, true));
    }

    #[test]
    fn a_count_that_finds_nothing_is_not_a_failure() {
        let (rows, failed) = reach_outcome(Ok(Vec::new()));
        assert_eq!((rows.len(), failed), (0, false));
    }

    #[test]
    fn the_blocked_count_is_kept_until_this_store_writes() {
        let store = ProjectDb::open_in_memory(std::num::NonZeroU32::new(3).unwrap()).unwrap();
        let snapshot = SnapshotId::new(7);
        let names = vec![String::from("tests")];
        let first = store.counted_while_blocked(snapshot, 7, &names).unwrap();
        let again = store.counted_while_blocked(snapshot, 7, &names).unwrap();
        assert!(
            Arc::ptr_eq(&first, &again),
            "the second question counted again"
        );
        let other = vec![String::from("spec")];
        let changed = store.counted_while_blocked(snapshot, 7, &other).unwrap();
        assert!(
            !Arc::ptr_eq(&first, &changed),
            "other test folders reused the count"
        );
        store.forget_builds();
        let after = store.counted_while_blocked(snapshot, 7, &other).unwrap();
        assert!(
            !Arc::ptr_eq(&changed, &after),
            "a write did not drop the count"
        );
    }
}
