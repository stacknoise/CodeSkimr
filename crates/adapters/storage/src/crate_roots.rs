//! The root modules of the packages of a workspace and the imports that point to them (ADR 0136).

use codeskimr_application::error::CodedError;
use codeskimr_application::ports::CrateRoot;
use codeskimr_domain::{CrateUses, ReferenceKind, SnapshotId};
use rusqlite::{Connection, params};

use crate::codec::{Cols, column_int, small_from};
use crate::error::StorageResult;
use crate::sql;
use crate::store::ProjectDb;

/// Replaces the roots that `snapshot` has with `roots`.
fn save(conn: &Connection, snapshot: i64, roots: &[CrateRoot]) -> StorageResult<()> {
    conn.execute(sql::CRATE_ROOTS_DELETE, params![snapshot])?;
    let mut insert = conn.prepare_cached(sql::CRATE_ROOT_INSERT)?;
    for root in roots {
        insert.execute(params![snapshot, root.name, column_int(root.module.get())?])?;
    }
    Ok(())
}

fn uses(conn: &Connection, snapshot: i64) -> StorageResult<Vec<CrateUses>> {
    let mut statement = conn.prepare_cached(sql::CRATE_USES)?;
    let rows = statement.query_map(params![snapshot, ReferenceKind::Import.label()], |row| {
        let cols = Cols::new(row);
        Ok((
            cols.take::<String>()?,
            cols.take::<String>()?,
            cols.take::<i64>()?,
        ))
    })?;
    let mut found = Vec::new();
    for row in rows {
        let (name, module, places) = row?;
        found.push(CrateUses {
            name,
            module,
            places: small_from(places)?,
        });
    }
    Ok(found)
}

impl ProjectDb {
    /// Records the root modules of the packages of `snapshot`.
    ///
    /// # Errors
    /// A coded `STO` failure.
    pub fn save_crate_roots(
        &self,
        snapshot: SnapshotId,
        roots: &[CrateRoot],
    ) -> Result<(), CodedError> {
        self.write(|tx| save(tx, column_int(snapshot.get())?, roots))
            .map_err(CodedError::from)
    }

    /// The imports that name a package of the workspace and no symbol of it, per package.
    ///
    /// # Errors
    /// A coded `STO` failure.
    pub fn crate_uses(&self, snapshot: SnapshotId) -> Result<Vec<CrateUses>, CodedError> {
        self.read(|conn| uses(conn, column_int(snapshot.get())?))
            .map_err(CodedError::from)
    }
}
