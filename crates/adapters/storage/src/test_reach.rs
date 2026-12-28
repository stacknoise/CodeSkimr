//! The questions about the reach of the tests (ADR 0218), answered from `symbol_test_reach` and
//! the statistics rows that are counted with it.

use std::collections::{HashMap, HashSet};

use codeskimr_application::error::CodedError;
use codeskimr_application::ports::{
    ReachColumn, ReachFilter, ReachTotals, StatisticsSetup, TestHit, TestReachIndex, UntestedPage,
    UntestedQuery, UntestedRow,
};
use codeskimr_domain::{
    Confidence, Direction, ReachState, Reference, SnapshotId, SymbolId, TESTS_DIRECT_MAX_DEPTH,
};
use rusqlite::{Connection, params};

use crate::codec::{column_int, id_from, id_list};
use crate::consts::{
    COLUMN_FIFTH, COLUMN_FOURTH, COLUMN_THIRD, REACH_FILTERS, REACH_ORDER_PATH,
    REACH_ORDER_QUALIFIED, REACH_ORDER_STATE, REACH_ORDER_USAGES, REACH_ORDER_VISIBILITY,
    TESTS_MAX_DEPTH,
};
use crate::error::StorageResult;
use crate::ranking_rows::facts_of;
use crate::references::load_around;
use crate::sql;
use crate::store::ProjectDb;
use crate::symbol_statistics::{Reader, reach_failed, reach_skipped};

/// The number of a column in the statement of the list (`reach_order!`).
const fn column_number(column: Option<ReachColumn>) -> i64 {
    match column {
        None => 0,
        Some(ReachColumn::Name) => 1,
        Some(ReachColumn::Path) => REACH_ORDER_PATH,
        Some(ReachColumn::Qualified) => REACH_ORDER_QUALIFIED,
        Some(ReachColumn::Visibility) => REACH_ORDER_VISIBILITY,
        Some(ReachColumn::Usages) => REACH_ORDER_USAGES,
        Some(ReachColumn::State) => REACH_ORDER_STATE,
    }
}

/// The number of a filter in the statement of the list: its place in `REACH_FILTERS`.
fn filter_number(filter: ReachFilter) -> i64 {
    REACH_FILTERS
        .iter()
        .position(|candidate| *candidate == filter)
        .and_then(|place| i64::try_from(place).ok())
        .unwrap_or_default()
}

fn count_of(value: i64) -> u32 {
    u32::try_from(value).unwrap_or(u32::MAX)
}

/// What a list is asked, as the values the statements bind.
struct Ask {
    snapshot: i64,
    only_checked: i64,
    direct: i64,
    filter: i64,
    /// The column and the direction (1: largest first) of the sort.
    order: (i64, i64),
    visibility: Option<String>,
    language: Option<String>,
}

impl Ask {
    fn of(snapshot: SnapshotId, query: &UntestedQuery) -> StorageResult<Self> {
        Ok(Self {
            snapshot: column_int(snapshot.get())?,
            only_checked: i64::from(query.only_checked),
            direct: i64::from(TESTS_DIRECT_MAX_DEPTH),
            filter: filter_number(query.filter),
            order: (
                column_number(query.sort.map(|sort| sort.column)),
                query.sort.map_or(0, |sort| i64::from(sort.descending)),
            ),
            visibility: query
                .visibility
                .map(|visibility| visibility.label().to_owned()),
            language: query.language.as_ref().map(ToString::to_string),
        })
    }

    fn matching(&self, conn: &Connection) -> StorageResult<usize> {
        let found: i64 = conn.prepare_cached(sql::TEST_REACH_MATCHING)?.query_row(
            params![
                self.snapshot,
                self.only_checked,
                self.direct,
                self.filter,
                self.visibility,
                self.language
            ],
            |row| row.get(0),
        )?;
        Ok(usize::try_from(found).unwrap_or_default())
    }

    /// The ids, distances and certainty of a page of the list.
    fn page(
        &self,
        conn: &Connection,
        (limit, offset): (usize, usize),
    ) -> StorageResult<Vec<Found>> {
        let limit = i64::try_from(limit).unwrap_or(i64::MAX);
        let offset = i64::try_from(offset).unwrap_or(i64::MAX);
        let mut prepared = conn.prepare_cached(sql::TEST_REACH_LIST)?;
        let rows = prepared.query_map(
            params![
                self.snapshot,
                self.only_checked,
                self.direct,
                self.filter,
                self.visibility,
                self.language,
                limit,
                offset,
                self.order.0,
                self.order.1
            ],
            |row| Ok((row.get(0)?, row.get(1)?, row.get(COLUMN_THIRD)?)),
        )?;
        rows.map(|row| Ok(row?)).collect()
    }
}

/// A row of a page: symbol, distance, whether the way is certain.
type Found = (i64, Option<i64>, i64);

/// The page of a list and the sums over the snapshot.
fn untested(
    conn: &Connection,
    snapshot: SnapshotId,
    query: &UntestedQuery,
) -> StorageResult<UntestedPage> {
    let ask = Ask::of(snapshot, query)?;
    let found = ask.page(conn, (query.limit, query.offset))?;
    let ids: Vec<i64> = found.iter().map(|(id, ..)| *id).collect();
    let mut facts = facts_of(conn, snapshot, &ids)?.into_iter();
    let mut rows = Vec::new();
    for (_, distance, checked) in found {
        let Some(fact) = facts.next() else { break };
        let distance = distance.map(count_of);
        rows.push(UntestedRow {
            facts: fact,
            distance,
            checked: checked != 0,
            state: ReachState::of(distance, TESTS_DIRECT_MAX_DEPTH),
        });
    }
    Ok(UntestedPage {
        not_counted: reach_skipped(conn, ask.snapshot)?,
        count_failed: reach_failed(conn, ask.snapshot)?,
        totals: totals(conn, ask.snapshot, (ask.only_checked, ask.direct))?,
        matching: ask.matching(conn)?,
        rows,
    })
}

/// The ids of the symbols no test reaches, in one pass: no page, no sums. `None` if the reach was
/// not counted or its count failed.
fn unreached_ids(conn: &Connection, snapshot: SnapshotId) -> StorageResult<Option<Vec<SymbolId>>> {
    let ask = Ask::of(
        snapshot,
        &UntestedQuery {
            filter: ReachFilter::NotReached,
            visibility: None,
            language: None,
            only_checked: false,
            sort: None,
            offset: 0,
            limit: usize::MAX,
        },
    )?;
    if reach_skipped(conn, ask.snapshot)? || reach_failed(conn, ask.snapshot)? {
        return Ok(None);
    }
    let found = ask.page(conn, (usize::MAX, 0))?;
    Ok(Some(
        found
            .into_iter()
            .map(|(id, ..)| SymbolId::new(u64::try_from(id).unwrap_or_default()))
            .collect(),
    ))
}

fn totals(
    conn: &Connection,
    snapshot: i64,
    (checked, direct): (i64, i64),
) -> StorageResult<ReachTotals> {
    let none: Option<String> = None;
    let mut sums = conn
        .prepare_cached(sql::TEST_REACH_TOTALS)?
        .query_row(params![snapshot, checked, direct, 0, none, none], |row| {
            Ok([
                row.get(0)?,
                row.get(1)?,
                row.get(COLUMN_THIRD)?,
                row.get(COLUMN_FOURTH)?,
                row.get(COLUMN_FIFTH)?,
            ])
        })?
        .map(count_of)
        .into_iter();
    let tests: i64 = conn
        .prepare_cached(sql::TEST_REACH_TESTS)?
        .query_row(params![snapshot], |row| row.get(0))?;
    let mut next = || sums.next().unwrap_or_default();
    Ok(ReachTotals {
        symbols: next(),
        direct: next(),
        indirect: next(),
        not_reached: next(),
        not_reached_public: next(),
        tests: count_of(tests),
    })
}

/// One symbol found by the walk backwards from the start: its distance and the symbol next to it
/// on the way to the start.
struct Step {
    distance: u32,
    toward_start: SymbolId,
}

const fn is_certain(reference: &Reference) -> bool {
    reference.verified || !matches!(reference.confidence, Confidence::Probable)
}

/// The symbols that reach `start` through the references, nearest first, as far as the tests do.
fn walk_back(
    conn: &Connection,
    snapshot: i64,
    start: SymbolId,
    certain_only: bool,
) -> StorageResult<HashMap<SymbolId, Step>> {
    let mut found: HashMap<SymbolId, Step> = HashMap::new();
    let mut frontier = vec![start];
    for distance in 1..=TESTS_MAX_DEPTH {
        if frontier.is_empty() {
            break;
        }
        let mut next = Vec::new();
        for reference in load_around(conn, snapshot, Direction::Incoming, &frontier)? {
            if (certain_only && !is_certain(&reference))
                || reference.from == start
                || found.contains_key(&reference.from)
            {
                continue;
            }
            found.insert(
                reference.from,
                Step {
                    distance,
                    toward_start: reference.to,
                },
            );
            next.push(reference.from);
        }
        frontier = next;
    }
    Ok(found)
}

/// The tests among `ids`.
fn tests_among(
    conn: &Connection,
    snapshot: i64,
    ids: &HashSet<SymbolId>,
) -> StorageResult<HashSet<SymbolId>> {
    if ids.is_empty() {
        return Ok(HashSet::new());
    }
    let list = id_list(ids.iter().map(|id| id.get()))?;
    let mut prepared = conn.prepare_cached(sql::TEST_SYMBOLS_AMONG)?;
    let rows = prepared.query_map(params![snapshot, list], |row| row.get::<_, i64>(0))?;
    rows.map(|row| Ok(SymbolId::new(id_from(row?)?))).collect()
}

/// A test that reaches the start: the test, steps, whether certain, the symbol next to the test.
type Reaching = (SymbolId, u32, bool, SymbolId);

/// The tests among the symbols that reach `symbol`, nearest first.
fn reaching_tests(
    conn: &Connection,
    snapshot: i64,
    symbol: SymbolId,
    only_checked: bool,
) -> StorageResult<Vec<Reaching>> {
    let all = walk_back(conn, snapshot, symbol, only_checked)?;
    let sure = if only_checked {
        None
    } else {
        Some(walk_back(conn, snapshot, symbol, true)?)
    };
    let candidates: HashSet<SymbolId> = all.keys().copied().collect();
    let mut hits: Vec<Reaching> = tests_among(conn, snapshot, &candidates)?
        .iter()
        .filter_map(|test| {
            let certain = sure.as_ref().is_none_or(|sure| sure.contains_key(test));
            let step = sure
                .as_ref()
                .and_then(|sure| sure.get(test))
                .or(all.get(test))?;
            Some((*test, step.distance, certain, step.toward_start))
        })
        .collect();
    hits.sort_by_key(|(test, distance, ..)| (*distance, *test));
    Ok(hits)
}

fn tests_for(
    conn: &Connection,
    snapshot: SnapshotId,
    symbol: SymbolId,
    (only_checked, limit): (bool, usize),
) -> StorageResult<(usize, Vec<TestHit>)> {
    let mut hits = reaching_tests(conn, column_int(snapshot.get())?, symbol, only_checked)?;
    let total = hits.len();
    hits.truncate(limit);
    let mut ids: Vec<i64> = Vec::new();
    for (test, _, _, toward) in &hits {
        ids.push(column_int(test.get())?);
        ids.push(column_int(toward.get())?);
    }
    let facts: HashMap<SymbolId, _> = facts_of(conn, snapshot, &ids)?
        .into_iter()
        .map(|fact| (fact.id, fact))
        .collect();
    let rows = hits
        .into_iter()
        .filter_map(|(test, distance, checked, toward)| {
            let fact = facts.get(&test)?;
            Some(TestHit {
                id: test,
                qualified_name: fact.qualified_name.clone(),
                path: fact.path.clone(),
                distance,
                checked,
                first_step: facts.get(&toward).map(|step| step.qualified_name.clone()),
            })
        })
        .collect();
    Ok((total, rows))
}

/// Reads from the counted rows of a snapshot on the connection `reader` asks for.
fn read<T>(
    db: &ProjectDb,
    (snapshot, setup): (SnapshotId, StatisticsSetup<'_>),
    reader: Reader,
    work: impl Fn(&Connection) -> StorageResult<T>,
) -> Result<T, CodedError> {
    Ok(db.answer_statistics(snapshot, setup.test_names, reader, work)?)
}

impl TestReachIndex for ProjectDb {
    fn untested(
        &self,
        snapshot: SnapshotId,
        query: &UntestedQuery,
        setup: StatisticsSetup<'_>,
    ) -> Result<UntestedPage, CodedError> {
        read(self, (snapshot, setup), Reader::Shared, |conn| {
            untested(conn, snapshot, query)
        })
    }

    fn unreached_ids(
        &self,
        snapshot: SnapshotId,
        setup: StatisticsSetup<'_>,
    ) -> Result<Option<Vec<SymbolId>>, CodedError> {
        read(self, (snapshot, setup), Reader::Shared, |conn| {
            unreached_ids(conn, snapshot)
        })
    }

    fn tests_for(
        &self,
        snapshot: SnapshotId,
        symbol: SymbolId,
        ask: (bool, usize),
        setup: StatisticsSetup<'_>,
    ) -> Result<(usize, Vec<TestHit>), CodedError> {
        // The walk back takes long for a large project: it runs on a connection of its own.
        read(self, (snapshot, setup), Reader::Apart, |conn| {
            tests_for(conn, snapshot, symbol, ask)
        })
    }
}
