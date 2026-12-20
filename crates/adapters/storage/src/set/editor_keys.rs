//! The keys of the paired editors and the state of the pairing, in the catalog (ADR 0261).
//!
//! The catalog keeps the BLAKE3 digest of a key and never the key. Every read goes to the table,
//! nothing is cached, so a revoked key stops working with the next request.

use codeskimr_application::error::CodedError;
use codeskimr_application::ports::{
    EditorKeyDigest, EditorKeyId, EditorKeyInfo, EditorKeyStore, EditorKind, LiveEditorKey,
    NewEditorKey, PairingState,
};
use codeskimr_codes::ErrorCode;
use codeskimr_domain::Timestamp;
use rusqlite::{OptionalExtension, params};

use super::SqliteStore;
use super::consts::{
    EDITOR_KEY_INSERT, EDITOR_KEY_LIST, EDITOR_KEY_LIVE, EDITOR_KEY_REVOKE, EDITOR_KEY_TOUCH,
    EDITOR_PAIRING_GET, EDITOR_PAIRING_SET,
};
use super::registry::Registry;
use crate::codec::{Cols, column_int, id_from, small_from};
use crate::error::{StorageError, StorageResult};

/// The digest a column holds; a column of another length is damaged data.
fn digest_of(bytes: &[u8]) -> StorageResult<EditorKeyDigest> {
    bytes.try_into().map_err(|_| StorageError::OutOfRange)
}

/// The kind a column holds.
fn kind_of(label: &str) -> StorageResult<EditorKind> {
    EditorKind::from_label(label).ok_or(StorageError::OutOfRange)
}

/// One row of the list of keys, as the catalog holds it.
struct KeyRow {
    id: i64,
    name: String,
    kind: String,
    host: String,
    created: i64,
    last_used: Option<i64>,
}

impl Registry {
    /// Stores a key if fewer than `max_live` keys are valid.
    pub(crate) fn editor_key_add(
        &self,
        key: &NewEditorKey,
        max_live: u32,
    ) -> StorageResult<EditorKeyId> {
        let conn = self.conn();
        let written = conn.execute(
            EDITOR_KEY_INSERT,
            params![
                key.digest.as_slice(),
                key.name,
                key.kind.label(),
                key.host,
                key.created.0,
                i64::from(max_live)
            ],
        )?;
        if written == 0 {
            return Err(StorageError::EditorRule(ErrorCode::TooManyEditorKeys));
        }
        Ok(EditorKeyId(id_from(conn.last_insert_rowid())?))
    }

    /// The valid keys with their digests.
    pub(crate) fn editor_keys_live(&self) -> StorageResult<Vec<LiveEditorKey>> {
        let conn = self.conn();
        let mut statement = conn.prepare_cached(EDITOR_KEY_LIVE)?;
        let rows = statement.query_map([], |row| {
            Ok((row.get::<_, i64>(0)?, row.get::<_, Vec<u8>>(1)?))
        })?;
        let mut keys = Vec::new();
        for row in rows {
            let (id, digest) = row?;
            keys.push(LiveEditorKey {
                id: EditorKeyId(id_from(id)?),
                digest: digest_of(&digest)?,
            });
        }
        Ok(keys)
    }

    /// Notes a use, unless one was noted within `min_gap` seconds.
    pub(crate) fn editor_key_touch(
        &self,
        id: EditorKeyId,
        now: Timestamp,
        min_gap: i64,
    ) -> StorageResult<()> {
        self.conn().execute(
            EDITOR_KEY_TOUCH,
            params![now.0, column_int(id.0)?, now.0.saturating_sub(min_gap)],
        )?;
        Ok(())
    }

    /// The valid keys for the list.
    pub(crate) fn editor_keys_list(&self) -> StorageResult<Vec<EditorKeyInfo>> {
        let conn = self.conn();
        let mut statement = conn.prepare_cached(EDITOR_KEY_LIST)?;
        let rows = statement.query_map([], |row| {
            let cols = Cols::new(row);
            Ok(KeyRow {
                id: cols.take()?,
                name: cols.take()?,
                kind: cols.take()?,
                host: cols.take()?,
                created: cols.take()?,
                last_used: cols.take()?,
            })
        })?;
        let mut infos = Vec::new();
        for row in rows {
            let KeyRow {
                id,
                name,
                kind,
                host,
                created,
                last_used,
            } = row?;
            infos.push(EditorKeyInfo {
                id: EditorKeyId(id_from(id)?),
                name,
                kind: kind_of(&kind)?,
                host,
                created: Timestamp(created),
                last_used: last_used.map(Timestamp),
            });
        }
        Ok(infos)
    }

    /// Revokes a valid key.
    pub(crate) fn editor_key_revoke(&self, id: EditorKeyId, now: Timestamp) -> StorageResult<()> {
        let revoked = self
            .conn()
            .execute(EDITOR_KEY_REVOKE, params![now.0, column_int(id.0)?])?;
        if revoked == 0 {
            return Err(StorageError::EditorRule(ErrorCode::EditorNotFound));
        }
        Ok(())
    }

    /// What the pairing remembers.
    pub(crate) fn editor_pairing_get(&self) -> StorageResult<PairingState> {
        let row: Option<(i64, i64, i64)> = self
            .conn()
            .query_row(EDITOR_PAIRING_GET, [], |row| {
                let cols = Cols::new(row);
                Ok((cols.take()?, cols.take()?, cols.take()?))
            })
            .optional()?;
        row.map_or(Ok(PairingState::quiet()), |(wrong, start, until)| {
            Ok(PairingState {
                wrong_tries: small_from(wrong)?,
                window_start: Timestamp(start),
                paused_until: Timestamp(until),
            })
        })
    }

    /// Remembers the state of the pairing.
    pub(crate) fn editor_pairing_set(&self, state: &PairingState) -> StorageResult<()> {
        self.conn().execute(
            EDITOR_PAIRING_SET,
            params![
                i64::from(state.wrong_tries),
                state.window_start.0,
                state.paused_until.0
            ],
        )?;
        Ok(())
    }
}

impl EditorKeyStore for SqliteStore {
    fn add(&self, key: &NewEditorKey, max_live: u32) -> Result<EditorKeyId, CodedError> {
        self.registry
            .editor_key_add(key, max_live)
            .map_err(CodedError::from)
    }

    fn live_keys(&self) -> Result<Vec<LiveEditorKey>, CodedError> {
        self.registry.editor_keys_live().map_err(CodedError::from)
    }

    fn touch(&self, id: EditorKeyId, now: Timestamp, min_gap: i64) -> Result<(), CodedError> {
        self.registry
            .editor_key_touch(id, now, min_gap)
            .map_err(CodedError::from)
    }

    fn list(&self) -> Result<Vec<EditorKeyInfo>, CodedError> {
        self.registry.editor_keys_list().map_err(CodedError::from)
    }

    fn revoke(&self, id: EditorKeyId, now: Timestamp) -> Result<(), CodedError> {
        self.registry
            .editor_key_revoke(id, now)
            .map_err(CodedError::from)
    }

    fn pairing_state(&self) -> Result<PairingState, CodedError> {
        self.registry.editor_pairing_get().map_err(CodedError::from)
    }

    fn save_pairing_state(&self, state: &PairingState) -> Result<(), CodedError> {
        self.registry
            .editor_pairing_set(state)
            .map_err(CodedError::from)
    }
}
