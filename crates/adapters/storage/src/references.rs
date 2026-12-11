//! The references of a snapshot as stored.

use std::collections::{BTreeSet, HashSet};

use codeskimr_domain::{
    Confidence, Direction, FileId, Reference, ReferenceId, ReferenceKind, SymbolId, SymbolPair,
};
use rusqlite::{Connection, params};

use crate::codec::{Cols, SpanColumns, column_int, id_from, id_list, label_from};
use crate::consts::WHOLE_TABLE_SHARE;
use crate::error::StorageResult;
use crate::sql;

/// The columns of `REFERENCES_OF_SNAPSHOT`, still raw.
struct ReferenceRow {
    id: i64,
    from: i64,
    to: i64,
    file: i64,
    span: SpanColumns,
    kind: String,
    confidence: String,
    verified: bool,
}

// codeskimr: allow CHK-102 maps a row of the reference query into its columns
fn read_reference(cols: &Cols<'_>) -> rusqlite::Result<ReferenceRow> {
    Ok(ReferenceRow {
        id: cols.take()?,
        from: cols.take()?,
        to: cols.take()?,
        file: cols.take()?,
        span: SpanColumns::read(cols)?,
        kind: cols.take()?,
        confidence: cols.take()?,
        verified: cols.take()?,
    })
}

fn decode_reference(row: &ReferenceRow) -> StorageResult<Reference> {
    Ok(Reference {
        id: ReferenceId::new(id_from(row.id)?),
        from: SymbolId::new(id_from(row.from)?),
        to: SymbolId::new(id_from(row.to)?),
        file: FileId::new(id_from(row.file)?),
        span: row.span.span()?,
        kind: label_from::<ReferenceKind>(&row.kind)?,
        confidence: label_from::<Confidence>(&row.confidence)?,
        verified: row.verified,
    })
}

/// The ids that the first column of `statement` returns for `snapshot`.
pub(crate) fn id_set(
    conn: &Connection,
    statement: &str,
    snapshot: i64,
) -> StorageResult<HashSet<i64>> {
    let mut prepared = conn.prepare_cached(statement)?;
    let rows = prepared.query_map(params![snapshot], |row| row.get::<_, i64>(0))?;
    Ok(rows.collect::<Result<_, _>>()?)
}

/// Which references of a snapshot to read.
pub(crate) enum Which<'a> {
    /// Those that point at one of these symbols.
    To(&'a [SymbolId]),
    /// Those that start in one of these symbols.
    From(&'a [SymbolId]),
    /// Those that stand in one of these files.
    In(&'a [FileId]),
    /// Every reference.
    All,
}

/// The references of a snapshot: those whose file and target it holds.
pub(crate) fn load_references(conn: &Connection, snapshot: i64) -> StorageResult<Vec<Reference>> {
    load(conn, snapshot, &Which::All)
}

/// The references of a snapshot that `which` asks for: those whose file and target it holds.
pub(crate) fn load(
    conn: &Connection,
    snapshot: i64,
    which: &Which<'_>,
) -> StorageResult<Vec<Reference>> {
    let files = id_set(conn, sql::FILE_IDS, snapshot)?;
    let symbols = id_set(conn, sql::SYMBOL_IDS, snapshot)?;
    let symbols_of = |ids: &[SymbolId]| id_list(ids.iter().map(|id| id.get())).map(Some);
    let (statement, list) = match which {
        Which::To(ids) => (sql::REFERENCES_TO, symbols_of(ids)?),
        Which::From(ids) => (sql::REFERENCES_FROM, symbols_of(ids)?),
        Which::In(ids) => (
            sql::REFERENCES_IN,
            Some(id_list(ids.iter().map(|id| id.get()))?),
        ),
        Which::All => (sql::REFERENCES_OF_SNAPSHOT, None),
    };
    let statement = match which {
        Which::All => of_snapshot(conn, snapshot, statement)?,
        _ => statement.to_owned(),
    };
    let mut prepared = conn.prepare_cached(&statement)?;
    let mut rows = match &list {
        Some(list) => prepared.query(params![snapshot, list])?,
        None => prepared.query(params![snapshot])?,
    };
    let mut references = Vec::new();
    while let Some(row) = rows.next()? {
        let row = read_reference(&Cols::new(row))?;
        if files.contains(&row.file) && symbols.contains(&row.to) {
            references.push(decode_reference(&row)?);
        }
    }
    // The statements with a list read through an index; in the order of the ids the result does
    // not depend on which one.
    references.sort_unstable_by_key(|found| found.id);
    Ok(references)
}

/// The references of a snapshot that start in or point at the symbols `ids`, as the view
/// `snapshot_references` holds them: one statement through the index on the end of a reference,
/// whatever the size of the project (ADR 0089).
pub(crate) fn load_around(
    conn: &Connection,
    snapshot: i64,
    direction: Direction,
    ids: &[SymbolId],
) -> StorageResult<Vec<Reference>> {
    let statement = match direction {
        Direction::Incoming => sql::REFERENCES_INTO,
        Direction::Outgoing => sql::REFERENCES_OUT_OF,
    };
    let list = id_list(ids.iter().map(|id| id.get()))?;
    let mut prepared = conn.prepare_cached(statement)?;
    let mut rows = prepared.query(params![snapshot, list])?;
    let mut references = Vec::new();
    while let Some(row) = rows.next()? {
        references.push(decode_reference(&read_reference(&Cols::new(row))?)?);
    }
    Ok(references)
}

/// One usage that counts: who uses whom, whether it is certain, and whether the reference has the
/// kind `test`.
#[derive(Debug, Clone, Copy)]
pub(crate) struct Usage {
    pub(crate) from: SymbolId,
    pub(crate) to: SymbolId,
    pub(crate) certain: bool,
    pub(crate) test_kind: bool,
}

/// How the references of a snapshot are used, read in one pass over the table (ADR 0089): the
/// usages, the files that hold a reference of kind `test` and the symbols that override a member.
/// A usage is counted for production or test code only once the test code is marked (issue #639).
#[derive(Debug, Default)]
pub(crate) struct ReferenceFacts {
    pub(crate) usages: Vec<Usage>,
    pub(crate) test_files: HashSet<FileId>,
    pub(crate) overriding: HashSet<SymbolId>,
    /// The pairs (type, base type) of the references of kind `inherit` and `implement`.
    pub(crate) bases: Vec<(SymbolId, SymbolId)>,
}

/// Reads the references of a snapshot: those whose file and target it holds. References of a symbol
/// to itself are no usages; a reference is certain if its resolution is, or if level 2 verified
/// it.
pub(crate) fn reference_facts(conn: &Connection, snapshot: i64) -> StorageResult<ReferenceFacts> {
    let files = id_set(conn, sql::FILE_IDS, snapshot)?;
    let symbols = id_set(conn, sql::SYMBOL_IDS, snapshot)?;
    let marked = id_set(conn, sql::TEST_SYMBOL_IDS, snapshot)?;
    let mut prepared =
        conn.prepare_cached(&of_snapshot(conn, snapshot, sql::REFERENCE_TALLY_ROWS)?)?;
    let mut rows = prepared.query(params![snapshot])?;
    let mut facts = ReferenceFacts::default();
    while let Some(row) = rows.next()? {
        let cols = Cols::new(row);
        let (file, from, to): (i64, i64, i64) = (cols.take()?, cols.take()?, cols.take()?);
        if !files.contains(&file) || !symbols.contains(&to) {
            continue;
        }
        let kind = label_from::<ReferenceKind>(&cols.take::<String>()?)?;
        let probable = cols.take::<String>()? == Confidence::Probable.label();
        let verified: bool = cols.take()?;
        let from_marked = marked.contains(&from);
        let (from, to) = (SymbolId::new(id_from(from)?), SymbolId::new(id_from(to)?));
        let test_kind = kind == ReferenceKind::Test;
        // A reference of a symbol that the pack marked as a test comes from test code inside a
        // production file; only the references of a test file make it a test file (ADR 0141).
        if test_kind && !from_marked {
            facts.test_files.insert(FileId::new(id_from(file)?));
        }
        if from != to {
            facts.usages.push(Usage {
                from,
                to,
                certain: verified || !probable,
                test_kind,
            });
        }
        facts.note_kind(kind, (from, to));
    }
    Ok(facts)
}

impl ReferenceFacts {
    /// Keeps what the kind of a reference says about its ends: an override, a base type.
    fn note_kind(&mut self, kind: ReferenceKind, (from, to): (SymbolId, SymbolId)) {
        match kind {
            ReferenceKind::Override => {
                self.overriding.insert(from);
            }
            ReferenceKind::Inherit | ReferenceKind::Implement => self.bases.push((from, to)),
            _ => {}
        }
    }
}

/// The statement that reads the references of a snapshot: narrowed to the files of the snapshot,
/// so that a small project does not read the references of every project in the database. A
/// snapshot that holds most of the files reads the table in one pass instead, which is faster than
/// a lookup per file.
pub(crate) fn of_snapshot(
    conn: &Connection,
    snapshot: i64,
    statement: &str,
) -> StorageResult<String> {
    let (own, all): (i64, i64) = conn
        .prepare_cached(sql::FILE_SHARE)?
        .query_row(params![snapshot], |row| Ok((row.get(0)?, row.get(1)?)))?;
    Ok(if own.saturating_mul(WHOLE_TABLE_SHARE) > all {
        statement.to_owned()
    } else {
        format!("{statement}{}", sql::IN_FILES_OF_SNAPSHOT)
    })
}

/// The ends (start, target) of the references of a snapshot that are not of kind `test` and not
/// probable, whose file and target the snapshot holds, one per reference. They are what the
/// dependencies between namespaces count (issue #464).
pub(crate) fn certain_ends(
    conn: &Connection,
    snapshot: i64,
) -> StorageResult<Vec<(SymbolId, SymbolId)>> {
    let files = id_set(conn, sql::FILE_IDS, snapshot)?;
    let symbols = id_set(conn, sql::SYMBOL_IDS, snapshot)?;
    let mut prepared =
        conn.prepare_cached(&of_snapshot(conn, snapshot, sql::REFERENCE_ENDS_CERTAIN)?)?;
    let mut rows = prepared.query(params![
        snapshot,
        ReferenceKind::Test.label(),
        Confidence::Probable.label()
    ])?;
    let mut ends = Vec::new();
    while let Some(row) = rows.next()? {
        let cols = Cols::new(row);
        let (file, from, to): (i64, i64, i64) = (cols.take()?, cols.take()?, cols.take()?);
        if files.contains(&file) && symbols.contains(&to) {
            ends.push((SymbolId::new(id_from(from)?), SymbolId::new(id_from(to)?)));
        }
    }
    Ok(ends)
}

/// The files of a snapshot that hold a reference verified by level 2, in ascending order.
pub(crate) fn verified_files(conn: &Connection, snapshot: i64) -> StorageResult<Vec<FileId>> {
    let files = id_set(conn, sql::FILE_IDS, snapshot)?;
    let symbols = id_set(conn, sql::SYMBOL_IDS, snapshot)?;
    let mut prepared =
        conn.prepare_cached(&of_snapshot(conn, snapshot, sql::VERIFIED_REFERENCE_FILES)?)?;
    let mut rows = prepared.query(params![snapshot])?;
    let mut found = BTreeSet::new();
    while let Some(row) = rows.next()? {
        let (file, to): (i64, i64) = (row.get(0)?, row.get(1)?);
        if files.contains(&file) && symbols.contains(&to) {
            found.insert(id_from(file)?);
        }
    }
    Ok(found.into_iter().map(FileId::new).collect())
}

/// Each pair of start and target of the references of a snapshot once, in ascending order: those
/// that stand in `of` and do not start in `without`, references of kind `test` left out. It is
/// what coupling needs of them (ADR 0086).
pub(crate) fn reference_pairs(
    conn: &Connection,
    snapshot: i64,
    of: &[FileId],
    without: &[SymbolId],
) -> StorageResult<Vec<SymbolPair>> {
    let files = of
        .iter()
        .map(|file| column_int(file.get()))
        .collect::<StorageResult<HashSet<i64>>>()?;
    let skipped = without
        .iter()
        .map(|symbol| column_int(symbol.get()))
        .collect::<StorageResult<HashSet<i64>>>()?;
    let symbols = id_set(conn, sql::SYMBOL_IDS, snapshot)?;
    let mut prepared = conn.prepare_cached(&of_snapshot(conn, snapshot, sql::REFERENCE_PAIRS)?)?;
    let mut rows = prepared.query(params![snapshot, ReferenceKind::Test.label()])?;
    let mut found = BTreeSet::new();
    while let Some(row) = rows.next()? {
        let cols = Cols::new(row);
        let (file, from, to): (i64, i64, i64) = (cols.take()?, cols.take()?, cols.take()?);
        if files.contains(&file) && symbols.contains(&to) && !skipped.contains(&from) {
            found.insert((id_from(from)?, id_from(to)?));
        }
    }
    Ok(found
        .into_iter()
        .map(|(from, to)| (SymbolId::new(from), SymbolId::new(to)))
        .collect())
}
