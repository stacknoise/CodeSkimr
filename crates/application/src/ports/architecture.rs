//! The ports of the layers and rules that agents write (ADR 0188).

use codeskimr_domain::{ArchitectureWrite, ProjectId};

use crate::error::CodedError;

/// The setting `architecture.agent_write` of each project. It lives in the catalog like
/// `instructions.agent_write`, and a project file cannot set it.
pub trait ArchitectureSettings: Send + Sync {
    /// What agents may write into the layers and rules; `off` while nothing was set.
    ///
    /// # Errors
    /// `STO-601` and the other `STO` codes of the catalog.
    fn architecture_write(&self, project: ProjectId) -> Result<ArchitectureWrite, CodedError>;

    /// Sets what agents may write into the layers and rules.
    ///
    /// # Errors
    /// `STO-601` and the other `STO` codes of the catalog.
    fn set_architecture_write(
        &self,
        project: ProjectId,
        value: ArchitectureWrite,
    ) -> Result<(), CodedError>;
}

/// The text of the project file of a folder project, as the editing of layers and rules needs it.
pub trait ProjectFileText: Send + Sync {
    /// The text of `.codeskimr.toml` (empty if there is none) and its version.
    ///
    /// # Errors
    /// - `PRJ-201` for an unknown project.
    /// - `CFG-102` if the file cannot be read.
    fn read(&self, project: ProjectId) -> Result<FileText, CodedError>;

    /// Replaces the text of the file if its version is still `expected`; the file is replaced as a
    /// whole and atomically, and nothing else is touched.
    ///
    /// # Errors
    /// - The errors of [`ProjectFileText::read`].
    /// - `CFG-106` if the file changed since `expected` was read.
    /// - `CFG-104` if the file cannot be written.
    fn replace(&self, project: ProjectId, expected: &str, text: &str) -> Result<(), CodedError>;
}

/// Takes the `.codeskimr.toml` of the repository of a Git project over into its local project file
/// (ADR 0255). The repository file itself stays ignored.
pub trait RepoFileAdoption: Send + Sync {
    /// Copies the file of the repository, as the last fetch left it, into the local project file.
    ///
    /// # Errors
    /// - `PRJ-201` for an unknown project.
    /// - `CFG-101`/`CFG-102`/`CFG-103` if the file of the repository is no valid project file.
    /// - `PRJ-112` if the project is no Git project, its repository has no such file, or it has a
    ///   local project file already.
    /// - `CFG-104` if the local file cannot be written.
    fn adopt(&self, project: ProjectId) -> Result<(), CodedError>;
}

/// The project file as it was read.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FileText {
    /// The text; empty if the file does not exist.
    pub text: String,
    /// A number that changes when the text does.
    pub version: String,
}
