//! The dependencies between layers that only `probable` references show (issue #1061).

use std::collections::{BTreeMap, BTreeSet};

use codeskimr_application::error::CodedError;
use codeskimr_domain::{Confidence, Layer, ProbableEdge, ReferenceKind, SnapshotId};
use rusqlite::{Connection, params};

use crate::codec::{Cols, column_int, id_from};
use crate::consts::{EDGE_STEP, SPAN_COLUMN_COUNT};
use crate::error::StorageResult;
use crate::read_models::layer_of_symbols;
use crate::sql;
use crate::store::ProjectDb;

/// Where a place is and who refers there: the key of the candidates that belong together.
pub(crate) type Place = (i64, [i64; SPAN_COLUMN_COUNT], i64);

/// Collects the layers the candidates of one place lie in, and counts the places per pair.
struct Places {
    owners: BTreeMap<u64, usize>,
    open: Option<(Place, usize, BTreeSet<Option<usize>>)>,
    counts: BTreeMap<(usize, usize), u32>,
}

impl Places {
    fn push(&mut self, place: Place, from: u64, to: u64) {
        let Some(&source) = self.owners.get(&from) else {
            return;
        };
        if self.open.as_ref().is_some_and(|(key, ..)| *key != place) {
            self.settle();
        }
        let target = self.owners.get(&to).copied();
        self.open
            .get_or_insert_with(|| (place, source, BTreeSet::new()))
            .2
            .insert(target);
    }

    /// A place is a dependency on a layer only if no candidate lies in the layer of the caller or
    /// outside every layer: then it may well be no dependency at all (ADR 0148).
    fn settle(&mut self) {
        let Some((_, source, targets)) = self.open.take() else {
            return;
        };
        if targets.contains(&Some(source)) || targets.contains(&None) {
            return;
        }
        for target in targets.into_iter().flatten() {
            let count: &mut u32 = self.counts.entry((source, target)).or_default();
            *count += EDGE_STEP;
        }
    }
}

/// Hands every probable end of the snapshot (not of kind `test`) to `visit`, with its place; the
/// candidates of one place are adjacent.
pub(crate) fn for_each_probable_end(
    conn: &Connection,
    snapshot: i64,
    mut visit: impl FnMut(Place, i64, i64) -> StorageResult<()>,
) -> StorageResult<()> {
    let mut statement = conn.prepare_cached(sql::PROBABLE_ENDS)?;
    let bind = params![
        snapshot,
        ReferenceKind::Test.label(),
        Confidence::Probable.label()
    ];
    let mut rows = statement.query(bind)?;
    while let Some(row) = rows.next()? {
        let cols = Cols::new(row);
        let file: i64 = cols.take()?;
        let span = [cols.take()?, cols.take()?, cols.take()?, cols.take()?];
        let (from, to): (i64, i64) = (cols.take()?, cols.take()?);
        visit((file, span, from), from, to)?;
    }
    Ok(())
}

fn edges(conn: &Connection, snapshot: i64, layers: &[Layer]) -> StorageResult<Vec<ProbableEdge>> {
    let mut places = Places {
        owners: layer_of_symbols(conn, snapshot, layers)?,
        open: None,
        counts: BTreeMap::new(),
    };
    for_each_probable_end(conn, snapshot, |place, from, to| {
        places.push(place, id_from(from)?, id_from(to)?);
        Ok(())
    })?;
    places.settle();
    let mut found = Vec::new();
    for ((from, to), count) in places.counts {
        if let (Some(source), Some(target)) = (layers.get(from), layers.get(to)) {
            found.push(ProbableEdge {
                from: source.name.clone(),
                to: target.name.clone(),
                places: count,
            });
        }
    }
    Ok(found)
}

impl ProjectDb {
    /// The dependencies between `layers` that only probable references show, per pair of layers.
    /// The certain ones are in `layer_edges`; a pair may be in both.
    ///
    /// # Errors
    /// A coded `STO` failure.
    pub fn probable_layer_edges(
        &self,
        snapshot: SnapshotId,
        layers: &[Layer],
    ) -> Result<Vec<ProbableEdge>, CodedError> {
        self.read(|conn| edges(conn, column_int(snapshot.get())?, layers))
            .map_err(CodedError::from)
    }
}
