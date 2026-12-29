//! The lookup of one symbol and the `CodeIndex` port.

use codeskimr_application::error::CodedError;
use codeskimr_application::ports::{
    CodeIndex, CodeSpan, FileHit, LanguageShare, MemberRef, ScanEntry, SearchHit, SymbolDetail,
    SymbolKey, TypeFocus,
};
use codeskimr_domain::{
    CallForm, ContentHash, CrateUses, FileId, LanguageId, Layer, LayerEdge, LayerName, Metric,
    MetricValue, NamespaceFiles, NamespaceGraph, ProbableEdge, ProjectId, QualifiedName,
    RelativePath, Snapshot, SnapshotId, Symbol, SymbolId, SymbolKind, SymbolName,
};
use std::collections::{BTreeSet, HashMap};

use rusqlite::{Connection, OptionalExtension, params};

use crate::codec::{Cols, SpanColumns, column_int, id_from, json_labels, label_from, small_from};
use crate::error::{StorageError, StorageResult};
use crate::sql;
use crate::store::ProjectDb;

/// The columns of `SYMBOL_SELECT`, still raw.
pub(crate) struct SymbolRow {
    id: i64,
    file: i64,
    kind: String,
    name: String,
    qualified: String,
    parent: Option<i64>,
    visibility: Option<String>,
    is_static: bool,
    span: SpanColumns,
    signature: Option<String>,
    doc: Option<String>,
    origin: String,
    is_test: bool,
    is_entry: bool,
    min_arguments: Option<i64>,
    max_arguments: Option<i64>,
    extension: i64,
    return_type: Option<String>,
    type_parameters: Option<i64>,
    path: String,
}

pub(crate) fn read_row(cols: &Cols<'_>) -> rusqlite::Result<SymbolRow> {
    Ok(SymbolRow {
        id: cols.take()?,
        file: cols.take()?,
        kind: cols.take()?,
        name: cols.take()?,
        qualified: cols.take()?,
        parent: cols.take()?,
        visibility: cols.take()?,
        is_static: cols.take()?,
        span: SpanColumns::read(cols)?,
        signature: cols.take()?,
        doc: cols.take()?,
        origin: cols.take()?,
        is_test: cols.take()?,
        is_entry: cols.take()?,
        min_arguments: cols.take()?,
        max_arguments: cols.take()?,
        extension: cols.take()?,
        return_type: cols.take()?,
        type_parameters: cols.take()?,
        path: cols.take()?,
    })
}

/// A stored limit of arguments as the number it is.
fn argument_limit(value: Option<i64>) -> StorageResult<Option<u16>> {
    value
        .map(u16::try_from)
        .transpose()
        .map_err(|_| StorageError::OutOfRange)
}

pub(crate) fn decode(row: SymbolRow) -> StorageResult<(Symbol, RelativePath)> {
    let symbol = Symbol {
        is_test: row.is_test,
        is_entry: row.is_entry,
        min_arguments: argument_limit(row.min_arguments)?,
        max_arguments: argument_limit(row.max_arguments)?,
        form: if row.extension != 0 {
            CallForm::Extension
        } else {
            CallForm::Member
        },
        id: SymbolId::new(id_from(row.id)?),
        file: FileId::new(id_from(row.file)?),
        kind: label_from(&row.kind)?,
        name: SymbolName::new(row.name)?,
        qualified_name: QualifiedName::new(row.qualified)?,
        parent: row
            .parent
            .map(|parent| id_from(parent).map(SymbolId::new))
            .transpose()?,
        visibility: row.visibility.as_deref().map(label_from).transpose()?,
        is_static: row.is_static,
        span: row.span.span()?,
        signature: row.signature,
        doc: row.doc,
        origin: label_from(&row.origin)?,
        return_type: row.return_type,
        type_parameters: argument_limit(row.type_parameters)?,
    };
    Ok((symbol, RelativePath::new(row.path)?))
}

fn find_symbol(
    conn: &Connection,
    snapshot: i64,
    key: &SymbolKey,
) -> StorageResult<Option<(Symbol, RelativePath)>> {
    let found = match key {
        SymbolKey::Id(id) => {
            let statement = format!("{}{}", sql::SYMBOL_SELECT, sql::SYMBOL_BY_ID);
            conn.prepare_cached(&statement)?
                .query_row(params![snapshot, column_int(id.get())?], |row| {
                    read_row(&Cols::new(row))
                })
                .optional()?
        }
        SymbolKey::Qualified(name) => {
            let statement = format!("{}{}", sql::SYMBOL_SELECT, sql::SYMBOL_BY_NAME);
            conn.prepare_cached(&statement)?
                .query_row(params![snapshot, name.as_str()], |row| {
                    read_row(&Cols::new(row))
                })
                .optional()?
        }
    };
    found.map(decode).transpose()
}

/// Runs a query of a snapshot and a JSON list and hands every row to `visit`.
fn each_row_of_list(
    conn: &Connection,
    (statement, snapshot, json): (&str, i64, String),
    mut visit: impl FnMut(&Cols<'_>) -> StorageResult<()>,
) -> StorageResult<()> {
    let mut prepared = conn.prepare_cached(statement)?;
    let mut rows = prepared.query(params![snapshot, json])?;
    while let Some(row) = rows.next()? {
        visit(&Cols::new(row))?;
    }
    Ok(())
}

/// The id and kind of the symbols with these names, in one query; the lowest id of a name wins.
fn symbols_by_name(
    conn: &Connection,
    snapshot: i64,
    names: &[QualifiedName],
) -> StorageResult<HashMap<String, (SymbolId, SymbolKind)>> {
    let json = json_labels(names.iter().map(QualifiedName::as_str));
    let mut found = HashMap::new();
    each_row_of_list(conn, (sql::SYMBOLS_BY_NAMES, snapshot, json), |cols| {
        let (name, id, kind): (String, i64, String) = (cols.take()?, cols.take()?, cols.take()?);
        found
            .entry(name)
            .or_insert((SymbolId::new(id_from(id)?), label_from(&kind)?));
        Ok(())
    })?;
    Ok(found)
}

/// The first line of each of these symbols, in one query.
fn symbol_start_lines(
    conn: &Connection,
    snapshot: i64,
    ids: &[SymbolId],
) -> StorageResult<HashMap<SymbolId, u32>> {
    let texts: Vec<String> = ids.iter().map(|id| id.get().to_string()).collect();
    let json = json_labels(texts.iter().map(String::as_str));
    let mut found = HashMap::new();
    each_row_of_list(conn, (sql::SYMBOL_START_LINES, snapshot, json), |cols| {
        let (id, line): (i64, i64) = (cols.take()?, cols.take()?);
        found.insert(SymbolId::new(id_from(id)?), small_from(line)?);
        Ok(())
    })?;
    Ok(found)
}

/// The symbols of one file of a snapshot, in the order of their start.
fn file_symbols(
    conn: &Connection,
    snapshot: i64,
    path: &RelativePath,
) -> StorageResult<Vec<Symbol>> {
    let statement = format!("{}{}", sql::SYMBOL_SELECT, sql::SYMBOL_IN_FILE);
    let mut prepared = conn.prepare_cached(&statement)?;
    let rows = prepared.query_map(params![snapshot, path.as_str()], |row| {
        read_row(&Cols::new(row))
    })?;
    let mut found = Vec::new();
    for row in rows {
        found.push(decode(row?)?.0);
    }
    Ok(found)
}

/// The symbols with this qualified name and the paths of their files, in the order of their ids.
fn symbols_named(
    conn: &Connection,
    snapshot: i64,
    name: &QualifiedName,
    limit: u32,
) -> StorageResult<Vec<(Symbol, RelativePath)>> {
    let statement = format!("{}{}", sql::SYMBOL_SELECT, sql::SYMBOLS_NAMED);
    let mut prepared = conn.prepare_cached(&statement)?;
    let rows = prepared.query_map(params![snapshot, name.as_str(), i64::from(limit)], |row| {
        read_row(&Cols::new(row))
    })?;
    let mut found = Vec::new();
    for row in rows {
        found.push(decode(row?)?);
    }
    Ok(found)
}

/// The paths of the files whose path ends with `tail`. The text is a bound value and compared
/// as text: `%` and `_` in it are no wildcards.
fn files_ending_with(
    conn: &Connection,
    snapshot: i64,
    tail: &str,
    ignore_case: bool,
    limit: u32,
) -> StorageResult<Vec<RelativePath>> {
    let mut prepared = conn.prepare_cached(sql::FILES_ENDING_WITH)?;
    let rows = prepared.query_map(
        params![
            snapshot,
            tail,
            tail.to_lowercase(),
            i64::from(ignore_case),
            i64::from(limit)
        ],
        |row| row.get::<_, String>(0),
    )?;
    let mut found = Vec::new();
    for row in rows {
        found.push(RelativePath::new(row?)?);
    }
    Ok(found)
}

fn read_member(cols: &Cols<'_>) -> rusqlite::Result<(i64, String, String)> {
    Ok((cols.take()?, cols.take()?, cols.take()?))
}

fn members(conn: &Connection, snapshot: i64, symbol: SymbolId) -> StorageResult<Vec<MemberRef>> {
    let mut statement = conn.prepare_cached(sql::MEMBERS_OF)?;
    let rows = statement.query_map(params![snapshot, column_int(symbol.get())?], |row| {
        read_member(&Cols::new(row))
    })?;
    let mut found = Vec::new();
    for row in rows {
        let (id, name, kind) = row?;
        found.push(MemberRef {
            id: SymbolId::new(id_from(id)?),
            name: SymbolName::new(name)?,
            kind: label_from(&kind)?,
        });
    }
    Ok(found)
}

fn metrics(conn: &Connection, snapshot: i64, symbol: SymbolId) -> StorageResult<Vec<Metric>> {
    let mut statement = conn.prepare_cached(sql::METRICS_OF)?;
    let rows = statement.query_map(params![snapshot, column_int(symbol.get())?], |row| {
        let cols = Cols::new(row);
        Ok((cols.take::<String>()?, cols.take::<f64>()?))
    })?;
    let mut found = Vec::new();
    for row in rows {
        let (kind, value) = row?;
        found.push(Metric {
            symbol,
            kind: label_from(&kind)?,
            value: MetricValue::new(value)?,
        });
    }
    Ok(found)
}

fn file_language(conn: &Connection, snapshot: i64, file: FileId) -> StorageResult<LanguageId> {
    let language: String = conn
        .prepare_cached(sql::FILE_LANGUAGE)?
        .query_row(params![snapshot, column_int(file.get())?], |row| row.get(0))?;
    Ok(LanguageId::new(language)?)
}

fn detail(
    conn: &Connection,
    snapshot: i64,
    key: &SymbolKey,
) -> StorageResult<Option<SymbolDetail>> {
    let Some((symbol, path)) = find_symbol(conn, snapshot, key)? else {
        return Ok(None);
    };
    let same_name: i64 = conn
        .prepare_cached(sql::SYMBOL_SAME_NAME_COUNT)?
        .query_row(
            params![
                snapshot,
                symbol.qualified_name.as_str(),
                column_int(symbol.id.get())?
            ],
            |row| row.get(0),
        )?;
    Ok(Some(SymbolDetail {
        members: members(conn, snapshot, symbol.id)?,
        metrics: metrics(conn, snapshot, symbol.id)?,
        same_name: small_from(same_name)?,
        language: file_language(conn, snapshot, symbol.file)?,
        symbol,
        path,
    }))
}

/// Like `detail`, without the member list and the same-name count: neither is needed by the
/// explorer, and the count scans every symbol of the snapshot that has the name.
fn card(conn: &Connection, snapshot: i64, key: &SymbolKey) -> StorageResult<Option<SymbolDetail>> {
    let Some((symbol, path)) = find_symbol(conn, snapshot, key)? else {
        return Ok(None);
    };
    Ok(Some(SymbolDetail {
        members: Vec::new(),
        metrics: metrics(conn, snapshot, symbol.id)?,
        same_name: 0,
        language: file_language(conn, snapshot, symbol.file)?,
        symbol,
        path,
    }))
}

impl ProjectDb {
    /// One symbol with its members and metrics, `None` if the snapshot has no such symbol.
    ///
    /// # Errors
    /// A coded `STO` failure.
    pub fn symbol_detail(
        &self,
        snapshot: SnapshotId,
        key: &SymbolKey,
    ) -> Result<Option<SymbolDetail>, CodedError> {
        self.read(|conn| detail(conn, column_int(snapshot.get())?, key))
            .map_err(CodedError::from)
    }
}

/// The places in the lines of a file where a symbol is named.
fn code_spans(
    conn: &Connection,
    snapshot: i64,
    path: &RelativePath,
    (first, last): (u32, u32),
) -> StorageResult<Vec<CodeSpan>> {
    let mut prepared = conn.prepare_cached(sql::SPANS_IN_LINES)?;
    let rows = prepared.query_map(params![snapshot, path.as_str(), first, last], |row| {
        let cols = Cols::new(row);
        Ok((cols.take::<i64>()?, SpanColumns::read(&cols)?))
    })?;
    let mut spans = Vec::new();
    for row in rows {
        let (to, columns) = row?;
        spans.push(CodeSpan {
            to: SymbolId::new(id_from(to)?),
            span: columns.span()?,
        });
    }
    Ok(spans)
}

/// Whether the snapshot holds the file: only a file that the scan read is one.
fn file_in_snapshot(conn: &Connection, snapshot: i64, path: &RelativePath) -> StorageResult<bool> {
    let found = conn
        .prepare_cached(sql::FILE_EXISTS)?
        .query_row(params![snapshot, path.as_str()], |_| Ok(()))
        .optional()?;
    Ok(found.is_some())
}

/// The paths of the files of one language in a snapshot.
fn language_files(
    conn: &Connection,
    snapshot: SnapshotId,
    language: &LanguageId,
) -> StorageResult<BTreeSet<String>> {
    let paths = conn
        .prepare_cached(sql::LANGUAGE_FILES)?
        .query_map(
            params![column_int(snapshot.get())?, language.as_str()],
            |row| row.get(0),
        )?
        .collect::<Result<BTreeSet<String>, _>>()?;
    Ok(paths)
}

/// The hash of the content of a file of a snapshot, `None` if the snapshot has no such file.
fn file_hash(
    conn: &Connection,
    snapshot: i64,
    path: &RelativePath,
) -> StorageResult<Option<ContentHash>> {
    let hash: Option<String> = conn
        .prepare_cached(sql::FILE_HASH)?
        .query_row(params![snapshot, path.as_str()], |row| row.get(0))
        .optional()?;
    hash.map(|text| ContentHash::new(text).map_err(StorageError::from))
        .transpose()
}

impl CodeIndex for ProjectDb {
    // codeskimr: allow CHK-102 forwards one port method to its read on the project file, as its neighbours do
    fn symbols_named(
        &self,
        snapshot: SnapshotId,
        name: &QualifiedName,
        limit: u32,
    ) -> Result<Vec<(Symbol, RelativePath)>, CodedError> {
        self.read(|conn| symbols_named(conn, column_int(snapshot.get())?, name, limit))
            .map_err(CodedError::from)
    }

    // codeskimr: allow CHK-102 forwards one port method to its read on the project file, as its neighbours do
    fn files_ending_with(
        &self,
        snapshot: SnapshotId,
        tail: &str,
        ignore_case: bool,
        limit: u32,
    ) -> Result<Vec<RelativePath>, CodedError> {
        self.read(|conn| {
            files_ending_with(conn, column_int(snapshot.get())?, tail, ignore_case, limit)
        })
        .map_err(CodedError::from)
    }

    // codeskimr: allow CHK-102 forwards one port method to its read on the project file, as its neighbours do
    fn file_symbols(
        &self,
        snapshot: SnapshotId,
        path: &RelativePath,
    ) -> Result<Vec<Symbol>, CodedError> {
        self.read(|conn| file_symbols(conn, column_int(snapshot.get())?, path))
            .map_err(CodedError::from)
    }

    // codeskimr: allow CHK-102 forwards one port method to its read on the project file, as its neighbours do
    fn file_hash(
        &self,
        snapshot: SnapshotId,
        path: &RelativePath,
    ) -> Result<Option<ContentHash>, CodedError> {
        self.read(|conn| file_hash(conn, column_int(snapshot.get())?, path))
            .map_err(CodedError::from)
    }

    fn file_in_snapshot(
        &self,
        snapshot: SnapshotId,
        path: &RelativePath,
    ) -> Result<bool, CodedError> {
        self.read(|conn| file_in_snapshot(conn, column_int(snapshot.get())?, path))
            .map_err(CodedError::from)
    }

    fn language_files(
        &self,
        snapshot: SnapshotId,
        language: &LanguageId,
    ) -> Result<BTreeSet<String>, CodedError> {
        self.read(|conn| language_files(conn, snapshot, language))
            .map_err(CodedError::from)
    }

    fn search_files(
        &self,
        snapshot: SnapshotId,
        query: &str,
        limit: u32,
    ) -> Result<Vec<FileHit>, CodedError> {
        Self::search_files(self, snapshot, query, limit)
    }

    fn code_spans(
        &self,
        snapshot: SnapshotId,
        path: &RelativePath,
        lines: (u32, u32),
    ) -> Result<Vec<CodeSpan>, CodedError> {
        self.read(|conn| code_spans(conn, column_int(snapshot.get())?, path, lines))
            .map_err(CodedError::from)
    }

    fn latest_snapshot(&self, project: ProjectId) -> Result<Option<Snapshot>, CodedError> {
        Self::latest_snapshot(self, project)
    }

    fn scan_history(&self, project: ProjectId) -> Result<Vec<ScanEntry>, CodedError> {
        Self::scan_history(self, project)
    }

    fn snapshot_languages(&self, snapshot: SnapshotId) -> Result<Vec<LanguageShare>, CodedError> {
        Self::snapshot_languages(self, snapshot)
    }

    // codeskimr: allow CHK-102 hands the port call to the search of the store
    fn search(
        &self,
        snapshot: SnapshotId,
        query: &str,
        limit: u32,
    ) -> Result<Vec<SearchHit>, CodedError> {
        Self::search(self, snapshot, query, limit)
    }

    fn symbol(
        &self,
        snapshot: SnapshotId,
        key: &SymbolKey,
    ) -> Result<Option<SymbolDetail>, CodedError> {
        self.symbol_detail(snapshot, key)
    }

    fn symbols_by_name(
        &self,
        snapshot: SnapshotId,
        names: &[QualifiedName],
    ) -> Result<HashMap<String, (SymbolId, SymbolKind)>, CodedError> {
        self.read(|conn| symbols_by_name(conn, column_int(snapshot.get())?, names))
            .map_err(CodedError::from)
    }

    fn symbol_card(
        &self,
        snapshot: SnapshotId,
        id: SymbolId,
    ) -> Result<Option<SymbolDetail>, CodedError> {
        self.read(|conn| card(conn, column_int(snapshot.get())?, &SymbolKey::Id(id)))
            .map_err(CodedError::from)
    }

    fn symbol_start_lines(
        &self,
        snapshot: SnapshotId,
        ids: &[SymbolId],
    ) -> Result<HashMap<SymbolId, u32>, CodedError> {
        self.read(|conn| symbol_start_lines(conn, column_int(snapshot.get())?, ids))
            .map_err(CodedError::from)
    }

    fn layer_edges(&self, snapshot: SnapshotId) -> Result<Vec<LayerEdge>, CodedError> {
        Self::layer_edges(self, snapshot)
    }

    fn crate_uses(&self, snapshot: SnapshotId) -> Result<Vec<CrateUses>, CodedError> {
        Self::crate_uses(self, snapshot)
    }

    fn probable_layer_edges(
        &self,
        snapshot: SnapshotId,
        layers: &[Layer],
    ) -> Result<Vec<ProbableEdge>, CodedError> {
        Self::probable_layer_edges(self, snapshot, layers)
    }

    fn layer_breakers(
        &self,
        snapshot: SnapshotId,
        pairs: &[(LayerName, LayerName)],
        candidates: &[SymbolId],
    ) -> Result<Vec<SymbolId>, CodedError> {
        Self::layer_breakers(self, snapshot, pairs, candidates)
    }

    fn namespace_graph(&self, snapshot: SnapshotId) -> Result<NamespaceGraph, CodedError> {
        Self::namespace_graph(self, snapshot)
    }

    fn namespace_files(
        &self,
        snapshot: SnapshotId,
        names: &[String],
    ) -> Result<Vec<NamespaceFiles>, CodedError> {
        Self::namespace_files(self, snapshot, names)
    }

    fn possible_namespace_graph(&self, snapshot: SnapshotId) -> Result<NamespaceGraph, CodedError> {
        Self::possible_namespace_graph(self, snapshot)
    }

    fn type_focus(
        &self,
        snapshot: SnapshotId,
        symbol: SymbolId,
    ) -> Result<Option<TypeFocus>, CodedError> {
        Self::type_focus(self, snapshot, symbol)
    }
}
