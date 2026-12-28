//! The `UsageIndex` port and the graph queries, answered from the database (ADR 0089).
//!
//! No index is built when the program starts or when a project is opened: a question reads the
//! references it needs through the indexes of the database, so the first answer comes as fast as
//! the second and the memory stays what the answer needs.

use std::sync::{Arc, PoisonError};

use codeskimr_application::error::CodedError;
use codeskimr_application::ports::{
    DependencyEdge, DependencyPage, DependencyQuery, ImpactPage, SymbolLabel, TypeFocus,
    UsageIndex, UsagePage,
};
use codeskimr_domain::{
    Direction, NamespaceFiles, NamespaceGraph, QualifiedName, ReferenceKind, RelativePath,
    ReverseIndex, SnapshotId, SymbolId, UsageQuery,
};
use rusqlite::{Connection, params};

use crate::answers;
use crate::codec::{Cols, column_int, label_from, small_from};
use crate::consts::{KEPT_WALKS, PRAGMA_DATA_VERSION};
use crate::error::{StorageError, StorageResult};
use crate::possible_graph;
use crate::sql;
use crate::store::{Build, Kept, ProjectDb};

impl ProjectDb {
    /// The `data_version` of the database: it changes when another connection commits, never for
    /// the commits of this one.
    pub(crate) fn data_version(&self) -> StorageResult<i64> {
        self.read_latest(data_version)
    }

    /// The `data_version`, or `None` while a write of this store runs. What was built from the
    /// references is not looked up then: the write drops it anyway. A caller that keeps what it
    /// builds takes the `write_count` before it asks here.
    pub(crate) fn version_if_free(&self) -> StorageResult<Option<i64>> {
        self.unless_writing(data_version)
    }

    fn usage_page(
        &self,
        snapshot: SnapshotId,
        query: &UsageQuery,
        limit: u32,
    ) -> StorageResult<UsagePage> {
        let raw = column_int(snapshot.get())?;
        let index = self.walked(snapshot, query)?;
        let (total, entries) =
            self.read_apart(|conn| answers::usages(conn, raw, (&index, query), limit as usize))?;
        Ok(UsagePage { total, entries })
    }

    fn impact_page(
        &self,
        snapshot: SnapshotId,
        symbol: SymbolId,
        depth: u32,
        limit: u32,
    ) -> StorageResult<ImpactPage> {
        let query = UsageQuery {
            symbol,
            direction: Direction::Incoming,
            depth,
            include_tests: true,
        };
        let raw = column_int(snapshot.get())?;
        let index = self.walked(snapshot, &query)?;
        let reach =
            self.read_apart(|conn| answers::impact(conn, raw, (&index, &query), limit as usize))?;
        Ok(ImpactPage {
            total: reach.total,
            symbols: reach.symbols,
            names: reach.names,
            probable_end: reach.probable_end,
        })
    }

    /// The references a walk of `query` touches: those of a kept walk that covers it, or read now
    /// and kept.
    fn walked(&self, snapshot: SnapshotId, query: &UsageQuery) -> StorageResult<Arc<ReverseIndex>> {
        let raw = column_int(snapshot.get())?;
        self.walked_by(snapshot, query, || {
            self.read_apart(|conn| answers::walked_references(conn, raw, query))
        })
    }

    /// [`Self::walked`] with the way the references are read given: a write that comes in while
    /// `read` runs keeps the walk from being kept.
    fn walked_by(
        &self,
        snapshot: SnapshotId,
        query: &UsageQuery,
        read: impl FnOnce() -> StorageResult<ReverseIndex>,
    ) -> StorageResult<Arc<ReverseIndex>> {
        let written = self.write_count();
        let Some(version) = self.version_if_free()? else {
            return read().map(Arc::new);
        };
        if let Some(found) = self.kept_walk(snapshot, version, query) {
            return Ok(found);
        }
        let index = Arc::new(read()?);
        let mut kept = self.walks.lock().unwrap_or_else(PoisonError::into_inner);
        if self.unwritten_since(written) {
            kept.insert(0, (snapshot, version, *query, Arc::clone(&index)));
            kept.truncate(KEPT_WALKS);
        }
        Ok(index)
    }

    /// A kept walk of `snapshot` read at `version` that covers `query`: the same symbol and
    /// direction, at least as many steps, and tests if `query` wants them.
    fn kept_walk(
        &self,
        snapshot: SnapshotId,
        version: i64,
        query: &UsageQuery,
    ) -> Option<Arc<ReverseIndex>> {
        let kept = self.walks.lock().unwrap_or_else(PoisonError::into_inner);
        kept.iter()
            .find(|(id, built_at, held, _)| {
                *id == snapshot
                    && *built_at == version
                    && held.symbol == query.symbol
                    && held.direction == query.direction
                    && held.depth >= query.depth
                    && (held.include_tests || !query.include_tests)
            })
            .map(|(.., index)| Arc::clone(index))
    }
}

/// The columns of `DEPENDENCIES_*`, still raw.
struct EdgeRow {
    id: i64,
    qualified: String,
    kind: String,
    path: String,
    count: i64,
}

// codeskimr: allow CHK-102 maps a row of the dependency query into its columns
fn read_edge(cols: &Cols<'_>) -> rusqlite::Result<EdgeRow> {
    Ok(EdgeRow {
        id: cols.take()?,
        qualified: cols.take()?,
        kind: cols.take()?,
        path: cols.take()?,
        count: cols.take()?,
    })
}

fn dependency_edges(
    conn: &Connection,
    snapshot: i64,
    query: &DependencyQuery,
) -> StorageResult<Vec<DependencyEdge>> {
    let sql = match query.direction {
        Direction::Outgoing => sql::DEPENDENCIES_OUTGOING,
        Direction::Incoming => sql::DEPENDENCIES_INCOMING,
    };
    let mut statement = conn.prepare_cached(sql)?;
    let rows = statement.query_map(
        params![
            snapshot,
            column_int(query.symbol.get())?,
            query.include_tests,
            ReferenceKind::Test.label()
        ],
        |row| read_edge(&Cols::new(row)),
    )?;
    let mut edges = Vec::new();
    for row in rows {
        let row = row?;
        edges.push(DependencyEdge {
            other: SymbolLabel {
                id: SymbolId::new(u64::try_from(row.id).map_err(|_| StorageError::OutOfRange)?),
                qualified_name: QualifiedName::new(row.qualified)?,
                kind: label_from(&row.kind)?,
            },
            path: RelativePath::new(row.path)?,
            count: small_from(row.count)?,
        });
    }
    Ok(edges)
}

impl ProjectDb {
    /// What `build` makes of a snapshot, kept in `kept` as long as no write came in: a second
    /// caller for the same build waits for the first and gets its result. The build reads on a
    /// connection of its own.
    fn built<T: Clone>(
        &self,
        (kept, what): (&Kept<T>, Build),
        snapshot: SnapshotId,
        build: impl FnOnce(&Connection, i64) -> StorageResult<T>,
    ) -> StorageResult<T> {
        let raw = column_int(snapshot.get())?;
        // The count first: a write that drops the kept ones after this line makes the build below
        // not keep what it read, also if it waited at the gate meanwhile.
        let written = self.write_count();
        let Some(version) = self.version_if_free()? else {
            // A write of this store is running and drops what is kept: build without the kept
            // ones instead of waiting for it.
            return self.read_apart(|conn| build(conn, raw));
        };
        if let Some(found) = kept.get(snapshot, version) {
            return Ok(found);
        }
        let gate = self.build_gate(raw, what);
        let _building = gate.lock().unwrap_or_else(PoisonError::into_inner);
        if let Some(found) = kept.get(snapshot, version) {
            return Ok(found);
        }
        let value = self.read_apart(|conn| build(conn, raw))?;
        kept.put((snapshot, version), &value, || {
            self.unwritten_since(written)
        });
        Ok(value)
    }

    /// The namespaces of a snapshot and the references between them. A snapshot that is not
    /// stored has none. The graph is kept for the snapshot; it is small, while reading it takes a
    /// pass over the references of a large project.
    ///
    /// # Errors
    /// A coded `STO` failure.
    pub fn namespace_graph(&self, snapshot: SnapshotId) -> Result<NamespaceGraph, CodedError> {
        self.built((&self.graphs, Build::Graph), snapshot, answers::namespaces)
            .map_err(CodedError::from)
    }

    /// The files that hold symbols of the namespaces `names` of a snapshot (issue #2135).
    ///
    /// # Errors
    /// A coded `STO` failure.
    pub fn namespace_files(
        &self,
        snapshot: SnapshotId,
        names: &[String],
    ) -> Result<Vec<NamespaceFiles>, CodedError> {
        let graph = self.namespace_graph(snapshot)?;
        self.read(|conn| {
            answers::namespace_files(conn, column_int(snapshot.get())?, (&graph, names))
        })
        .map_err(CodedError::from)
    }

    /// The namespace graph of a snapshot with the dependencies that only probable references
    /// show, besides the certain ones (issue #1844). Kept like [`Self::namespace_graph`].
    ///
    /// # Errors
    /// A coded `STO` failure.
    pub fn possible_namespace_graph(
        &self,
        snapshot: SnapshotId,
    ) -> Result<NamespaceGraph, CodedError> {
        self.built(
            (&self.possible_graphs, Build::PossibleGraph),
            snapshot,
            possible_graph::possible_namespaces,
        )
        .map_err(CodedError::from)
    }

    /// The types around one type of a snapshot; `None` if the symbol is not a type of it. The
    /// owning types of all symbols are built once per snapshot and kept; a click reads the
    /// references that touch the members of the type.
    ///
    /// # Errors
    /// A coded `STO` failure.
    pub fn type_focus(
        &self,
        snapshot: SnapshotId,
        symbol: SymbolId,
    ) -> Result<Option<TypeFocus>, CodedError> {
        let raw = column_int(snapshot.get()).map_err(CodedError::from)?;
        self.built(
            (&self.owners, Build::Owners),
            snapshot,
            answers::type_owners,
        )
        .and_then(|owners| self.read_apart(|conn| answers::type_focus(conn, raw, &owners, symbol)))
        .map_err(CodedError::from)
    }
}

impl UsageIndex for ProjectDb {
    fn usages(
        &self,
        snapshot: SnapshotId,
        query: &UsageQuery,
        limit: u32,
    ) -> Result<UsagePage, CodedError> {
        self.usage_page(snapshot, query, limit)
            .map_err(CodedError::from)
    }

    fn impact(
        &self,
        snapshot: SnapshotId,
        symbol: SymbolId,
        depth: u32,
        limit: u32,
    ) -> Result<ImpactPage, CodedError> {
        self.impact_page(snapshot, symbol, depth, limit)
            .map_err(CodedError::from)
    }

    fn dependencies(
        &self,
        snapshot: SnapshotId,
        query: &DependencyQuery,
        limit: u32,
    ) -> Result<DependencyPage, CodedError> {
        let raw = column_int(snapshot.get()).map_err(CodedError::from)?;
        let mut edges = self
            .read_apart(|conn| dependency_edges(conn, raw, query))
            .map_err(CodedError::from)?;
        let total = edges.len();
        edges.truncate(limit as usize);
        Ok(DependencyPage { total, edges })
    }

    fn containers_at(
        &self,
        snapshot: SnapshotId,
        lines: &[(RelativePath, u32)],
    ) -> Result<Vec<Option<SymbolLabel>>, CodedError> {
        let raw = column_int(snapshot.get()).map_err(CodedError::from)?;
        self.read_apart(|conn| answers::containers_at(conn, raw, lines))
            .map_err(CodedError::from)
    }
}

/// The `data_version` of the database: it changes when another connection commits, never for the
/// commits of this one.
fn data_version(conn: &Connection) -> StorageResult<i64> {
    Ok(conn.pragma_query_value(None, PRAGMA_DATA_VERSION, |row| row.get(0))?)
}

#[cfg(test)]
mod tests {
    use std::cell::Cell;
    use std::num::NonZeroU32;

    use codeskimr_domain::{Direction, ReverseIndex, SnapshotId, SymbolId, TypeOwners, UsageQuery};

    use std::sync::Arc;

    use super::{Build, Kept, NamespaceGraph, ProjectDb};

    const SNAPSHOT: u64 = 7;
    const RETENTION: u32 = 3;
    /// Far longer than the build needs to arrive at the gate.
    const AT_THE_GATE: std::time::Duration = std::time::Duration::from_secs(10);
    const GATE_HOLDERS: usize = 3;

    /// Which build, and where its result is kept.
    type Kind<T> = (Build, fn(&ProjectDb) -> &Kept<T>);

    /// Asks for what `what` builds twice, kept in `pick(store)`; `write_meanwhile` says whether a
    /// write comes in during the build. Returns how often it was built.
    fn builds_of_two_asks<T: Clone>(
        (what, pick): Kind<T>,
        value: &T,
        write_meanwhile: bool,
    ) -> u32 {
        let store = ProjectDb::open_in_memory(NonZeroU32::new(RETENTION).unwrap()).unwrap();
        let builds = Cell::new(0);
        for _ in 0..2 {
            store
                .built((pick(&store), what), SnapshotId::new(SNAPSHOT), |_, _| {
                    builds.set(builds.get() + 1);
                    if write_meanwhile {
                        store.forget_builds();
                    }
                    Ok(value.clone())
                })
                .unwrap();
        }
        builds.get()
    }

    fn graph_builds(write_meanwhile: bool) -> u32 {
        let kind: Kind<NamespaceGraph> = (Build::Graph, |store| &store.graphs);
        builds_of_two_asks(kind, &NamespaceGraph::default(), write_meanwhile)
    }

    fn owner_builds(write_meanwhile: bool) -> u32 {
        let kind: Kind<Arc<TypeOwners>> = (Build::Owners, |store| &store.owners);
        builds_of_two_asks(kind, &Arc::new(TypeOwners::default()), write_meanwhile)
    }

    /// Asks for the walk of one query twice; returns how often the references were read.
    fn walk_reads_of_two_asks(write_meanwhile: bool) -> u32 {
        let store = ProjectDb::open_in_memory(NonZeroU32::new(RETENTION).unwrap()).unwrap();
        let reads = Cell::new(0);
        let query = UsageQuery {
            symbol: SymbolId::new(1),
            direction: Direction::Incoming,
            depth: 2,
            include_tests: true,
        };
        for _ in 0..2 {
            store
                .walked_by(SnapshotId::new(SNAPSHOT), &query, || {
                    reads.set(reads.get() + 1);
                    if write_meanwhile {
                        store.forget_builds();
                    }
                    Ok(ReverseIndex::default())
                })
                .unwrap();
        }
        reads.get()
    }

    #[test]
    fn the_owning_types_are_kept_unless_a_write_came_in_during_their_build() {
        assert_eq!(owner_builds(false), 1);
        assert_eq!(owner_builds(true), 2);
    }

    #[test]
    fn a_walk_is_kept_unless_a_write_came_in_while_its_references_were_read() {
        assert_eq!(walk_reads_of_two_asks(false), 1);
        assert_eq!(walk_reads_of_two_asks(true), 2);
    }

    #[test]
    fn what_was_built_is_kept_when_no_write_came_in_meanwhile() {
        assert_eq!(graph_builds(false), 1);
    }

    #[test]
    fn what_was_built_during_a_write_is_not_kept() {
        assert_eq!(graph_builds(true), 2);
    }

    /// A build that waits at the gate while a write drops the kept ones reads next to that write
    /// and may see the state before it: it must not keep that.
    #[test]
    fn what_waited_at_the_gate_during_a_write_is_not_kept() {
        let store = ProjectDb::open_in_memory(NonZeroU32::new(RETENTION).unwrap()).unwrap();
        let snapshot = SnapshotId::new(SNAPSHOT);
        let gate = store.build_gate(i64::try_from(SNAPSHOT).unwrap(), Build::Graph);
        std::thread::scope(|scope| {
            let held = gate.lock().unwrap();
            let build = scope.spawn(|| {
                let graphs = (&store.graphs, Build::Graph);
                store.built(graphs, snapshot, |_, _| Ok(NamespaceGraph::default()))
            });
            // The map, this test and the build hold the gate once the build has taken its count.
            let arrived = std::time::Instant::now() + AT_THE_GATE;
            while std::sync::Arc::strong_count(&gate) < GATE_HOLDERS {
                assert!(std::time::Instant::now() < arrived, "the build never came");
                std::thread::yield_now();
            }
            store.forget_builds();
            drop(held);
            build.join().unwrap().unwrap();
        });
        let version = store.data_version().unwrap();
        assert!(store.graphs.get(snapshot, version).is_none());
    }
}
