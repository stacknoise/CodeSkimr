//! The user's consent to run indexers and the proof that it was checked (ADR 0033).

use std::path::{Path, PathBuf};
use std::sync::Arc;

use codeskimr_codes::ErrorCode;
use codeskimr_domain::ProjectId;

use crate::error::CodedError;
use crate::ports::EngineKind;

/// What the user's own project record says about level 2.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct ConsentRecord {
    /// Level 2 is enabled for this project.
    pub enabled: bool,
    /// The user confirmed once that indexers may run the build tools of this project. The store
    /// reports `true` only while the project still has the source (kind, location, branch) it had
    /// when the user confirmed; a project that was pointed at another repository or folder is
    /// unconfirmed again.
    pub confirmed: bool,
}

/// What the owner decided about the container of level 2 for one project (ADR 0138, point 2 and
/// 4): which engine runs it, and whether a daemon that runs as root may be used.
///
/// The release of the root daemon belongs to the engine that was chosen with it. Choosing another
/// engine, or taking the consent back, drops it. The store reports the choice only while the
/// project still has the source it had when the owner made it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct ContainerChoice {
    /// The engine the owner chose; `None` means no container run for this project.
    pub engine: Option<EngineKind>,
    /// The owner released a root daemon of `engine` for this project.
    pub root_release: bool,
}

/// The consent of the user, kept with the project record (adapter: `codeskimr_storage`).
pub trait ConsentStore: Send + Sync {
    /// The record of `project`; without one nothing is enabled or confirmed.
    ///
    /// # Errors
    /// A coded failure of the `STO` group.
    fn consent(&self, project: ProjectId) -> Result<ConsentRecord, CodedError>;

    /// Writes what `grant` says and binds a confirmation to the source the project has now. Only
    /// `level2::confirm` and `level2::revoke` can make a [`ConsentGrant`], so nothing else can
    /// write a consent, whoever holds the store.
    ///
    /// # Errors
    /// A coded failure of the `STO` group.
    fn store_consent(&self, grant: &ConsentGrant) -> Result<(), CodedError>;

    /// The container choice of `project`; a store that keeps none answers "no choice".
    ///
    /// # Errors
    /// A coded failure of the `STO` group.
    fn container_choice(&self, _project: ProjectId) -> Result<ContainerChoice, CodedError> {
        Ok(ContainerChoice::default())
    }

    /// Writes what `grant` says and binds it to the source the project has now. Only the
    /// functions of `level2` can make a [`ContainerGrant`]. A store that cannot keep a choice
    /// refuses.
    ///
    /// # Errors
    /// `SEC-403` for a store without container choices, otherwise a failure of the `STO` group.
    fn store_container(&self, _grant: &ContainerGrant) -> Result<(), CodedError> {
        Err(CodedError::new(ErrorCode::IndexerNotPermitted))
    }
}

/// The order to write a container choice; made only by `level2::choose_container`,
/// `level2::release_root_daemon` and `level2::clear_container`, after the right was checked.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ContainerGrant {
    project: ProjectId,
    choice: ContainerChoice,
}

impl ContainerGrant {
    pub(crate) const fn new(project: ProjectId, choice: ContainerChoice) -> Self {
        Self { project, choice }
    }

    /// The project the choice is for.
    #[must_use]
    pub const fn project(&self) -> ProjectId {
        self.project
    }

    /// The choice to write.
    #[must_use]
    pub const fn choice(&self) -> ContainerChoice {
        self.choice
    }
}

/// The order to write a consent. It cannot be made outside this crate, and inside it only by
/// `level2::confirm` and `level2::revoke`, after they checked `Permission::ConfirmIndexer`
/// (ADR 0033, decision 10). A store that is handed to MCP, the server or the scanner can read the
/// consent but has nobody who could give it a grant.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ConsentGrant {
    project: ProjectId,
    record: ConsentRecord,
}

impl ConsentGrant {
    pub(crate) const fn new(project: ProjectId, record: ConsentRecord) -> Self {
        Self { project, record }
    }

    /// The project the record is for.
    #[must_use]
    pub const fn project(&self) -> ProjectId {
        self.project
    }

    /// The record to write.
    #[must_use]
    pub const fn record(&self) -> ConsentRecord {
        self.record
    }
}

/// Proof that `level2::authorize_run` let a run pass. Only that function can make one, so a run
/// cannot be started without the check, and the runner reads the consent again with
/// [`RunPermit::recheck`] right before it starts the process.
pub struct RunPermit {
    store: Arc<dyn ConsentStore>,
    project: ProjectId,
    project_root: PathBuf,
    enabled_in_config: bool,
}

impl RunPermit {
    pub(crate) fn new(
        store: Arc<dyn ConsentStore>,
        project: ProjectId,
        project_root: PathBuf,
        enabled_in_config: bool,
    ) -> Self {
        Self {
            store,
            project,
            project_root,
            enabled_in_config,
        }
    }

    /// The project this permit is for.
    #[must_use]
    pub const fn project(&self) -> ProjectId {
        self.project
    }

    /// The folder of the project; the indexer runs in it. It belongs to the permit, so a permit
    /// of one project cannot be used with the folder of another.
    #[must_use]
    pub fn project_root(&self) -> &Path {
        &self.project_root
    }

    /// The container choice of the project, read now. Without a confirmed consent there is none.
    ///
    /// # Errors
    /// `SEC-301` if the consent is gone, otherwise the failure of the store.
    pub fn container_choice(&self) -> Result<ContainerChoice, CodedError> {
        self.recheck()?;
        self.store.container_choice(self.project)
    }

    /// Reads the consent again. The master switch `[level2] enabled` of the user configuration is
    /// the one the permit was made with (ADR 0076); the `enabled` flag of the record does not
    /// replace it.
    ///
    /// # Errors
    /// `SEC-301` if the switch is off, or the confirmation was withdrawn or no longer fits the
    /// project in the meantime, otherwise the failure of the store.
    pub fn recheck(&self) -> Result<(), CodedError> {
        let record = self.store.consent(self.project)?;
        if self.enabled_in_config && record.confirmed {
            Ok(())
        } else {
            Err(CodedError::new(ErrorCode::IndexerNotConfirmed))
        }
    }
}

impl std::fmt::Debug for RunPermit {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_tuple(std::any::type_name::<Self>())
            .field(&self.project)
            .finish()
    }
}
