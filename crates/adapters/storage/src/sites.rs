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
use crate::module_names::ModuleRenames;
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
    let renames = ModuleRenames::load(conn, snapshot)?;
    let mut found = Vec::new();
    for file in files {
        for row in rows_of(conn, snapshot, file)? {
            found.push(ReferenceSite {
                path: file.clone(),
                from: QualifiedName::new(renames.of(row.from))?,
                span: row.span.span()?,
                to: QualifiedName::new(renames.of(row.to))?,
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

/// The place that a row of `REFERENCE_PLACES` or `AMBIGUOUS_REFERENCES` holds.
fn place_of(row: &rusqlite::Row<'_>, renames: &ModuleRenames) -> StorageResult<ReferencePlace> {
    let cols = Cols::new(row);
    let path: String = cols.take()?;
    let span = SpanColumns::read(&cols)?;
    let (from, to): (String, String) = (cols.take()?, cols.take()?);
    Ok(ReferencePlace {
        path: RelativePath::new(path)?,
        span: span.span()?,
        from: QualifiedName::new(renames.of(from))?,
        to: QualifiedName::new(renames.of(to))?,
    })
}

/// Which references `walk` hands out.
#[derive(Clone, Copy)]
enum Rows {
    /// The certain ones that are no test and match one symbol only.
    Certain,
    /// The probable ones that are no test.
    Uncertain,
    /// The probable ones that level 2 did not check, of every kind (`RES-301`).
    Ambiguous,
}

impl Rows {
    fn query(self) -> &'static str {
        match self {
            Self::Ambiguous => sql::AMBIGUOUS_REFERENCES,
            Self::Certain | Self::Uncertain => sql::REFERENCE_PLACES,
        }
    }

    /// The values the query of these rows takes after the snapshot.
    fn bind(self) -> Vec<&'static str> {
        match self {
            Self::Certain => vec![ReferenceKind::Test.label(), Confidence::Certain.label()],
            Self::Uncertain => vec![ReferenceKind::Test.label(), Confidence::Probable.label()],
            Self::Ambiguous => vec![Confidence::Probable.label()],
        }
    }
}

/// Hands the rows of the snapshot to `visit` as places, one row at a time.
fn places(
    conn: &Connection,
    snapshot: SnapshotId,
    rows: Rows,
    visit: &mut dyn FnMut(ReferencePlace),
) -> StorageResult<()> {
    let renames = ModuleRenames::load(conn, column_int(snapshot.get())?)?;
    let mut statement = conn.prepare_cached(rows.query())?;
    let first = rusqlite::types::Value::Integer(column_int(snapshot.get())?);
    let rest = rows
        .bind()
        .into_iter()
        .map(|text| rusqlite::types::Value::Text(text.to_owned()));
    let mut found = statement.query(rusqlite::params_from_iter(
        std::iter::once(first).chain(rest),
    ))?;
    while let Some(row) = found.next()? {
        visit(place_of(row, &renames)?);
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
    let renames = ModuleRenames::load(conn, snapshot)?;
    let (space, module) = (SymbolKind::Namespace.label(), SymbolKind::Module.label());
    let mut rows = statement.query(params![snapshot, space, module])?;
    let mut found = Vec::new();
    while let Some(row) = rows.next()? {
        let cols = Cols::new(row);
        let (path, symbol): (String, String) = (cols.take()?, cols.take()?);
        found.push(FileOwner {
            path: RelativePath::new(path)?,
            symbol: QualifiedName::new(renames.of(symbol))?,
        });
    }
    Ok(found)
}

impl ProjectDb {
    fn walk(
        &self,
        snapshot: SnapshotId,
        rows: Rows,
        visit: &mut dyn FnMut(ReferencePlace),
    ) -> Result<(), CodedError> {
        self.read(|conn| places(conn, snapshot, rows, visit))
            .map_err(CodedError::from)
    }
}

impl ReferencePlaces for ProjectDb {
    fn naming_rules(&self, snapshot: SnapshotId) -> Result<Option<String>, CodedError> {
        self.read(|conn| crate::module_names::naming_rules(conn, column_int(snapshot.get())?))
            .map_err(CodedError::from)
    }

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
        self.walk(snapshot, Rows::Certain, visit)
    }

    fn for_each_uncertain_reference(
        &self,
        snapshot: SnapshotId,
        visit: &mut dyn FnMut(ReferencePlace),
    ) -> Result<(), CodedError> {
        self.walk(snapshot, Rows::Uncertain, visit)
    }

    fn for_each_ambiguous_reference(
        &self,
        snapshot: SnapshotId,
        visit: &mut dyn FnMut(ReferencePlace),
    ) -> Result<(), CodedError> {
        self.walk(snapshot, Rows::Ambiguous, visit)
    }

    fn namespaces(&self, snapshot: SnapshotId) -> Result<NamespaceGraph, CodedError> {
        self.namespace_graph(snapshot)
    }
}
