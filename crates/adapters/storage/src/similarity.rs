//! The fingerprints of a snapshot and the `SimilarityIndex` port.
//!
//! The same Jaccard measure as `Fingerprints::similarity` and the duplicate check, repeats counted
//! (ADR 0168), computed from counts: the hashes of the query find the functions that share any of
//! them, how often they hold each of them and the sizes of those functions complete the union.

use std::collections::HashMap;

use codeskimr_application::error::CodedError;
use codeskimr_application::ports::{
    PlacedFingerprints, SimilarHit, SimilarQuery, SimilarityIndex, SymbolFingerprints,
};
use codeskimr_domain::{
    Fingerprint, Fingerprints, LanguageId, QualifiedName, RelativePath, SnapshotId, SymbolId,
};
use rusqlite::types::ToSql;
use rusqlite::{Connection, params};

use crate::codec::{
    Cols, SpanColumns, column_int, id_from, json_labels, json_list, label_from, small_from,
    two_numbers,
};
use crate::consts::{FREQUENCY_CAP, HASH_BYTES, NO_MINIMUM, PERCENT_BASE};
use crate::error::StorageResult;
use crate::sql;
use crate::store::ProjectDb;

/// A 64-bit hash as the signed integer of its column, bit for bit.
fn to_column(hash: u64) -> i64 {
    i64::from_ne_bytes(hash.to_ne_bytes())
}

/// The hash of a column value.
fn from_column(value: i64) -> u64 {
    let bytes: [u8; HASH_BYTES] = value.to_ne_bytes();
    u64::from_ne_bytes(bytes)
}

/// Writes the fingerprints of the analysed callables.
pub fn insert_all(conn: &Connection, fingerprints: &[SymbolFingerprints]) -> StorageResult<()> {
    let mut statement = conn.prepare_cached(sql::FINGERPRINT_INSERT)?;
    for found in fingerprints {
        let symbol = column_int(found.symbol.get())?;
        for entry in found.fingerprints.entries() {
            statement.execute(params![
                symbol,
                i64::from(entry.position),
                to_column(entry.hash)
            ])?;
        }
    }
    Ok(())
}

fn stored(conn: &Connection, snapshot: i64, symbol: SymbolId) -> StorageResult<Fingerprints> {
    let mut statement = conn.prepare_cached(sql::FINGERPRINTS_OF)?;
    let rows = statement.query_map(params![snapshot, column_int(symbol.get())?], |row| {
        let cols = Cols::new(row);
        Ok((cols.take::<i64>()?, cols.take::<i64>()?))
    })?;
    let mut entries = Vec::new();
    for row in rows {
        let (position, hash) = row?;
        entries.push(Fingerprint {
            hash: from_column(hash),
            position: small_from(position)?,
        });
    }
    Ok(Fingerprints::from_entries(entries))
}

/// Reads `(symbol, count)` rows of a prepared statement.
fn symbol_counts(
    conn: &Connection,
    statement: &str,
    bound: &[&dyn ToSql],
) -> StorageResult<HashMap<i64, u64>> {
    let mut prepared = conn.prepare_cached(statement)?;
    let rows = prepared.query_map(bound, |row| {
        let cols = Cols::new(row);
        Ok((cols.take::<i64>()?, cols.take::<i64>()?))
    })?;
    let mut found = HashMap::new();
    for row in rows {
        let (symbol, count) = row?;
        found.insert(symbol, id_from(count)?);
    }
    Ok(found)
}

/// How often a hash is stored (counted up to a cap), remembered across the queries of one batch:
/// the hashes of one project repeat from function to function.
type Frequencies = HashMap<i64, i64>;

/// What the queries of one batch share: how often hashes are stored and the ids of the excluded
/// files (looked up again only when the excluded paths change).
#[derive(Default)]
struct Batch {
    frequencies: Frequencies,
    excluded: Option<(Vec<RelativePath>, String)>,
}

impl Batch {
    /// The JSON list of the ids of the files of `paths` in the snapshot.
    fn excluded_ids(
        &mut self,
        conn: &Connection,
        snapshot: i64,
        paths: &[RelativePath],
    ) -> StorageResult<String> {
        let remembered = self.excluded.as_ref().filter(|(known, _)| known == paths);
        if let Some((_, ids)) = remembered {
            return Ok(ids.clone());
        }
        let mut prepared = conn.prepare_cached(sql::FILE_IDS_OF_PATHS)?;
        let rows = prepared.query_map(
            params![
                snapshot,
                json_labels(paths.iter().map(RelativePath::as_str))
            ],
            |row| row.get::<_, i64>(0),
        )?;
        let ids = json_list(rows.collect::<Result<Vec<i64>, _>>()?.into_iter());
        self.excluded = Some((paths.to_vec(), ids.clone()));
        Ok(ids)
    }
}

/// The hashes of the query, the ones that are stored least often first.
fn by_rarity(
    conn: &Connection,
    hashes: &[i64],
    known: &mut Frequencies,
) -> StorageResult<Vec<i64>> {
    let unknown: Vec<i64> = hashes
        .iter()
        .copied()
        .filter(|hash| !known.contains_key(hash))
        .collect();
    if !unknown.is_empty() {
        let mut prepared = conn.prepare_cached(sql::FINGERPRINT_FREQUENCIES)?;
        let rows = prepared.query_map(
            params![json_list(unknown.iter().copied()), FREQUENCY_CAP],
            two_numbers,
        )?;
        for row in rows {
            let (hash, frequency) = row?;
            known.insert(hash, frequency);
        }
    }
    let mut frequencies: Vec<(i64, i64)> = hashes
        .iter()
        .map(|hash| (known.get(hash).copied().unwrap_or(0), *hash))
        .collect();
    frequencies.sort_unstable();
    Ok(frequencies.into_iter().map(|(_, hash)| hash).collect())
}

/// The rarest hashes of the query that a function must hold one of to reach `smallest` shared
/// fingerprints: the functions that hold none of them share at most the weight of the others,
/// which is less than `smallest`.
fn prefix(rare_first: &[i64], query: &HashMap<i64, usize>, smallest: usize) -> Vec<i64> {
    let mut left: usize = query.values().sum();
    let mut chosen = Vec::new();
    for hash in rare_first {
        if left < smallest {
            break;
        }
        left -= query.get(hash).copied().unwrap_or(0);
        chosen.push(*hash);
    }
    chosen
}

/// Per stored function that holds a hash of the prefix, how many fingerprints it shares with the
/// query: for each hash the smaller of the two counts.
fn shared_counts(
    conn: &Connection,
    snapshot: i64,
    query: &HashMap<i64, usize>,
    (smallest, excluded): (usize, &str),
    known: &mut Frequencies,
) -> StorageResult<HashMap<i64, u64>> {
    let hashes: Vec<i64> = query.keys().copied().collect();
    let first = json_list(prefix(&by_rarity(conn, &hashes, known)?, query, smallest).into_iter());
    let mut prepared = conn.prepare_cached(sql::FINGERPRINTS_SHARED)?;
    let rows = prepared.query_map(
        params![snapshot, first, json_list(hashes.iter().copied()), excluded],
        three_numbers,
    )?;
    let mut shared: HashMap<i64, u64> = HashMap::new();
    for row in rows {
        let (symbol, hash, held) = row?;
        let wanted = query.get(&hash).copied().unwrap_or(0);
        let common = u64::try_from(wanted)
            .unwrap_or(u64::MAX)
            .min(id_from(held)?);
        *shared.entry(symbol).or_insert(0) += common;
    }
    Ok(shared)
}

/// A candidate: a stored function and the percent it resembles the query.
fn rank(
    shared: &HashMap<i64, u64>,
    sizes: &HashMap<i64, u64>,
    query_size: u64,
    minimum_percent: u32,
) -> Vec<(i64, u32)> {
    let mut ranked: Vec<(i64, u32)> = shared
        .iter()
        .filter_map(|(symbol, common)| {
            let size = sizes.get(symbol)?;
            let total = query_size + size - common;
            let percent = u32::try_from(common.saturating_mul(PERCENT_BASE) / total).ok()?;
            (percent >= minimum_percent).then_some((*symbol, percent))
        })
        .collect();
    ranked.sort_by_key(|(symbol, percent)| (std::cmp::Reverse(*percent), *symbol));
    ranked
}

fn labels(conn: &Connection, snapshot: i64, list: &str) -> StorageResult<HashMap<i64, Label>> {
    let mut statement = conn.prepare_cached(sql::SIMILAR_LABELS)?;
    let rows = statement.query_map(params![snapshot, list], |row| {
        let cols = Cols::new(row);
        Ok((
            cols.take::<i64>()?,
            Label {
                qualified: cols.take()?,
                kind: cols.take()?,
                path: cols.take()?,
                span: SpanColumns::read(&cols)?,
            },
        ))
    })?;
    let mut found = HashMap::new();
    for row in rows {
        let (symbol, label) = row?;
        found.insert(symbol, label);
    }
    Ok(found)
}

/// The columns of `SIMILAR_LABELS`, still raw.
struct Label {
    qualified: String,
    kind: String,
    path: String,
    span: SpanColumns,
}

fn hit(symbol: i64, percent: u32, label: &Label) -> StorageResult<SimilarHit> {
    Ok(SimilarHit {
        symbol: SymbolId::new(id_from(symbol)?),
        qualified_name: QualifiedName::new(label.qualified.clone())?,
        kind: label_from(&label.kind)?,
        path: RelativePath::new(label.path.clone())?,
        span: label.span.span()?,
        percent,
    })
}

/// With `common` shared fingerprints the percent is at most `common * 100 / size`, so a function
/// that shares fewer than this many cannot reach the minimum.
fn smallest_shared(minimum_percent: u32, size: u64) -> usize {
    let smallest = (u64::from(minimum_percent) * size)
        .div_ceil(PERCENT_BASE)
        .max(1);
    usize::try_from(smallest).unwrap_or(usize::MAX)
}

fn similar(
    conn: &Connection,
    snapshot: SnapshotId,
    query: &SimilarQuery<'_>,
    batch: &mut Batch,
) -> StorageResult<Vec<SimilarHit>> {
    let snapshot = column_int(snapshot.get())?;
    let excluded = batch.excluded_ids(conn, snapshot, query.exclude_paths)?;
    let counts = query_counts(query.fingerprints);
    let size = u64::try_from(query.fingerprints.entries().len()).unwrap_or(u64::MAX);
    let smallest = smallest_shared(query.minimum_percent, size);
    let mut shared = shared_counts(
        conn,
        snapshot,
        &counts,
        (smallest, &excluded),
        &mut batch.frequencies,
    )?;
    // The bound above is proven: a function that shares fewer fingerprints cannot reach the minimum.
    let least = u64::try_from(smallest).unwrap_or(u64::MAX);
    shared.retain(|_, common| *common >= least);
    if let Some(excluded) = query.exclude {
        shared.remove(&column_int(excluded.get())?);
    }
    let sizes = symbol_counts(
        conn,
        sql::FINGERPRINTS_SIZES,
        &[&snapshot, &json_list(shared.keys().copied()), &NO_MINIMUM],
    )?;
    let mut ranked = rank(&shared, &sizes, size, query.minimum_percent);
    ranked.truncate(usize::try_from(query.limit).unwrap_or(usize::MAX));
    let found = labels(
        conn,
        snapshot,
        &json_list(ranked.iter().map(|(symbol, _)| *symbol)),
    )?;
    ranked
        .iter()
        .filter_map(|(symbol, percent)| Some(hit(*symbol, *percent, found.get(symbol)?)))
        .collect()
}

/// The files of a snapshot that hold stored fingerprints, with their language.
fn fingerprinted_files(
    conn: &Connection,
    snapshot: SnapshotId,
) -> StorageResult<Vec<(RelativePath, LanguageId)>> {
    let mut statement = conn.prepare_cached(sql::FINGERPRINTED_FILES)?;
    let rows = statement.query_map(params![column_int(snapshot.get())?], |row| {
        let cols = Cols::new(row);
        Ok((cols.take::<String>()?, cols.take::<String>()?))
    })?;
    let mut files = Vec::new();
    for row in rows {
        let (path, language) = row?;
        files.push((RelativePath::new(path)?, label_from(&language)?));
    }
    Ok(files)
}

/// The next three columns of a row, all numbers.
fn three_numbers(row: &rusqlite::Row<'_>) -> rusqlite::Result<(i64, i64, i64)> {
    let cols = Cols::new(row);
    Ok((cols.take()?, cols.take()?, cols.take()?))
}

/// The columns of `FINGERPRINTED_SYMBOLS`: symbol, path and span.
fn place_row(row: &rusqlite::Row<'_>) -> rusqlite::Result<(i64, String, SpanColumns)> {
    let cols = Cols::new(row);
    Ok((cols.take()?, cols.take()?, SpanColumns::read(&cols)?))
}

/// The fingerprints of every function of a snapshot with the place of the function.
fn placed_fingerprints(
    conn: &Connection,
    snapshot: SnapshotId,
) -> StorageResult<Vec<PlacedFingerprints>> {
    let snapshot = column_int(snapshot.get())?;
    let mut places = fingerprinted_places(conn, snapshot)?;
    let mut statement = conn.prepare_cached(sql::SNAPSHOT_FINGERPRINTS)?;
    let rows = statement.query_map(params![snapshot], three_numbers)?;
    let mut found: Vec<PlacedFingerprints> = Vec::with_capacity(places.len());
    let mut entries: Vec<Fingerprint> = Vec::new();
    let mut current = None;
    for row in rows {
        let (symbol, position, hash) = row?;
        if current != Some(symbol) {
            finish_symbol(&mut found, &mut entries);
            current = Some(symbol);
            if let Some(place) = places.remove(&symbol) {
                found.push(place);
            }
        }
        entries.push(Fingerprint {
            hash: from_column(hash),
            position: small_from(position)?,
        });
    }
    finish_symbol(&mut found, &mut entries);
    Ok(found)
}

/// Hands the entries read for the last function pushed on to that function.
fn finish_symbol(found: &mut [PlacedFingerprints], entries: &mut Vec<Fingerprint>) {
    if let Some(last) = found.last_mut().filter(|last| last.fingerprints.is_empty()) {
        last.fingerprints = Fingerprints::from_entries(std::mem::take(entries));
    }
    entries.clear();
}

/// The place of every function of a snapshot that holds fingerprints, by symbol, with no
/// fingerprints yet.
fn fingerprinted_places(
    conn: &Connection,
    snapshot: i64,
) -> StorageResult<HashMap<i64, PlacedFingerprints>> {
    let mut statement = conn.prepare_cached(sql::FINGERPRINTED_SYMBOLS)?;
    let rows = statement.query_map(params![snapshot], place_row)?;
    let mut places = HashMap::new();
    for row in rows {
        let (symbol, path, span) = row?;
        places.insert(
            symbol,
            PlacedFingerprints {
                symbol: SymbolId::new(id_from(symbol)?),
                path: RelativePath::new(path)?,
                span: span.span()?,
                fingerprints: Fingerprints::from_entries(Vec::new()),
            },
        );
    }
    Ok(places)
}

/// How often each hash of a query is selected, as column values.
fn query_counts(query: &Fingerprints) -> HashMap<i64, usize> {
    let mut counts = HashMap::new();
    for entry in query.entries() {
        *counts.entry(to_column(entry.hash)).or_insert(0) += 1;
    }
    counts
}

impl SimilarityIndex for ProjectDb {
    fn fingerprints_of(
        &self,
        snapshot: SnapshotId,
        symbol: SymbolId,
    ) -> Result<Option<Fingerprints>, CodedError> {
        self.read(|conn| {
            let found = stored(conn, column_int(snapshot.get())?, symbol)?;
            Ok((!found.is_empty()).then_some(found))
        })
        .map_err(CodedError::from)
    }

    fn similar(
        &self,
        snapshot: SnapshotId,
        query: &SimilarQuery<'_>,
    ) -> Result<Vec<SimilarHit>, CodedError> {
        self.read(|conn| similar(conn, snapshot, query, &mut Batch::default()))
            .map_err(CodedError::from)
    }

    fn similar_each(
        &self,
        snapshot: SnapshotId,
        queries: &[SimilarQuery<'_>],
    ) -> Result<Vec<Vec<SimilarHit>>, CodedError> {
        self.read(|conn| {
            let mut batch = Batch::default();
            queries
                .iter()
                .map(|query| similar(conn, snapshot, query, &mut batch))
                .collect()
        })
        .map_err(CodedError::from)
    }

    fn fingerprinted_files(
        &self,
        snapshot: SnapshotId,
    ) -> Result<Option<Vec<(RelativePath, LanguageId)>>, CodedError> {
        self.read(|conn| fingerprinted_files(conn, snapshot))
            .map(Some)
            .map_err(CodedError::from)
    }

    fn snapshot_fingerprints(
        &self,
        snapshot: SnapshotId,
    ) -> Result<Option<Vec<PlacedFingerprints>>, CodedError> {
        self.read(|conn| placed_fingerprints(conn, snapshot))
            .map(Some)
            .map_err(CodedError::from)
    }
}
