//! The `ReferenceSites` port: the references that leave the functions of some files.

use codeskimr_application::error::CodedError;
use codeskimr_application::ports::{
    FileEdge, FileOwner, ReferencePlace, ReferencePlaces, ReferenceSite, ReferenceSites,
};
use codeskimr_domain::{
    Confidence, NamespaceGraph, QualifiedName, ReferenceKind, RelativePath, SnapshotId, SymbolKind,
};
use rusqlite::{Connection, params};

use crate::codec::{Cols, SpanColumns, column_int};
use crate::error::StorageResult;
use crate::sql;
use crate::store::ProjectDb;

/// The columns of `REFERENCE_SITES`, still raw.
struct Row {
    from: String,
    span: SpanColumns,
    to: String,
}

fn rows_of(conn: &Connection, snapshot: i64, file: &RelativePath) -> StorageResult<Vec<Row>> {
    let mut statement = conn.prepare_cached(sql::REFERENCE_SITES)?;
    let bind = params![
        snapshot,
        ReferenceKind::Test.label(),
        Confidence::Certain.label(),
        file.as_str()
    ];
    let rows = statement.query_map(bind, |row| {
        let cols = Cols::new(row);
        let _path: String = cols.take()?;
        Ok(Row {
            from: cols.take()?,
            span: SpanColumns::read(&cols)?,
            to: cols.take()?,
        })
    })?;
    Ok(rows.collect::<Result<_, _>>()?)
}

fn sites(
    conn: &Connection,
    snapshot: SnapshotId,
    files: &[RelativePath],
) -> StorageResult<Vec<ReferenceSite>> {
    let snapshot = column_int(snapshot.get())?;
    let mut found = Vec::new();
    for file in files {
        for row in rows_of(conn, snapshot, file)? {
            found.push(ReferenceSite {
                path: file.clone(),
                from: QualifiedName::new(row.from)?,
                span: row.span.span()?,
                to: QualifiedName::new(row.to)?,
            });
        }
    }
    Ok(found)
}

impl ReferenceSites for ProjectDb {
    fn references_from(
        &self,
        snapshot: SnapshotId,
        files: &[RelativePath],
    ) -> Result<Vec<ReferenceSite>, CodedError> {
        self.read(|conn| sites(conn, snapshot, files))
            .map_err(CodedError::from)
    }

    fn namespaces(&self, snapshot: SnapshotId) -> Result<NamespaceGraph, CodedError> {
        self.namespace_graph(snapshot)
    }
}

/// Hands every reference of the snapshot with the given confidence to `visit`, one row at a time.
fn places(
    conn: &Connection,
    snapshot: SnapshotId,
    confidence: Confidence,
    visit: &mut dyn FnMut(ReferencePlace),
) -> StorageResult<()> {
    let mut statement = conn.prepare_cached(sql::REFERENCE_PLACES)?;
    let bind = params![
        column_int(snapshot.get())?,
        ReferenceKind::Test.label(),
        confidence.label()
    ];
    let mut rows = statement.query(bind)?;
    while let Some(row) = rows.next()? {
        let cols = Cols::new(row);
        let path: String = cols.take()?;
        let span = SpanColumns::read(&cols)?;
        let (from, to): (String, String) = (cols.take()?, cols.take()?);
        visit(ReferencePlace {
            path: RelativePath::new(path)?,
            span: span.span()?,
            from: QualifiedName::new(from)?,
            to: QualifiedName::new(to)?,
        });
    }
    Ok(())
}

/// The references between files of the snapshot, counted per pair of files.
fn file_edges(conn: &Connection, snapshot: SnapshotId) -> StorageResult<Vec<FileEdge>> {
    let snapshot = column_int(snapshot.get())?;
    let (test, certain) = (ReferenceKind::Test.label(), Confidence::Certain.label());
    edge_rows(conn, sql::FILE_EDGES, params![snapshot, test, certain])
}

/// The pairs of files with a certain or a probable reference between them.
fn file_links(conn: &Connection, snapshot: SnapshotId) -> StorageResult<Vec<FileEdge>> {
    let snapshot = column_int(snapshot.get())?;
    let test = ReferenceKind::Test.label();
    let (certain, probable) = (Confidence::Certain.label(), Confidence::Probable.label());
    edge_rows(
        conn,
        sql::FILE_LINKS,
        params![snapshot, test, certain, probable],
    )
}

fn edge_rows(
    conn: &Connection,
    query: &str,
    bind: impl rusqlite::Params,
) -> StorageResult<Vec<FileEdge>> {
    let mut statement = conn.prepare_cached(query)?;
    let mut rows = statement.query(bind)?;
    let mut found = Vec::new();
    while let Some(row) = rows.next()? {
        let cols = Cols::new(row);
        let (from, to): (String, String) = (cols.take()?, cols.take()?);
        let count: i64 = cols.take()?;
        found.push(FileEdge {
            from: RelativePath::new(from)?,
            to: RelativePath::new(to)?,
            count: u32::try_from(count).unwrap_or(u32::MAX),
        });
    }
    Ok(found)
}

/// One symbol of every file that holds symbols.
fn file_owners(conn: &Connection, snapshot: SnapshotId) -> StorageResult<Vec<FileOwner>> {
    let mut statement = conn.prepare_cached(sql::FILE_OWNERS)?;
    let snapshot = column_int(snapshot.get())?;
    let (space, module) = (SymbolKind::Namespace.label(), SymbolKind::Module.label());
    let mut rows = statement.query(params![snapshot, space, module])?;
    let mut found = Vec::new();
    while let Some(row) = rows.next()? {
        let cols = Cols::new(row);
        let (path, symbol): (String, String) = (cols.take()?, cols.take()?);
        found.push(FileOwner {
            path: RelativePath::new(path)?,
            symbol: QualifiedName::new(symbol)?,
        });
    }
    Ok(found)
}

impl ReferencePlaces for ProjectDb {
    fn file_links(&self, snapshot: SnapshotId) -> Result<Vec<FileEdge>, CodedError> {
        self.read(|conn| file_links(conn, snapshot))
            .map_err(CodedError::from)
    }

    fn file_edges(&self, snapshot: SnapshotId) -> Result<Vec<FileEdge>, CodedError> {
        self.read(|conn| file_edges(conn, snapshot))
            .map_err(CodedError::from)
    }

    fn file_owners(&self, snapshot: SnapshotId) -> Result<Vec<FileOwner>, CodedError> {
        self.read(|conn| file_owners(conn, snapshot))
            .map_err(CodedError::from)
    }

    fn for_each_reference(
        &self,
        snapshot: SnapshotId,
        visit: &mut dyn FnMut(ReferencePlace),
    ) -> Result<(), CodedError> {
        self.read(|conn| places(conn, snapshot, Confidence::Certain, visit))
            .map_err(CodedError::from)
    }

    fn for_each_uncertain_reference(
        &self,
        snapshot: SnapshotId,
        visit: &mut dyn FnMut(ReferencePlace),
    ) -> Result<(), CodedError> {
        self.read(|conn| places(conn, snapshot, Confidence::Probable, visit))
            .map_err(CodedError::from)
    }

    fn namespaces(&self, snapshot: SnapshotId) -> Result<NamespaceGraph, CodedError> {
        self.namespace_graph(snapshot)
    }
}
