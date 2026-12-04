//! The user's decision about level 2 for a project: the `ConsentStore` port (ADR 0033).

use codeskimr_application::error::CodedError;
use codeskimr_application::ports::{
    ConsentGrant, ConsentRecord, ConsentStore, ContainerChoice, ContainerGrant, EngineKind,
};
use codeskimr_domain::ProjectId;
use rusqlite::{OptionalExtension, params};

use crate::codec::column_int;
use crate::consts::{CONTAINER_ENGINE_DOCKER, CONTAINER_ENGINE_PODMAN};
use crate::error::StorageError;
use crate::sql;
use crate::store::ProjectDb;

impl ConsentStore for ProjectDb {
    fn consent(&self, project: ProjectId) -> Result<ConsentRecord, CodedError> {
        self.read(|conn| {
            let row: Option<(bool, bool)> = conn
                .query_row(
                    sql::CONSENT_BY_PROJECT,
                    params![column_int(project.get())?],
                    |row| Ok((row.get(0)?, row.get(1)?)),
                )
                .optional()?;
            Ok(
                row.map_or_else(ConsentRecord::default, |(enabled, confirmed)| {
                    ConsentRecord { enabled, confirmed }
                }),
            )
        })
        .map_err(CodedError::from)
    }

    fn store_consent(&self, grant: &ConsentGrant) -> Result<(), CodedError> {
        let (project, record) = (grant.project(), grant.record());
        self.write(|tx| {
            let written = tx.execute(
                sql::CONSENT_UPSERT,
                params![column_int(project.get())?, record.enabled, record.confirmed],
            )?;
            // Nothing is written for a project that does not exist, and that is not a success.
            if written == 0 {
                return Err(StorageError::ProjectNotFound);
            }
            Ok(())
        })
        .map_err(CodedError::from)
    }

    fn container_choice(&self, project: ProjectId) -> Result<ContainerChoice, CodedError> {
        self.read(|conn| {
            let row: Option<(String, bool)> = conn
                .query_row(
                    sql::CONTAINER_BY_PROJECT,
                    params![column_int(project.get())?],
                    |row| Ok((row.get(0)?, row.get(1)?)),
                )
                .optional()?;
            // An engine name this program does not know counts as no choice: no container run.
            Ok(row
                .and_then(|(engine, root_release)| {
                    engine_of(&engine).map(|engine| ContainerChoice {
                        engine: Some(engine),
                        root_release,
                    })
                })
                .unwrap_or_default())
        })
        .map_err(CodedError::from)
    }

    fn store_container(&self, grant: &ContainerGrant) -> Result<(), CodedError> {
        let (project, choice) = (grant.project(), grant.choice());
        self.write(|tx| {
            let id = column_int(project.get())?;
            let written = match choice.engine {
                Some(engine) => tx.execute(
                    sql::CONTAINER_UPSERT,
                    params![id, name_of(engine), choice.root_release],
                )?,
                None => forget_container(tx, id)?,
            };
            if written == 0 {
                return Err(StorageError::ProjectNotFound);
            }
            Ok(())
        })
        .map_err(CodedError::from)
    }
}

/// Removes the choice of a project. Forgetting a choice that is not there is no failure, but the
/// project must exist: the answer is 1 for a project that exists, 0 otherwise.
fn forget_container(tx: &rusqlite::Transaction<'_>, id: i64) -> Result<usize, StorageError> {
    tx.execute(sql::CONTAINER_DELETE, params![id])?;
    let count: i64 = tx.query_row(sql::PROJECT_EXISTS, params![id], |row| row.get(0))?;
    Ok(usize::from(count != i64::default()))
}

const fn name_of(engine: EngineKind) -> &'static str {
    match engine {
        EngineKind::Docker => CONTAINER_ENGINE_DOCKER,
        EngineKind::Podman => CONTAINER_ENGINE_PODMAN,
    }
}

fn engine_of(name: &str) -> Option<EngineKind> {
    match name {
        CONTAINER_ENGINE_DOCKER => Some(EngineKind::Docker),
        CONTAINER_ENGINE_PODMAN => Some(EngineKind::Podman),
        _ => None,
    }
}
