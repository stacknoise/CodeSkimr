//! The command behind the login of a Git project that exists: choosing another stored credential
//! or none (ADR 0264). Only the name of the credential travels; the secret stays in the keystore.

use std::sync::Arc;

use codeskimr_application::access;
use codeskimr_application::error::CodedError;
use codeskimr_application::ports::{ProjectGroups, ScanLocks};
use codeskimr_application::registry::{Command, CommandDescriptor, CommandId, Request};
use codeskimr_domain::{CredentialId, Permission, ProjectId};
use codeskimr_storage::SqliteStore;
use serde::{Deserialize, Serialize};

use super::consts::{PROJECTS_SET_CREDENTIAL, SET_CREDENTIAL_DESCRIPTION, SET_CREDENTIAL_TITLE};
use super::credentials::usable;

/// The input of `projects.set_credential`.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct SetCredentialInput {
    /// Id of the project.
    pub project: u64,
    /// Name of a stored credential; absent, `null` or empty means no login.
    #[serde(default)]
    pub credential: Option<String>,
}

/// What `projects.set_credential` reports back.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct CredentialSet {
    /// Id of the project.
    pub project: u64,
    /// The credential it has now; `None` for no login.
    pub credential: Option<String>,
}

/// Gives a Git project another login, or none.
pub struct SetProjectCredential {
    pub(super) store: Arc<SqliteStore>,
    pub(super) locks: Arc<dyn ScanLocks>,
}

impl Command for SetProjectCredential {
    type Input = SetCredentialInput;
    type Output = CredentialSet;

    const DESCRIPTOR: CommandDescriptor = CommandDescriptor {
        id: CommandId::new(PROJECTS_SET_CREDENTIAL),
        title_key: SET_CREDENTIAL_TITLE,
        description_key: SET_CREDENTIAL_DESCRIPTION,
        shortcut: None,
        read_only: false,
        permission: Permission::RegisterProject,
    };

    /// # Errors
    /// `AUTH-401` without the right to register projects, `API-101` for the name of the
    /// installation token or an invalid name, `PRJ-201` for an unknown project, `PRJ-101` for a
    /// folder project, `PRJ-110` for a sub project (it uses the login of its main project),
    /// `PRJ-302` while a scan of the project or of one of its sub projects runs (the scan writes the
    /// project row back and would undo the change), otherwise the failure of the store.
    fn execute(&self, request: Request<'_, Self>) -> Result<CredentialSet, CodedError> {
        access::require(request.principal, Permission::RegisterProject)?;
        let named = request
            .input
            .credential
            .as_deref()
            .map(str::trim)
            .filter(|name| !name.is_empty());
        let credential: Option<CredentialId> = named.map(usable).transpose()?;
        let id = ProjectId::new(request.input.project);
        // The scan loads the project and writes it back: no scan may run meanwhile (ADR 0264).
        let mut guards = vec![self.locks.try_lock(id)?];
        for (sub, _) in self.store.sub_projects(id)? {
            guards.push(self.locks.try_lock(sub)?);
        }
        self.store.set_credential(id, credential.as_ref())?;
        drop(guards);
        Ok(CredentialSet {
            project: id.get(),
            credential: credential.map(|id| id.to_string()),
        })
    }
}
