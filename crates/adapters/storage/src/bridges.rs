//! The `BridgeSymbols` port: the symbols that the bridge rules of a project ask about.

use codeskimr_application::error::CodedError;
use codeskimr_application::ports::{BridgeSymbols, StoredSymbol};
use codeskimr_domain::{SnapshotId, SymbolId};
use rusqlite::{Connection, params};

use crate::codec::{Cols, column_int, id_from};
use crate::error::StorageResult;
use crate::sql;
use crate::store::ProjectDb;

/// Reads the rows of `BRIDGE_SYMBOLS`; a symbol whose file row is missing has no language or path
/// and is left out, since no rule can match it.
fn bridge_symbols(conn: &Connection, snapshot: SnapshotId) -> StorageResult<Vec<StoredSymbol>> {
    let mut statement = conn.prepare_cached(sql::BRIDGE_SYMBOLS)?;
    let rows = statement.query_map(params![column_int(snapshot.get())?], |row| {
        let cols = Cols::new(row);
        let id: i64 = cols.take()?;
        let language: Option<String> = cols.take()?;
        let path: Option<String> = cols.take()?;
        let qualified_name: String = cols.take()?;
        Ok((id, language, path, qualified_name))
    })?;
    let mut found = Vec::new();
    for row in rows {
        let (id, language, path, qualified_name) = row?;
        if let (Some(language), Some(path)) = (language, path) {
            found.push(StoredSymbol {
                id: SymbolId::new(id_from(id)?),
                language,
                path,
                qualified_name,
            });
        }
    }
    Ok(found)
}

impl BridgeSymbols for ProjectDb {
    fn bridge_symbols(&self, snapshot: SnapshotId) -> Result<Vec<StoredSymbol>, CodedError> {
        self.read_apart(|conn| bridge_symbols(conn, snapshot))
            .map_err(CodedError::from)
    }
}
