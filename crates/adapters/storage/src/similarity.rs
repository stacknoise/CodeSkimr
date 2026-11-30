//! The fingerprints of a snapshot and the `SimilarityIndex` port.
//!
//! The same Jaccard measure as `Fingerprints::similarity` and the duplicate check, computed from
//! counts: the hashes of the query find the functions that share any of them, the sizes of those
//! functions complete the union.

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

/// The `count` hashes that are stored least often: any function that shares `distinct - count + 1`
/// hashes of the query holds at least one of them, so only the functions that hold one can reach
/// the similarity asked for.
fn rarest(conn: &Connection, hashes: &[i64], count: usize) -> StorageResult<Vec<i64>> {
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
    Ok(frequencies
        .into_iter()
        .take(count)
        .map(|(_, hash)| hash)
        .collect())
}

/// Per stored function that shares at least `smallest` of the distinct `hashes`, how many it
/// shares.
fn shared_counts(
    conn: &Connection,
    snapshot: i64,
    hashes: &[i64],
    smallest: u64,
) -> StorageResult<HashMap<i64, u64>> {
    let prefix = hashes
        .len()
        .saturating_sub(usize::try_from(smallest).unwrap_or(usize::MAX))
        + 1;
    let first = json_list(rarest(conn, hashes, prefix)?.into_iter());
    symbol_counts(
        conn,
        sql::FINGERPRINTS_SHARED,
        &[
            &snapshot,
            &first,
            &json_list(hashes.iter().copied()),
            &column_int(smallest)?,
        ],
    )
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
    let hashes = distinct_hashes(prints);
    let distinct = u64::try_from(hashes.len()).unwrap_or(u64::MAX);
    // With `common` shared hashes the percent is at most `common * 100 / distinct`, so a function
    // that shares fewer than this many cannot reach the minimum.
    let smallest = (u64::from(query.minimum_percent) * distinct)
        .div_ceil(PERCENT_BASE)
        .max(1);
    let mut shared = shared_counts(conn, snapshot, &hashes, smallest)?;
    if let Some(excluded) = query.exclude {
        shared.remove(&column_int(excluded.get())?);
    }
    let sizes = symbol_counts(
        conn,
        sql::FINGERPRINTS_SIZES,
        &[&snapshot, &json_list(shared.keys().copied()), &NO_MINIMUM],
    )?;
    let mut ranked = rank(&shared, &sizes, distinct, query.minimum_percent);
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

/// The distinct hashes of a query as column values.
fn distinct_hashes(query: &Fingerprints) -> Vec<i64> {
    let mut hashes: Vec<i64> = query
        .entries()
        .iter()
        .map(|entry| to_column(entry.hash))
        .collect();
    hashes.sort_unstable();
    hashes.dedup();
    hashes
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
