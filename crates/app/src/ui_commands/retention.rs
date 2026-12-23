//! The commands `retention.get` and `retention.set_recent`: how many last scans the log of a project
//! lists (ADR 0155). A project without its own number lists `scans.recent_count`. No number limits
//! the snapshots: only the user deletes them (ADR 0272).

use std::sync::Arc;

use codeskimr_application::config::Config;
use codeskimr_application::{
    access,
    error::CodedError,
    ports::{ProjectRepository, RetentionStore},
    registry::{Command, CommandDescriptor, CommandId, Request},
};
use codeskimr_cli::{RetentionChange, RetentionQuery};
use codeskimr_codes::ErrorCode;
use codeskimr_domain::{Permission, ProjectId};
use serde::{Deserialize, Serialize};

use super::consts::{
    RETENTION_GET, RETENTION_GET_DESCRIPTION, RETENTION_GET_TITLE, RETENTION_SET_RECENT,
    RETENTION_SET_RECENT_DESCRIPTION, RETENTION_SET_RECENT_TITLE,
};

/// The numbers of the configuration that bound the list of the last scans of a project and the
/// warning about the size of its file.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RetentionLimits {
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
}

/// What the commands read and write.
pub struct RetentionPorts {
    pub(crate) projects: Arc<dyn ProjectRepository>,
    pub(crate) store: Arc<dyn RetentionStore>,
    pub(crate) limits: RetentionLimits,
}

/// The input of `retention.get`.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GetInput {
    /// Id of the project.
    pub project: u64,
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

/// How many last scans a project lists and how large its file may grow before the tab warns.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct RetentionOut {
    /// Id of the project.
    pub project: u64,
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
        let recent = self.store.project_recent_scans(project)?;
        Ok(RetentionOut {
            project: project.get(),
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

/// What `codeskimr retention` answers: the state after the call and whether a change was saved.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct RetentionChanged {
    /// The state after the call.
    #[serde(flatten)]
    pub state: RetentionOut,
    /// Whether the number of last scans was saved; `false` for a mere look.
    pub saved: bool,
}

/// What `codeskimr retention` does: a look without a change, or a change of the number of last
/// scans. It deletes nothing, so it never asks.
pub(crate) fn console_retention(
    ports: &RetentionPorts,
    project: ProjectId,
    query: &RetentionQuery,
) -> Result<RetentionChanged, CodedError> {
    let state = ports.answer(project)?;
    let Some(change) = query.recent else {
        return Ok(RetentionChanged {
            state,
            saved: false,
        });
    };
    // A number outside the limit is refused before anything is saved.
    if let RetentionChange::Count(count) = change {
        ports.check_recent(Some(count))?;
    }
    let state = ports.set_recent(project, wanted_count(change))?;
    Ok(RetentionChanged { state, saved: true })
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
