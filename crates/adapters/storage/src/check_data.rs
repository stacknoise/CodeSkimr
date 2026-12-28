//! The check data of the files, kept per path and content (ADR 0303).

use std::collections::HashMap;

use codeskimr_application::conventions::{CheckDataStore, DataRow, FileCheckData, HashedFile};
use codeskimr_application::error::CodedError;
use codeskimr_domain::{ProjectId, RelativePath};
use rusqlite::{OptionalExtension, params};

use crate::sql;
use crate::store::ProjectDb;

impl CheckDataStore for ProjectDb {
    fn load_check_data(
        &self,
        _project: ProjectId,
        key: &str,
        files: &[HashedFile],
    ) -> Result<HashMap<RelativePath, FileCheckData>, CodedError> {
        self.read(|conn| {
            let mut select = conn.prepare_cached(sql::CHECK_DATA_SELECT)?;
            let mut found = HashMap::new();
            for (path, hash) in files {
                let block: Option<Vec<u8>> = select
                    .query_row(params![path.as_str(), hash.as_str(), key], |row| row.get(0))
                    .optional()?;
                if let Some(data) = block.as_deref().and_then(FileCheckData::decode) {
                    found.insert(path.clone(), data);
                }
            }
            Ok(found)
        })
        .map_err(CodedError::from)
    }

    fn save_check_data(
        &self,
        _project: ProjectId,
        key: &str,
        rows: &[DataRow],
    ) -> Result<(), CodedError> {
        self.write(|tx| {
            let mut upsert = tx.prepare_cached(sql::CHECK_DATA_UPSERT)?;
            for (path, hash, data) in rows {
                upsert.execute(params![path.as_str(), hash.as_str(), key, data.encode()])?;
            }
            Ok(())
        })
        .map_err(CodedError::from)
    }

    fn sweep_check_data(&self, _project: ProjectId, key: &str) -> Result<u64, CodedError> {
        self.write(|tx| {
            let deleted = tx
                .prepare_cached(sql::CHECK_DATA_SWEEP)?
                .execute(params![key])?;
            Ok(u64::try_from(deleted).unwrap_or(u64::MAX))
        })
        .map_err(CodedError::from)
    }
}
