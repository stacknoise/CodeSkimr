//! The commands `retention.get`, `retention.set` and `retention.set_recent`: how many snapshots a
//! project keeps (ADR 0133) and how many last scans its log lists (ADR 0155). A project without its
//! own number keeps `snapshots.retention_count` and lists `scans.recent_count`.

use std::sync::Arc;

use codeskimr_application::compare::snapshot_list;
use codeskimr_application::config::Config;
use codeskimr_application::{
    access,
    error::CodedError,
    ports::{CodeIndex, ProjectRepository, RetentionStore},
    registry::{Command, CommandDescriptor, CommandId, Request},
};
use codeskimr_cli::{RetentionChange, RetentionQuery};
use codeskimr_codes::ErrorCode;
use codeskimr_domain::{Permission, ProjectId};
use serde::{Deserialize, Serialize};

use super::consts::{
    RETENTION_GET, RETENTION_GET_DESCRIPTION, RETENTION_GET_TITLE, RETENTION_SET,
    RETENTION_SET_DESCRIPTION, RETENTION_SET_RECENT, RETENTION_SET_RECENT_DESCRIPTION,
    RETENTION_SET_RECENT_TITLE, RETENTION_SET_TITLE, RETENTION_UNLIMITED, SNAPSHOTS_DELETE,
    SNAPSHOTS_DELETE_DESCRIPTION, SNAPSHOTS_DELETE_TITLE,
};

/// The numbers of the configuration that bound the retention of a project.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RetentionLimits {
    /// `snapshots.retention_count`: what a project without its own number keeps; 0 keeps every
    /// snapshot until the user deletes it (ADR 0272).
    pub default: u32,
    /// `snapshots.retention_max`: the most a project may be set to keep.
    pub max: u32,
    /// `scans.recent_count`: what a project without its own number lists as last scans.
    pub recent_default: u32,
    /// `scans.recent_max`: the most a project may be set to list.
    pub recent_max: u32,
    /// `snapshots.warn_size_mb`: the size of the file above which the tab warns (ADR 0272).
    pub warn_size_mb: u32,
}

impl RetentionLimits {
    /// The limits the configuration sets.
    #[must_use]
    pub const fn of(config: &Config) -> Self {
        Self {
            default: config.snapshots.retention_count,
            max: config.snapshots.retention_max,
            recent_default: config.scans.recent_count,
            recent_max: config.scans.recent_max,
            warn_size_mb: config.snapshots.warn_size_mb,
        }
    }

    /// The most a project may be set to list as last scans: the larger of the limit and the
    /// default.
    #[must_use]
    pub const fn recent_ceiling(self) -> u32 {
        if self.recent_default > self.recent_max {
            self.recent_default
        } else {
            self.recent_max
        }
    }

    /// The most a project may be set to keep: the larger of the limit and the default, so that a
    /// default above the limit is never refused for a project.
    #[must_use]
    pub const fn ceiling(self) -> u32 {
        if self.default > self.max {
            self.default
        } else {
            self.max
        }
    }
}

/// What the commands read and write.
pub struct RetentionPorts {
    pub(crate) projects: Arc<dyn ProjectRepository>,
    pub(crate) store: Arc<dyn RetentionStore>,
    pub(crate) index: Arc<dyn CodeIndex>,
    pub(crate) limits: RetentionLimits,
}

/// The input of `retention.get`.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GetInput {
    /// Id of the project.
    pub project: u64,
}

/// The input of `retention.set`.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SetInput {
    /// Id of the project.
    pub project: u64,
    /// The number of scans to keep, `null` for the default.
    pub count: Option<u32>,
}

/// The input of `retention.set_recent`.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SetRecentInput {
    /// Id of the project.
    pub project: u64,
    /// The number of last scans to list, `null` for the default.
    pub count: Option<u32>,
}

/// How many snapshots a project keeps, how many it holds now and how many last scans it lists.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct RetentionOut {
    /// Id of the project.
    pub project: u64,
    /// The number the next scan prunes to.
    pub count: u32,
    /// Whether the project chose it, not the default.
    pub own: bool,
    /// `snapshots.retention_count`.
    pub default: u32,
    /// The most a project may be set to keep.
    pub max: u32,
    /// The scans the project holds now; more than `count` means the next scan deletes the older.
    pub kept: u32,
    /// The number of last scans the log keeps (ADR 0155).
    pub recent: u32,
    /// Whether the project chose it, not the default.
    pub recent_own: bool,
    /// `scans.recent_count`.
    pub recent_default: u32,
    /// The most a project may be set to list as last scans.
    pub recent_max: u32,
    /// The size of the file in megabytes above which the tab warns (`snapshots.warn_size_mb`).
    pub warn_size_mb: u32,
}

impl RetentionPorts {
    fn answer(&self, project: ProjectId) -> Result<RetentionOut, CodedError> {
        self.projects.project(project)?;
        let own = self.store.project_retention(project)?;
        let kept = self.index.scan_history(project)?.len();
        let recent = self.store.project_recent_scans(project)?;
        Ok(RetentionOut {
            project: project.get(),
            count: own.unwrap_or(self.limits.default),
            own: own.is_some(),
            default: self.limits.default,
            max: self.limits.ceiling(),
            kept: u32::try_from(kept).unwrap_or(u32::MAX),
            recent: recent.unwrap_or(self.limits.recent_default),
            recent_own: recent.is_some(),
            recent_default: self.limits.recent_default,
            recent_max: self.limits.recent_ceiling(),
            warn_size_mb: self.limits.warn_size_mb,
        })
    }

    /// `PRJ-105` for 0 or a number above the limit.
    fn check_recent(&self, count: Option<u32>) -> Result<(), CodedError> {
        if count.is_some_and(|number| number == 0 || number > self.limits.recent_ceiling()) {
            return Err(CodedError::new(ErrorCode::ProjectRecentScansInvalid));
        }
        Ok(())
    }

    /// `PRJ-105` for 0 or a number above the limit; nothing is deleted before the next scan.
    fn set_recent(
        &self,
        project: ProjectId,
        count: Option<u32>,
    ) -> Result<RetentionOut, CodedError> {
        self.check_recent(count)?;
        self.projects.project(project)?;
        self.store.store_recent_scans(project, count)?;
        self.answer(project)
    }

    /// `PRJ-104` for 0 or a number above the limit.
    fn check(&self, count: Option<u32>) -> Result<(), CodedError> {
        if count.is_some_and(|number| number == 0 || number > self.limits.ceiling()) {
            return Err(CodedError::new(ErrorCode::ProjectRetentionInvalid));
        }
        Ok(())
    }

    /// `PRJ-104` for 0 or a number above the limit, nothing is deleted.
    fn set(&self, project: ProjectId, count: Option<u32>) -> Result<RetentionOut, CodedError> {
        self.check(count)?;
        self.projects.project(project)?;
        self.store.store_retention(project, count)?;
        self.answer(project)
    }

    /// How many scans a project keeps, for the list of scans and the console.
    ///
    /// # Errors
    /// `PRJ-201` for an unknown project, otherwise a failure of the store.
    pub fn keep_of(&self, project: ProjectId) -> Result<u32, CodedError> {
        Ok(self
            .store
            .project_retention(project)?
            .unwrap_or(self.limits.default))
    }

    /// How many last scans the log of a project keeps, for the list of scans.
    ///
    /// # Errors
    /// `PRJ-201` for an unknown project, otherwise a failure of the store.
    pub fn recent_of(&self, project: ProjectId) -> Result<u32, CodedError> {
        Ok(self
            .store
            .project_recent_scans(project)?
            .unwrap_or(self.limits.recent_default))
    }
}

/// What `codeskimr retention` answers: the state after the call, whether it was saved and how
/// many scans the next scan deletes.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct RetentionChanged {
    /// The state after the call.
    #[serde(flatten)]
    pub state: RetentionOut,
    /// Whether the number was saved; `false` for a mere look, and for a change that deletes
    /// scans and was not confirmed.
    pub saved: bool,
    /// The scans beyond the number the next scan deletes (or would delete, if not saved).
    pub deleted_scans: u32,
}

/// What `codeskimr retention` does: a look without a change, or a change that deletes snapshots
/// only if `confirmed`. A change of the number of last scans deletes nothing that needs a question.
pub(crate) fn console_retention(
    ports: &RetentionPorts,
    project: ProjectId,
    query: &RetentionQuery,
) -> Result<RetentionChanged, CodedError> {
    let state = ports.answer(project)?;
    // A number outside the limit is refused before the question, so `--yes` never has to be
    // typed for a number that cannot be saved.
    if let Some(RetentionChange::Count(count)) = query.change {
        ports.check(Some(count))?;
    }
    if let Some(RetentionChange::Count(count)) = query.recent {
        ports.check_recent(Some(count))?;
    }
    let wanted = query.change.map(wanted_count);
    let deleted_scans = wanted.map_or(0, |count| match count.unwrap_or(ports.limits.default) {
        RETENTION_UNLIMITED => 0,
        number => state.kept.saturating_sub(number),
    });
    if deleted_scans > 0 && !query.confirmed {
        return Ok(RetentionChanged {
            state,
            saved: false,
            deleted_scans,
        });
    }
    if let Some(recent) = query.recent {
        ports.set_recent(project, wanted_count(recent))?;
    }
    let state = match wanted {
        Some(count) => ports.set(project, count)?,
        None => ports.answer(project)?,
    };
    Ok(RetentionChanged {
        saved: query.change.is_some() || query.recent.is_some(),
        state,
        deleted_scans,
    })
}

/// The number a change asks for, `None` for the default.
const fn wanted_count(change: RetentionChange) -> Option<u32> {
    match change {
        RetentionChange::Count(count) => Some(count),
        RetentionChange::Default => None,
    }
}

/// Reads the number of scans a project keeps.
pub struct RetentionGet {
    pub(super) ports: Arc<RetentionPorts>,
}

impl Command for RetentionGet {
    type Input = GetInput;
    type Output = RetentionOut;

    const DESCRIPTOR: CommandDescriptor = CommandDescriptor {
        id: CommandId::new(RETENTION_GET),
        title_key: RETENTION_GET_TITLE,
        description_key: RETENTION_GET_DESCRIPTION,
        shortcut: None,
        read_only: true,
        permission: Permission::Read,
    };

    /// # Errors
    /// `AUTH-401` without the right to read, `PRJ-201` for an unknown project.
    fn execute(&self, request: Request<'_, Self>) -> Result<RetentionOut, CodedError> {
        access::require(request.principal, Permission::Read)?;
        self.ports.answer(ProjectId::new(request.input.project))
    }
}

/// The input of `snapshots.delete`.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct DeleteInput {
    /// Id of the project.
    pub project: u64,
    /// The snapshots to delete.
    pub snapshots: Vec<u64>,
}

/// What `snapshots.delete` did.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct DeleteOut {
    /// How many snapshots were deleted.
    pub deleted: u32,
}

impl RetentionPorts {
    /// Deletes the chosen snapshots; the newest one is refused with `PRJ-120`, a snapshot that is
    /// not kept with `CMP-201`. Nothing is deleted if one of them is refused.
    fn delete(&self, project: ProjectId, chosen: &[u64]) -> Result<DeleteOut, CodedError> {
        self.projects.project(project)?;
        let kept = snapshot_list(self.index.as_ref(), project)?.snapshots;
        let newest = kept.first().map(|snapshot| snapshot.snapshot);
        if chosen.iter().any(|id| Some(*id) == newest) {
            return Err(CodedError::new(ErrorCode::ProjectNewestSnapshotKept));
        }
        if chosen
            .iter()
            .any(|id| kept.iter().all(|snapshot| snapshot.snapshot != *id))
        {
            return Err(CodedError::new(ErrorCode::SnapshotNotFound));
        }
        let deleted = self.store.delete_snapshots(project, chosen)?;
        Ok(DeleteOut { deleted })
    }
}

/// Deletes chosen snapshots of a project. Only people use it: it is not an MCP tool, so an agent
/// cannot remove the starting point of a feature (ADR 0272).
pub struct SnapshotsDelete {
    pub(super) ports: Arc<RetentionPorts>,
}

impl Command for SnapshotsDelete {
    type Input = DeleteInput;
    type Output = DeleteOut;

    const DESCRIPTOR: CommandDescriptor = CommandDescriptor {
        id: CommandId::new(SNAPSHOTS_DELETE),
        title_key: SNAPSHOTS_DELETE_TITLE,
        description_key: SNAPSHOTS_DELETE_DESCRIPTION,
        shortcut: None,
        read_only: false,
        permission: Permission::Manage,
    };

    /// # Errors
    /// `AUTH-401` without the right to manage, `PRJ-201` for an unknown project, `PRJ-120` for the
    /// newest snapshot, `CMP-201` for a snapshot that is not kept.
    fn execute(&self, request: Request<'_, Self>) -> Result<DeleteOut, CodedError> {
        access::require(request.principal, Permission::Manage)?;
        self.ports.delete(
            ProjectId::new(request.input.project),
            &request.input.snapshots,
        )
    }
}

/// Sets the number of scans a project keeps. Nothing is deleted: the next scan prunes.
pub struct RetentionSet {
    pub(super) ports: Arc<RetentionPorts>,
}

impl Command for RetentionSet {
    type Input = SetInput;
    type Output = RetentionOut;

    const DESCRIPTOR: CommandDescriptor = CommandDescriptor {
        id: CommandId::new(RETENTION_SET),
        title_key: RETENTION_SET_TITLE,
        description_key: RETENTION_SET_DESCRIPTION,
        shortcut: None,
        read_only: false,
        permission: Permission::Manage,
    };

    /// # Errors
    /// `AUTH-401` without the right to manage, `PRJ-104` for 0 or a number above the limit,
    /// `PRJ-201` for an unknown project.
    fn execute(&self, request: Request<'_, Self>) -> Result<RetentionOut, CodedError> {
        access::require(request.principal, Permission::Manage)?;
        self.ports
            .set(ProjectId::new(request.input.project), request.input.count)
    }
}

/// Sets the number of last scans a project lists. Nothing is deleted before the next scan.
pub struct RetentionSetRecent {
    pub(super) ports: Arc<RetentionPorts>,
}

impl Command for RetentionSetRecent {
    type Input = SetRecentInput;
    type Output = RetentionOut;

    const DESCRIPTOR: CommandDescriptor = CommandDescriptor {
        id: CommandId::new(RETENTION_SET_RECENT),
        title_key: RETENTION_SET_RECENT_TITLE,
        description_key: RETENTION_SET_RECENT_DESCRIPTION,
        shortcut: None,
        read_only: false,
        permission: Permission::Manage,
    };

    /// # Errors
    /// `AUTH-401` without the right to manage, `PRJ-105` for 0 or a number above the limit,
    /// `PRJ-201` for an unknown project.
    fn execute(&self, request: Request<'_, Self>) -> Result<RetentionOut, CodedError> {
        access::require(request.principal, Permission::Manage)?;
        self.ports
            .set_recent(ProjectId::new(request.input.project), request.input.count)
    }
}
