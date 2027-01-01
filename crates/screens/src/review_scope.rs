//! `review.change_scope` (ADR 0291, stage 2): gives a review that exists another scope. What the
//! person ticked or noted stays: items that the new scope adds come in open, items that it no longer
//! lists stay as they are.

use std::sync::Arc;

use codeskimr_application::compare::CompareInput;
use codeskimr_application::error::CodedError;
use codeskimr_application::ports::ScopeChange;
use codeskimr_application::registry::Registry;
use codeskimr_application::review::start::collect;
use codeskimr_domain::{Permission, ProjectId, ReviewId};
use serde::Deserialize;

use crate::consts::{
    REVIEW_CHANGE_SCOPE, REVIEW_CHANGE_SCOPE_DESCRIPTION, REVIEW_CHANGE_SCOPE_TITLE,
};
use crate::project_command::project_command;
use crate::review::{ReviewAnswer, ReviewPorts, answer_of};

/// The input of `review.change_scope`: the scope as for `review.create`.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ScopeInput {
    /// Id of the project.
    pub project: u64,
    /// Id of the review.
    pub review: u64,
    /// Snapshot id of the older scan; the scan before the target if left out.
    #[serde(default)]
    pub base: Option<u64>,
    /// Snapshot id of the newer scan; the newest scan if left out.
    #[serde(default)]
    pub target: Option<u64>,
    /// More snapshots that form one target together with `target` (ADR 0278).
    #[serde(default)]
    pub more_targets: Vec<u64>,
}

fn change(
    ports: &ReviewPorts,
    project: ProjectId,
    input: &ScopeInput,
) -> Result<ReviewAnswer, CodedError> {
    let id = ReviewId::new(input.review);
    // The review must exist before the comparison is paid for.
    ports.store.review(project, id)?;
    let compare = CompareInput::between(
        input.project,
        (input.base, input.target),
        input.more_targets.clone(),
    );
    let diffs = ports.diffs_for(project, ports.followed_work(project, id)?)?;
    let started = collect(diffs.as_ref(), &compare.request(true)?, ports.window)?;
    ports.store.change_scope(
        project,
        id,
        &ScopeChange {
            scope: started.scope,
            items: started.items,
            now: ports.clock.now(),
        },
    )?;
    Ok(answer_of(&ports.viewed(project, id)?, true))
}

project_command!(
    ReviewPorts,
    ReviewChangeScope,
    ScopeInput,
    ReviewAnswer,
    (
        REVIEW_CHANGE_SCOPE,
        REVIEW_CHANGE_SCOPE_TITLE,
        REVIEW_CHANGE_SCOPE_DESCRIPTION,
        false,
        Permission::Annotate
    ),
    |ports, project, input| change(ports, project, input)
);

/// Registers `review.change_scope` next to the other commands of the reviews.
///
/// # Errors
/// A coded error if the registry refuses the command (registered twice).
pub fn register_scope(registry: &mut Registry, ports: Arc<ReviewPorts>) -> Result<(), CodedError> {
    registry
        .register(ReviewChangeScope { ports })
        .map_err(CodedError::caused_by)
}
