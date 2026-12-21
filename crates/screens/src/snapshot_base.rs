//! The command `snapshots.resolve_base`: the snapshot a tag, a commit or a branch stands for, so
//! that "change since" on the tab "Scan" can take it as the base of the comparison (ADR 0263).

use std::sync::Arc;

use codeskimr_application::access;
use codeskimr_application::compare::{BaseAnswer, BaseKind, resolve_base};
use codeskimr_application::error::CodedError;
use codeskimr_application::registry::{Command, CommandDescriptor, Request};
use codeskimr_domain::{Permission, ProjectId};
use serde::Deserialize;

use crate::consts::{
    SNAPSHOTS_RESOLVE_BASE, SNAPSHOTS_RESOLVE_BASE_DESCRIPTION, SNAPSHOTS_RESOLVE_BASE_TITLE,
};
use crate::diff_descriptor;
use crate::ports::BasePorts;

/// The input of `snapshots.resolve_base`.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct BaseInput {
    /// Id of the project.
    pub project: u64,
    /// What `name` names: `tag`, `commit` or `branch`.
    pub kind: BaseKind,
    /// The tag, the branch or the commit (whole or the start of its hash).
    pub name: String,
}

/// Finds the snapshot of the newest scan with the tag, branch or commit.
pub struct SnapshotsResolveBase {
    pub(super) ports: Arc<BasePorts>,
}

impl Command for SnapshotsResolveBase {
    type Input = BaseInput;
    type Output = BaseAnswer;

    const DESCRIPTOR: CommandDescriptor = diff_descriptor(
        SNAPSHOTS_RESOLVE_BASE,
        SNAPSHOTS_RESOLVE_BASE_TITLE,
        SNAPSHOTS_RESOLVE_BASE_DESCRIPTION,
    );

    /// # Errors
    /// `AUTH-401` without the right to read, `PRJ-201` for an unknown project, `CMP-403` if no
    /// retained scan matches and `CMP-404` if the start of a commit fits several commits.
    fn execute(&self, request: Request<'_, Self>) -> Result<BaseAnswer, CodedError> {
        access::require(request.principal, Permission::Read)?;
        let project = ProjectId::new(request.input.project);
        self.ports.projects.project(project)?;
        let wanted = (request.input.kind, request.input.name.as_str());
        resolve_base(self.ports.index.as_ref(), project, wanted)
    }
}
