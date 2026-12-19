//! What the commands of main projects ask the composition root for.

use codeskimr_application::error::CodedError;
use codeskimr_domain::{ProjectId, ProjectSource};

/// Tells the source of a main project, which its sub projects are composed from.
pub trait MainSources: Send + Sync {
    /// The source of the project.
    ///
    /// # Errors
    /// `PRJ-201` if the project does not exist.
    fn source_of(&self, project: ProjectId) -> Result<ProjectSource, CodedError>;
}
