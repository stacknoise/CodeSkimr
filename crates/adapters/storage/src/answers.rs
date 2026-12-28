//! The answers of the usages, impact, namespace and type queries, read from the database (ADR 0089).
//!
//! Nothing is built ahead of a query. A usages walk reads the references of the symbols it
//! reaches through the indexes on the end of a reference, one statement per step, and walks the
//! few that came back with the `ReverseIndex`. The labels and paths that name the entries of an
//! answer are read for the entries that are shown, not for the whole snapshot.

use std::collections::{BTreeSet, HashMap, HashSet};
use std::sync::Arc;

use codeskimr_application::ports::{
    ImpactedSymbol, SymbolLabel, TypeFocus, TypeNeighbour, UsageEntry,
};
use codeskimr_domain::{
    Direction, FileOf, Impact, NamespaceFiles, NamespaceGraph, QualifiedName, Reached, Reference,
    ReferenceKind, RelativePath, ReverseIndex, SymbolId, SymbolKind, TypeLink, TypeOwners, Usage,
    UsageQuery, Visibility, namespace_graph_with_files,
};
use rusqlite::{Connection, params};

use crate::codec::{Cols, column_int, id_from, id_list, label_from};
use crate::error::{StorageError, StorageResult};
use crate::module_names::{listed_name, names_from_packages};
use crate::references::{certain_ends, load_around};
use crate::sql;

/// A symbol as it is stored: its label, visibility and file.
#[derive(Debug, Clone)]
struct Placed {
    label: SymbolLabel,
    visibility: Option<Visibility>,
    path: RelativePath,
}

/// The columns of `SYMBOL_LABELS_OF`, still raw.
struct LabelRow {
    id: i64,
    qualified: String,
    kind: String,
    visibility: Option<String>,
    path: String,
}

// codeskimr: allow CHK-102 maps a row of the label query into its columns
fn read_label(cols: &Cols<'_>) -> rusqlite::Result<LabelRow> {
    let (id, qualified, kind) = (cols.take()?, cols.take()?, cols.take()?);
    let _parent: Option<i64> = cols.take()?;
    Ok(LabelRow {
        id,
        qualified,
        kind,
        visibility: cols.take()?,
        path: cols.take()?,
    })
}

fn decode_place(row: LabelRow) -> StorageResult<(u64, Placed)> {
    let id = id_from(row.id)?;
    let placed = Placed {
        label: SymbolLabel {
            id: SymbolId::new(id),
            qualified_name: QualifiedName::new(row.qualified)?,
            kind: label_from(&row.kind)?,
        },
        visibility: row.visibility.as_deref().map(label_from).transpose()?,
        path: RelativePath::new(row.path)?,
    };
    Ok((id, placed))
}

/// The symbols of a snapshot named in `ids`, by id; one that the snapshot does not hold is missing.
fn places_of(
    conn: &Connection,
    snapshot: i64,
    ids: &HashSet<u64>,
) -> StorageResult<HashMap<u64, Placed>> {
    if ids.is_empty() {
        return Ok(HashMap::new());
    }
    let list = id_list(ids.iter().copied())?;
    let mut prepared = conn.prepare_cached(sql::SYMBOL_LABELS_OF)?;
    let rows = prepared.query_map(params![snapshot, list], |row| read_label(&Cols::new(row)))?;
    rows.map(|row| decode_place(row?)).collect()
}

/// The innermost symbol that holds each of the lines (path, zero-based line); `None` for a line
/// that no symbol holds, or in a file the snapshot does not know.
pub(crate) fn containers_at(
    conn: &Connection,
    snapshot: i64,
    lines: &[(RelativePath, u32)],
) -> StorageResult<Vec<Option<SymbolLabel>>> {
    let mut prepared = conn.prepare_cached(sql::SYMBOL_AT_LINE)?;
    lines
        .iter()
        .map(|(path, line)| {
            let mut rows = prepared.query_map(params![snapshot, path.as_str(), line], |row| {
                read_label(&Cols::new(row))
            })?;
            rows.next()
                .transpose()?
                .map(|row| decode_place(row).map(|(_, placed)| placed.label))
                .transpose()
        })
        .collect()
}

/// The paths of the files of a snapshot named in `ids`, by id.
fn paths_of(
    conn: &Connection,
    snapshot: i64,
    ids: &HashSet<u64>,
) -> StorageResult<HashMap<u64, RelativePath>> {
    if ids.is_empty() {
        return Ok(HashMap::new());
    }
    let list = id_list(ids.iter().copied())?;
    let mut prepared = conn.prepare_cached(sql::FILE_PATHS_OF)?;
    let rows = prepared.query_map(params![snapshot, list], |row| {
        let cols = Cols::new(row);
        Ok((cols.take::<i64>()?, cols.take::<String>()?))
    })?;
    rows.map(|row| {
        let (id, path) = row?;
        Ok((id_from(id)?, RelativePath::new(path)?))
    })
    .collect()
}

/// The references a walk of `query` can touch, read step by step: the references of the start
/// symbol, then those of the symbols the step reached for the first time, up to the depth. The
/// walk of the `ReverseIndex` over them finds what a walk over the whole snapshot would.
pub(crate) fn walked_references(
    conn: &Connection,
    snapshot: i64,
    query: &UsageQuery,
) -> StorageResult<ReverseIndex> {
    if query.direction == Direction::Incoming && !holds_symbol(conn, snapshot, query.symbol)? {
        return Ok(ReverseIndex::default());
    }
    let mut seen = HashSet::from([query.symbol]);
    let mut frontier = vec![query.symbol];
    let mut all = Vec::new();
    for _ in 0..query.depth {
        if frontier.is_empty() {
            break;
        }
        let found = load_around(conn, snapshot, query.direction, &frontier)?;
        frontier = found
            .iter()
            .filter(|reference| query.include_tests || reference.kind != ReferenceKind::Test)
            .map(|reference| far_end(reference, query.direction))
            .filter(|symbol| seen.insert(*symbol))
            .collect();
        all.extend(found);
    }
    Ok(ReverseIndex::new(all))
}

/// Whether the snapshot holds `symbol`; the references into a symbol of another snapshot do not
/// count.
fn holds_symbol(conn: &Connection, snapshot: i64, symbol: SymbolId) -> StorageResult<bool> {
    let raw = column_int(symbol.get())?;
    let found: i64 = conn
        .prepare_cached(sql::SYMBOL_IN_SNAPSHOT)?
        .query_row(params![snapshot, raw], |row| row.get(0))?;
    Ok(found.is_positive())
}

const fn far_end(reference: &Reference, direction: Direction) -> SymbolId {
    match direction {
        Direction::Incoming => reference.from,
        Direction::Outgoing => reference.to,
    }
}

fn dangling<T>(found: &HashMap<u64, T>, id: u64) -> StorageResult<&T> {
    found.get(&id).ok_or(StorageError::DanglingReference)
}

/// The entries of an answer: both ends and the file of every usage in `shown`.
fn entries(conn: &Connection, snapshot: i64, shown: &[Usage]) -> StorageResult<Vec<UsageEntry>> {
    let symbols: HashSet<u64> = shown
        .iter()
        .flat_map(|usage| [usage.reference.from.get(), usage.reference.to.get()])
        .collect();
    let files: HashSet<u64> = shown
        .iter()
        .map(|usage| usage.reference.file.get())
        .collect();
    let places = places_of(conn, snapshot, &symbols)?;
    let paths = paths_of(conn, snapshot, &files)?;
    shown
        .iter()
        .map(|usage| {
            let reference = usage.reference;
            Ok(UsageEntry {
                depth: usage.depth,
                reference,
                path: dangling(&paths, reference.file.get())?.clone(),
                from: dangling(&places, reference.from.get())?.label.clone(),
                to: dangling(&places, reference.to.get())?.label.clone(),
            })
        })
        .collect()
}

/// The usages of a query: how many there are, and the first `limit` of them as entries.
pub(crate) fn usages(
    conn: &Connection,
    snapshot: i64,
    (index, query): (&ReverseIndex, &UsageQuery),
    limit: usize,
) -> StorageResult<(usize, Vec<UsageEntry>)> {
    let found = index.usages(query);
    let shown = found.get(..limit.min(found.len())).unwrap_or_default();
    Ok((found.len(), entries(conn, snapshot, shown)?))
}

fn impacted(found: &Placed, reached: &Reached) -> ImpactedSymbol {
    ImpactedSymbol {
        label: found.label.clone(),
        depth: reached.depth,
        verified: reached.verified,
        visibility: found.visibility,
        path: found.path.clone(),
    }
}

/// What a change reaches (see [`impact`]).
pub(crate) struct Reach {
    /// How many symbols are reached.
    pub(crate) total: usize,
    /// The first `limit` of them.
    pub(crate) symbols: Vec<ImpactedSymbol>,
    /// The qualified names of all of them, nearest first.
    pub(crate) names: Vec<QualifiedName>,
    /// How many of them the walk did not go on from.
    pub(crate) probable_end: usize,
}

/// The symbols a change reaches: how many there are, the first `limit` of them, the names of all
/// of them, and how many of them the walk did not go on from (ADR 0300).
pub(crate) fn impact(
    conn: &Connection,
    snapshot: i64,
    (index, query): (&ReverseIndex, &UsageQuery),
    limit: usize,
) -> StorageResult<Reach> {
    let Impact {
        reached,
        probable_end,
    } = index.reached_sure(query);
    let ids: HashSet<u64> = reached.iter().map(|found| found.symbol.get()).collect();
    let places = places_of(conn, snapshot, &ids)?;
    let shown = reached.get(..limit.min(reached.len())).unwrap_or_default();
    let symbols = shown
        .iter()
        .map(|found| Ok(impacted(dangling(&places, found.symbol.get())?, found)))
        .collect::<StorageResult<Vec<_>>>()?;
    let names = reached
        .iter()
        .map(|found| {
            Ok(dangling(&places, found.symbol.get())?
                .label
                .qualified_name
                .clone())
        })
        .collect::<StorageResult<Vec<_>>>()?;
    Ok(Reach {
        total: reached.len(),
        symbols,
        names,
        probable_end,
    })
}

/// A symbol with what the namespace graph and the type focus read of it.
pub(crate) struct Named {
    pub(crate) id: SymbolId,
    pub(crate) kind: SymbolKind,
    pub(crate) name: QualifiedName,
    pub(crate) parent: Option<SymbolId>,
    pub(crate) file: u64,
}

/// The symbols of a snapshot by name; a statement reads them in one pass.
pub(crate) fn named_symbols(conn: &Connection, snapshot: i64) -> StorageResult<Vec<Named>> {
    let from_packages = names_from_packages(conn, snapshot)?;
    let mut prepared = conn.prepare_cached(sql::SYMBOL_PARENTS)?;
    let rows = prepared.query_map(params![snapshot], |row| {
        <(
            i64,
            String,
            String,
            Option<i64>,
            i64,
            Option<String>,
            Option<String>,
        )>::try_from(row)
    })?;
    rows.map(|row| {
        let (id, name, kind, parent, file, inner, inner_name) = row?;
        let inner = inner.as_deref().zip(inner_name.as_deref());
        Ok(Named {
            id: SymbolId::new(id_from(id)?),
            kind: label_from(&kind)?,
            name: QualifiedName::new(listed_name(from_packages, name, inner))?,
            parent: parent.map(id_from).transpose()?.map(SymbolId::new),
            file: id_from(file)?,
        })
    })
    .collect()
}

/// The ends (start, target) of the rows of a statement that returns two ids per row.
fn read_ends(
    conn: &Connection,
    statement: &str,
    arguments: impl rusqlite::Params,
) -> StorageResult<Vec<(SymbolId, SymbolId)>> {
    let mut prepared = conn.prepare_cached(statement)?;
    let rows = prepared.query_map(arguments, |row| {
        let cols = Cols::new(row);
        Ok((cols.take::<i64>()?, cols.take::<i64>()?))
    })?;
    rows.map(|row| {
        let (from, to) = row?;
        Ok((SymbolId::new(id_from(from)?), SymbolId::new(id_from(to)?)))
    })
    .collect()
}

/// The namespaces of a snapshot and the references between them. Only certain references count
/// as a dependency of namespaces (issue #464), and references of kind `test` do not, as in the
/// layer graph.
pub(crate) fn namespaces(conn: &Connection, snapshot: i64) -> StorageResult<NamespaceGraph> {
    let symbols = named_symbols(conn, snapshot)?;
    let ends = certain_ends(conn, snapshot)?;
    let files: FileOf = symbols.iter().map(|found| (found.id, found.file)).collect();
    Ok(namespace_graph_with_files(
        symbols
            .iter()
            .map(|found| (found.id, found.kind, &found.name)),
        &files,
        ends,
    ))
}

/// The files that hold symbols of the namespaces `names` of `graph`, one entry for each of them
/// that the graph knows. A symbol that is a namespace or a module does not count, as in the count
/// of files of the graph.
pub(crate) fn namespace_files(
    conn: &Connection,
    snapshot: i64,
    (graph, names): (&NamespaceGraph, &[String]),
) -> StorageResult<Vec<NamespaceFiles>> {
    let mut prepared = conn.prepare_cached(sql::FILE_PATHS)?;
    let paths: HashMap<u64, String> = prepared
        .query_map(params![snapshot], |row| <(i64, String)>::try_from(row))?
        .map(|row| {
            let (id, path) = row?;
            Ok((id_from(id)?, path))
        })
        .collect::<StorageResult<_>>()?;
    let wanted: HashSet<&str> = names.iter().map(String::as_str).collect();
    let owners = graph.owners();
    let mut found: HashMap<usize, BTreeSet<&str>> = HashMap::new();
    for symbol in named_symbols(conn, snapshot)? {
        let counts = !matches!(symbol.kind, SymbolKind::Namespace | SymbolKind::Module);
        let owner = owners
            .owner_of(symbol.name.as_str())
            .and_then(|at| graph.namespaces.get(at).map(|node| (at, node)))
            .filter(|(_, node)| wanted.contains(node.name.as_str()));
        if let (true, Some((at, _)), Some(path)) = (counts, owner, paths.get(&symbol.file)) {
            found.entry(at).or_default().insert(path.as_str());
        }
    }
    Ok(graph
        .namespaces
        .iter()
        .enumerate()
        .filter(|(_, node)| wanted.contains(node.name.as_str()))
        .map(|(at, node)| NamespaceFiles {
            name: node.name.to_string(),
            paths: found
                .remove(&at)
                .map(|files| files.into_iter().map(str::to_owned).collect())
                .unwrap_or_default(),
        })
        .collect())
}

fn neighbours(
    places: &HashMap<u64, Placed>,
    links: &[TypeLink],
) -> StorageResult<Vec<TypeNeighbour>> {
    links
        .iter()
        .map(|link| {
            Ok(TypeNeighbour {
                label: dangling(places, link.symbol.get())?.label.clone(),
                count: link.count,
            })
        })
        .collect()
}

/// The owning type of every symbol of a snapshot, for the type focus.
pub(crate) fn type_owners(conn: &Connection, snapshot: i64) -> StorageResult<Arc<TypeOwners>> {
    let symbols = named_symbols(conn, snapshot)?;
    Ok(Arc::new(TypeOwners::new(symbols.iter().map(|found| {
        (found.id, found.kind, &found.name, found.parent)
    }))))
}

/// The types around `symbol`, or `None` if it is no type of the snapshot. The references read
/// are those that touch a member of the type.
pub(crate) fn type_focus(
    conn: &Connection,
    snapshot: i64,
    owners: &TypeOwners,
    symbol: SymbolId,
) -> StorageResult<Option<TypeFocus>> {
    let Some(members) = owners.members(symbol) else {
        return Ok(None);
    };
    let list = id_list(members.iter().map(|member| member.get()))?;
    let ends = read_ends(conn, sql::REFERENCE_ENDS_TOUCHING, params![snapshot, list])?;
    let Some(found) = owners.neighbours(symbol, ends) else {
        return Ok(None);
    };
    let ids: HashSet<u64> = found
        .users
        .iter()
        .chain(&found.used)
        .map(|link| link.symbol.get())
        .chain([symbol.get()])
        .collect();
    let places = places_of(conn, snapshot, &ids)?;
    Ok(Some(TypeFocus {
        focus: dangling(&places, symbol.get())?.label.clone(),
        users: neighbours(&places, &found.users)?,
        used: neighbours(&places, &found.used)?,
    }))
}
