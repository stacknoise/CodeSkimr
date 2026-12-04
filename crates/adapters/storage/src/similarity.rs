//! The fingerprints of a snapshot and the `SimilarityIndex` port.
//!
//! The same Jaccard measure as `Fingerprints::similarity` and the duplicate check, repeats counted
//! (ADR 0168), computed from counts: the hashes of the query find the functions that share any of
//! them, how often they hold each of them and the sizes of those functions complete the union.

use std::collections::HashMap;

use codeskimr_application::error::CodedError;
use codeskimr_application::ports::{SimilarHit, SimilarQuery, SimilarityIndex, SymbolFingerprints};
use codeskimr_domain::{
    Fingerprint, Fingerprints, QualifiedName, RelativePath, SnapshotId, SymbolId,
};
use rusqlite::types::ToSql;
use rusqlite::{Connection, params};

use crate::codec::{Cols, SpanColumns, column_int, id_from, json_list, label_from, small_from};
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

/// The hashes of the query, the ones that are stored least often first.
fn by_rarity(conn: &Connection, hashes: &[i64]) -> StorageResult<Vec<i64>> {
    let mut prepared = conn.prepare_cached(sql::FINGERPRINT_FREQUENCIES)?;
    let rows = prepared.query_map(
        params![json_list(hashes.iter().copied()), FREQUENCY_CAP],
        |row| {
            let cols = Cols::new(row);
            Ok((cols.take::<i64>()?, cols.take::<i64>()?))
        },
    )?;
    let mut frequencies = Vec::new();
    for row in rows {
        let (hash, frequency) = row?;
        frequencies.push((frequency, hash));
    }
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
    smallest: usize,
) -> StorageResult<HashMap<i64, u64>> {
    let hashes: Vec<i64> = query.keys().copied().collect();
    let first = json_list(prefix(&by_rarity(conn, &hashes)?, query, smallest).into_iter());
    let mut prepared = conn.prepare_cached(sql::FINGERPRINTS_SHARED)?;
    let rows = prepared.query_map(
        params![snapshot, first, json_list(hashes.iter().copied())],
        |row| {
            let cols = Cols::new(row);
            Ok((
                cols.take::<i64>()?,
                cols.take::<i64>()?,
                cols.take::<i64>()?,
            ))
        },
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

fn similar(
    conn: &Connection,
    snapshot: SnapshotId,
    query: &SimilarQuery<'_>,
) -> StorageResult<Vec<SimilarHit>> {
    let snapshot = column_int(snapshot.get())?;
    let prints = query.fingerprints;
    let counts = query_counts(prints);
    let size = u64::try_from(prints.entries().len()).unwrap_or(u64::MAX);
    // With `common` shared fingerprints the percent is at most `common * 100 / size`, so a function
    // that shares fewer than this many cannot reach the minimum.
    let smallest = usize::try_from(
        (u64::from(query.minimum_percent) * size)
            .div_ceil(PERCENT_BASE)
            .max(1),
    )
    .unwrap_or(usize::MAX);
    let mut shared = shared_counts(conn, snapshot, &counts, smallest)?;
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
        self.read(|conn| similar(conn, snapshot, query))
            .map_err(CodedError::from)
    }
}
