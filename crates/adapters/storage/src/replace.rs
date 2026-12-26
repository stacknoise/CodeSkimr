//! Level 2: replaces the references and the symbols of origin `index` of some files of the newest
//! snapshot (ADR 0033, ADR 0055).

use std::collections::{BTreeMap, BTreeSet, HashSet};

use codeskimr_application::ports::Level2Replacement;
use codeskimr_codes::ErrorCode;
use codeskimr_domain::{
    Confidence, FileId, ProjectId, Reference, Snapshot, SnapshotId, SnapshotStats, Symbol,
    SymbolOrigin, coupling,
};
use rusqlite::{Connection, params};

use crate::codec::{column_int, id_from, id_list};
use crate::consts::DISOWNED_CHUNK;
use crate::error::{StorageError, StorageResult};
use crate::headers::{
    insert_metric, insert_reference, insert_symbol, latest_snapshot, set_totals, totals,
};
use crate::previous::load_latest_index;
use crate::projects::load_layers;
use crate::read_models;
use crate::references::id_set;
use crate::shadowed::{Range, drop_shadowed, range_of};
use crate::sql;
use crate::symbol_statistics::forget as forget_statistics;

/// Whether `id` is in `ids`; an id beyond the column range is in none.
fn contains(ids: &HashSet<i64>, id: u64) -> bool {
    column_int(id).is_ok_and(|value| ids.contains(&value))
}

/// Fails with `DanglingReference` unless every file is in the snapshot. The files of the snapshot
/// are read once, so the check costs one query however many files there are.
fn check_files(conn: &Connection, snapshot: i64, change: &Level2Replacement) -> StorageResult<()> {
    let held = id_set(conn, sql::FILE_IDS, snapshot)?;
    if change.files.iter().all(|file| contains(&held, file.get())) {
        Ok(())
    } else {
        Err(StorageError::DanglingReference)
    }
}

/// Fails with `DanglingReference` unless every new symbol is of origin `index` and stands in one
/// of the files, and every parent is a stored symbol of the snapshot or a new one of the same
/// file. `held` are the symbols of the snapshot, read after the new ones are inserted.
fn check_symbols(held: &HashSet<i64>, change: &Level2Replacement) -> StorageResult<()> {
    let files: HashSet<FileId> = change.files.iter().copied().collect();
    let files_of: BTreeMap<_, _> = change.symbols.iter().map(|s| (s.id, s.file)).collect();
    let ok = change.symbols.iter().all(|symbol| {
        symbol.origin == SymbolOrigin::Index
            && files.contains(&symbol.file)
            && symbol
                .parent
                .is_none_or(|parent| match files_of.get(&parent) {
                    Some(file) => *file == symbol.file,
                    None => contains(held, parent.get()),
                })
    });
    if ok {
        Ok(())
    } else {
        Err(StorageError::DanglingReference)
    }
}

/// Fails with `DanglingReference` unless every reference stands in one of the files and joins two
/// symbols of the snapshot (`held`, read after the new symbols are inserted).
fn check_references(held: &HashSet<i64>, change: &Level2Replacement) -> StorageResult<()> {
    let files: HashSet<u64> = change.files.iter().map(|file| file.get()).collect();
    let ok = change.references.iter().all(|reference| {
        files.contains(&reference.file.get())
            && contains(held, reference.from.get())
            && contains(held, reference.to.get())
    });
    if ok {
        Ok(())
    } else {
        Err(StorageError::DanglingReference)
    }
}

/// Removes the symbols of origin `index` of the files, and with them every reference that points
/// at one or starts in one (also from another file: its target is gone), and the references that
/// an earlier level 2 run verified in the files. Level 1 references stay until a new verified
/// reference answers at their place (`drop_shadowed`).
fn clear(conn: &Connection, files: &[FileId]) -> StorageResult<()> {
    for file in files {
        let id = column_int(file.get())?;
        conn.execute(sql::VERIFIED_REFERENCES_OF_FILE_DELETE, params![id])?;
        let origin = SymbolOrigin::Index.label();
        conn.execute(sql::ORIGIN_REFERENCES_DELETE, params![id, origin])?;
        conn.execute(sql::ORIGIN_SYMBOLS_DELETE, params![id, origin])?;
    }
    Ok(())
}

/// Removes the level 1 references that the new ones answer or that the index contradicts.
fn drop_contradicted(conn: &Connection, change: &Level2Replacement) -> StorageResult<()> {
    drop_shadowed(conn, &change.files)?;
    drop_disowned(conn, change)
}

/// Removes the level 1 references that the index contradicts (ADR 0182), only in the replaced
/// files and only where no indexer checked them.
fn drop_disowned(conn: &Connection, change: &Level2Replacement) -> StorageResult<()> {
    if change.disowned.is_empty() {
        return Ok(());
    }
    let files = id_list(change.files.iter().map(|file| file.get()))?;
    let mut delete = conn.prepare_cached(sql::DISOWNED_REFERENCES_DELETE)?;
    for chunk in change.disowned.chunks(DISOWNED_CHUNK) {
        let ids = id_list(chunk.iter().map(|id| id.get()))?;
        delete.execute(params![ids, files])?;
    }
    Ok(())
}

fn insert_symbols(conn: &Connection, symbols: &[Symbol]) -> StorageResult<()> {
    symbols
        .iter()
        .try_for_each(|symbol| insert_symbol(conn, symbol, None))
}

fn project_of(conn: &Connection, snapshot: i64) -> StorageResult<ProjectId> {
    let id: i64 = conn
        .query_row(sql::SNAPSHOT_PROJECT, params![snapshot], |row| row.get(0))
        .map_err(|_| StorageError::DanglingReference)?;
    Ok(ProjectId::new(id_from(id)?))
}

/// Replaces the symbols of origin `index` and the verified references of the files in the newest
/// snapshot of its project; level 1 references stay where level 2 found nothing. Any other snapshot
/// is refused, because its files may be shared with newer ones.
pub(crate) fn replace_level2(
    conn: &Connection,
    change: &Level2Replacement,
) -> StorageResult<Snapshot> {
    apply(conn, change, false)
}

/// Adds the references of a further run of an indexer to the files, keeping what an earlier run
/// verified there (ADR 0266): nothing is cleared, and a new reference whose range holds a
/// verified one already is dropped. The new symbols of the change must be none.
pub(crate) fn extend_level2(
    conn: &Connection,
    change: &Level2Replacement,
) -> StorageResult<Snapshot> {
    if !change.symbols.is_empty() {
        return Err(StorageError::DanglingReference);
    }
    apply(conn, change, true)
}

/// A file and a range in it.
type At = (u64, Range);

/// The ranges of the references that level 2 verified in `files`, as file and range.
fn verified_places(conn: &Connection, files: &[FileId]) -> StorageResult<HashSet<At>> {
    let mut found = HashSet::new();
    let mut statement = conn.prepare_cached(sql::VERIFIED_RANGES_OF_FILE)?;
    for file in files {
        let rows = statement.query_map(params![column_int(file.get())?], |row| range_of(row, 0))?;
        for row in rows {
            found.insert((file.get(), row?));
        }
    }
    Ok(found)
}

/// The file and the range of a reference, as `verified_places` names them.
fn place_of(reference: &Reference) -> At {
    let (start, end) = (reference.span.start(), reference.span.end());
    (
        reference.file.get(),
        Range {
            start: (i64::from(start.line), i64::from(start.column)),
            end: (i64::from(end.line), i64::from(end.column)),
        },
    )
}

/// Inserts the references of `change` except those at a place of `kept`.
fn insert_new(
    conn: &Connection,
    change: &Level2Replacement,
    (holders, kept): (&Holders, &HashSet<At>),
) -> StorageResult<()> {
    let snapshot = column_int(change.snapshot.get())?;
    let mut insert = conn.prepare_cached(sql::REFERENCE_INSERT)?;
    for reference in change
        .references
        .iter()
        .filter(|reference| !kept.contains(&place_of(reference)))
    {
        // A reference is visible from the oldest snapshot that holds its file, so every snapshot
        // that shares the file shows the same references.
        let first = holders
            .oldest
            .get(&reference.file)
            .copied()
            .unwrap_or(snapshot);
        insert_reference(&mut insert, first, reference)?;
    }
    Ok(())
}

fn apply(conn: &Connection, change: &Level2Replacement, additive: bool) -> StorageResult<Snapshot> {
    let snapshot = column_int(change.snapshot.get())?;
    let project = project_of(conn, snapshot)?;
    let latest = latest_snapshot(conn, project)?.ok_or(StorageError::DanglingReference)?;
    if latest.id != change.snapshot {
        return Err(StorageError::DanglingReference);
    }
    check_files(conn, snapshot, change)?;
    let kept = if additive {
        verified_places(conn, &change.files)?
    } else {
        clear(conn, &change.files)?;
        HashSet::new()
    };
    insert_symbols(conn, &change.symbols)?;
    let held = id_set(conn, sql::SYMBOL_IDS, snapshot)?;
    check_symbols(&held, change)?;
    check_references(&held, change)?;
    let holders = holders(conn, change)?;
    insert_new(conn, change, (&holders, &kept))?;
    drop_contradicted(conn, change)?;
    let mut stats = None;
    for affected in &holders.all {
        let refreshed = refresh(conn, *affected, project)?;
        if *affected == change.snapshot {
            stats = Some(refreshed);
        }
    }
    refresh_coupling(conn, change.snapshot, project)?;
    // The numbers of the statistics counted the references that were replaced: they are counted
    // again at the next question (ADR 0091).
    let mut stale = holders.all.clone();
    stale.insert(change.snapshot);
    for affected in &stale {
        forget_statistics(conn, column_int(affected.get())?)?;
    }
    // The latest snapshot holds the replaced files, so it was refreshed above.
    match stats {
        Some(stats) => Ok(Snapshot { stats, ..latest }),
        None => latest_snapshot(conn, project)?.ok_or(StorageError::DanglingReference),
    }
}

/// The snapshots that hold the replaced files. They share the rows of a file (ADR 0032), so their
/// totals and read models change with it.
struct Holders {
    all: BTreeSet<SnapshotId>,
    /// The oldest snapshot of each file, as a raw id.
    oldest: BTreeMap<FileId, i64>,
}

fn holders(conn: &Connection, change: &Level2Replacement) -> StorageResult<Holders> {
    let mut found = Holders {
        all: BTreeSet::new(),
        oldest: BTreeMap::new(),
    };
    let mut statement = conn.prepare_cached(sql::SNAPSHOTS_WITH_FILE)?;
    for file in &change.files {
        let rows =
            statement.query_map(params![column_int(file.get())?], |row| row.get::<_, i64>(0))?;
        for row in rows {
            let id = row?;
            found.all.insert(SnapshotId::new(id_from(id)?));
            let oldest = found.oldest.entry(*file).or_insert(id);
            *oldest = (*oldest).min(id);
        }
    }
    Ok(found)
}

/// Counts the ambiguous places of `snapshot` again, because verified references change them, and
/// stores the number as the count of the snapshot and as its warning `RES-301`. The warning
/// of the scan counted level 1 alone, so without this the notice of the UI would still tell the
/// number from before level 2 (ADR 0086).
fn recount_ambiguous(conn: &Connection, snapshot: i64) -> StorageResult<()> {
    let places = i64::try_from(ambiguous_places(conn, snapshot)?).unwrap_or(i64::MAX);
    let code = ErrorCode::AmbiguousReference.id();
    conn.execute(sql::SNAPSHOT_AMBIGUOUS_SET, params![places, snapshot])?;
    conn.execute(sql::WARNING_DELETE, params![snapshot, code])?;
    if places > 0 {
        conn.execute(sql::WARNING_INSERT, params![snapshot, code, places])?;
    }
    Ok(())
}

/// How many places of the snapshot have several probable references that no indexer checked.
pub(crate) fn ambiguous_places(conn: &Connection, snapshot: i64) -> StorageResult<u64> {
    let places: i64 = conn.query_row(
        sql::AMBIGUOUS_PLACES_COUNT,
        params![snapshot, Confidence::Probable.label()],
        |row| row.get(0),
    )?;
    Ok(u64::try_from(places).unwrap_or(0))
}

/// Builds the read models of `snapshot` again and writes its totals, and counts its ambiguous
/// places again.
fn refresh(
    conn: &Connection,
    snapshot: SnapshotId,
    project: ProjectId,
) -> StorageResult<SnapshotStats> {
    let id = column_int(snapshot.get())?;
    recount_ambiguous(conn, id)?;
    for delete in sql::READ_MODELS_DELETE {
        conn.execute(delete, params![id])?;
    }
    let tests = read_models::rebuild(conn, snapshot, &load_layers(conn, project)?)?;
    // The totals count the references from the usage counts, so the read models come first.
    let stats = totals(conn, snapshot, tests)?;
    set_totals(conn, snapshot, stats)?;
    crate::trend::refresh_sizes(conn, project)?;
    Ok(stats)
}

/// Calculates the coupling of the newest snapshot again from its stored references, because the
/// replaced ones change which units depend on which (ADR 0037). Older snapshots keep theirs.
fn refresh_coupling(
    conn: &Connection,
    snapshot: SnapshotId,
    project: ProjectId,
) -> StorageResult<()> {
    let id = column_int(snapshot.get())?;
    let index = load_latest_index(conn, project)?;
    let metrics = coupling(&index.symbols, &index.references)?;
    conn.execute(sql::COUPLING_DELETE, params![id])?;
    for metric in &metrics {
        insert_metric(conn, id, metric)?;
    }
    Ok(())
}
