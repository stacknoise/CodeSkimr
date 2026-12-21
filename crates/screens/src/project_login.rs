//! The command behind the login of a Git project that exists: choosing another stored credential
//! or none (ADR 0264). Only the name of the credential travels; the secret stays in the keystore.

use std::sync::Arc;

use codeskimr_application::access;
use codeskimr_application::error::CodedError;
use codeskimr_application::ports::{ProjectGroups, ProjectLogins, ScanLocks};
use codeskimr_application::registry::{Command, CommandDescriptor, CommandId, Request};
use codeskimr_codes::ErrorCode;
use codeskimr_domain::{CredentialId, Permission, ProjectId};
use serde::{Deserialize, Serialize};

use crate::consts::{
    PROJECTS_SET_CREDENTIAL, PROJECTS_SET_CREDENTIAL_DESCRIPTION, PROJECTS_SET_CREDENTIAL_TITLE,
};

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

/// What the command needs besides the right to run: where the login is stored, the sub projects
/// and the scan locks, and which names the program keeps for itself.
pub struct LoginPorts {
    /// Writes the credential name.
    pub logins: Arc<dyn ProjectLogins>,
    /// Names the sub projects of a main project.
    pub groups: Arc<dyn ProjectGroups>,
    /// The locks that a running scan holds.
    pub locks: Arc<dyn ScanLocks>,
    /// Whether a name belongs to the program (the installation token, a refresh entry).
    pub reserved: fn(&str) -> bool,
}

/// Gives a Git project another login, or none.
pub struct SetProjectCredential {
    pub(super) ports: LoginPorts,
}

impl SetProjectCredential {
    /// The command with its ports.
    #[must_use]
    pub const fn new(ports: LoginPorts) -> Self {
        Self { ports }
    }

    fn named(&self, name: Option<&str>) -> Result<Option<CredentialId>, CodedError> {
        let Some(name) = name.map(str::trim).filter(|name| !name.is_empty()) else {
            return Ok(None);
        };
        if (self.ports.reserved)(name) {
            return Err(CodedError::new(ErrorCode::RequestInvalid));
        }
        CredentialId::new(name)
            .map(Some)
            .map_err(|_| CodedError::new(ErrorCode::RequestInvalid))
    }
}

impl Command for SetProjectCredential {
    type Input = SetCredentialInput;
    type Output = CredentialSet;

    const DESCRIPTOR: CommandDescriptor = CommandDescriptor {
        id: CommandId::new(PROJECTS_SET_CREDENTIAL),
        title_key: PROJECTS_SET_CREDENTIAL_TITLE,
        description_key: PROJECTS_SET_CREDENTIAL_DESCRIPTION,
        shortcut: None,
        read_only: false,
        permission: Permission::RegisterProject,
    };

    /// # Errors
    /// `AUTH-401` without the right to register projects, `API-101` for the name of the
    /// installation token or an invalid name, `PRJ-201` for an unknown project, `PRJ-101` for a
    /// folder project, `PRJ-110` for a sub project (it uses the login of its main project),
    /// `PRJ-302` while a scan of the project or of one of its sub projects runs (the scan writes
    /// the project row back and would undo the change), otherwise the failure of the store.
    fn execute(&self, request: Request<'_, Self>) -> Result<CredentialSet, CodedError> {
        access::require(request.principal, Permission::RegisterProject)?;
        let credential = self.named(request.input.credential.as_deref())?;
        let id = ProjectId::new(request.input.project);
        // The scan loads the project and writes it back: no scan may run meanwhile (ADR 0264).
        let mut guards = vec![self.ports.locks.try_lock(id)?];
        for (sub, _) in self.ports.groups.sub_projects(id)? {
            guards.push(self.ports.locks.try_lock(sub)?);
        }
        self.ports.logins.set_credential(id, credential.as_ref())?;
        drop(guards);
        Ok(CredentialSet {
            project: id.get(),
            credential: credential.map(|id| id.to_string()),
        })
    }
}
