//! The symbols that carry a dependency between two layers (ADR 0291, reason `layer_break`).

use std::collections::BTreeSet;

use codeskimr_application::error::CodedError;
use codeskimr_domain::{
    Confidence, Layer, LayerName, ProjectId, ReferenceKind, SnapshotId, SymbolId,
};
use rusqlite::{Connection, params};

use crate::codec::{column_int, id_from};
use crate::error::StorageResult;
use crate::projects::load_layers;
use crate::read_models::layer_of_symbols;
use crate::sql;
use crate::store::ProjectDb;

/// The position of the layer called `name`, `None` if the project has no such layer any more.
fn position(layers: &[Layer], name: &LayerName) -> Option<usize> {
    layers.iter().position(|layer| layer.name == *name)
}

/// The symbols with a certain reference (not of kind `test`) from the first layer of a pair into
/// the second one. The layers are those of the project now, the owner of a symbol is found as
/// when the layer graph is built, so the pairs of `layer_edges` and these symbols agree.
fn breakers(
    conn: &Connection,
    snapshot: i64,
    pairs: &[(LayerName, LayerName)],
) -> StorageResult<BTreeSet<u64>> {
    let project: i64 =
        conn.query_row(sql::SNAPSHOT_PROJECT, params![snapshot], |row| row.get(0))?;
    let layers = load_layers(conn, ProjectId::new(id_from(project)?))?;
    let wanted: BTreeSet<(usize, usize)> = pairs
        .iter()
        .filter_map(|(from, to)| Some((position(&layers, from)?, position(&layers, to)?)))
        .collect();
    let mut found = BTreeSet::new();
    if wanted.is_empty() {
        return Ok(found);
    }
    let owners = layer_of_symbols(conn, snapshot, &layers)?;
    let mut statement = conn.prepare_cached(sql::REFERENCE_ENDS)?;
    let bind = params![
        snapshot,
        ReferenceKind::Test.label(),
        Confidence::Certain.label()
    ];
    let mut rows = statement.query(bind)?;
    while let Some(row) = rows.next()? {
        let (from, to): (i64, i64) = (row.get(0)?, row.get(1)?);
        let (from, to) = (id_from(from)?, id_from(to)?);
        if let (Some(&source), Some(&target)) = (owners.get(&from), owners.get(&to))
            && wanted.contains(&(source, target))
        {
            found.insert(from);
        }
    }
    Ok(found)
}

impl ProjectDb {
    /// The symbols that refer from the first layer of a pair into the second one, for the pairs
    /// that the dependency map of the snapshot names.
    ///
    /// # Errors
    /// A coded `STO` failure.
    pub fn layer_breakers(
        &self,
        snapshot: SnapshotId,
        pairs: &[(LayerName, LayerName)],
    ) -> Result<Vec<SymbolId>, CodedError> {
        self.read(|conn| {
            breakers(conn, column_int(snapshot.get())?, pairs)
                .map(|ids| ids.into_iter().map(SymbolId::new).collect())
        })
        .map_err(CodedError::from)
    }
}
