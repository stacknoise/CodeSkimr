//! The login of a Git project that exists (ADR 0264; adapter: `codeskimr_storage`).

use codeskimr_domain::{CredentialId, Project, ProjectId};

use crate::error::CodedError;

/// Changes the stored credential name of a project. Only the name is stored, never a secret.
pub trait ProjectLogins: Send + Sync {
    /// Names the credential that a Git project logs in with, or none. The sub projects of a main
    /// project get the same one in the same call.
    ///
    /// # Errors
    /// `PRJ-201` if the project does not exist, `PRJ-101` for a folder project, `PRJ-110` for a sub
    /// project, otherwise a coded failure of the `STO` group.
    fn set_credential(
        &self,
        id: ProjectId,
        credential: Option<&CredentialId>,
    ) -> Result<Project, CodedError>;
}
