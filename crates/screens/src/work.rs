//! The commands of the area "Work in progress" (ADR 0315): listing the works of a project and
//! resuming the asking after a refused login. The timer that asks the remote runs apart from the
//! commands (maybe in another process), so `work.resume` only leaves a signal in the catalog.

use std::sync::Arc;

use codeskimr_application::access;
use codeskimr_application::error::CodedError;
use codeskimr_application::ports::{Clock, ReviewStore, WorkSignals, WorkStore};
use codeskimr_application::registry::{Command, CommandDescriptor, CommandId, Request};
use codeskimr_domain::{
    Permission, ProjectId, Review, ReviewId, Timestamp, Work, WorkId, WorkPhase,
};
use serde::{Deserialize, Serialize};

use crate::consts::{
    WORK_DROP, WORK_DROP_DESCRIPTION, WORK_DROP_TITLE, WORK_FOLLOW_GET,
    WORK_FOLLOW_GET_DESCRIPTION, WORK_FOLLOW_GET_TITLE, WORK_FOLLOW_SET,
    WORK_FOLLOW_SET_DESCRIPTION, WORK_FOLLOW_SET_TITLE, WORK_LIST, WORK_LIST_DESCRIPTION,
    WORK_LIST_TITLE, WORK_RESUME, WORK_RESUME_DESCRIPTION, WORK_RESUME_TITLE,
};

/// The ports and the setting of the commands of the area.
pub struct WorkPorts {
    /// The works of the projects.
    pub store: Arc<dyn WorkStore>,
    /// The signals to the timer.
    pub signals: Arc<dyn WorkSignals>,
    /// The clock that dates a change of phase.
    pub clock: Arc<dyn Clock>,
    /// The reviews of the projects, for the state of the review in the list.
    pub reviews: Arc<dyn ReviewStore>,
    /// Whether the area is switched on (`work.enabled`); it takes a restart to change.
    pub enabled: bool,
}

/// The input of the commands: the project.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct WorkInput {
    /// Id of the project.
    pub project: u64,
}

/// One work of the list. The task text of a work is untrusted and not part of the list.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct WorkRow {
    /// Id of the work.
    pub id: u64,
    /// `branch` or `folder`.
    pub kind: String,
    /// The branch name or the folder path.
    pub name: String,
    /// `plan`, `work`, `review`, `done` or `dropped`.
    pub phase: String,
    /// When it was first seen, in seconds since the Unix epoch.
    pub created: i64,
    /// When it changed last, in seconds since the Unix epoch.
    pub updated: i64,
    /// When it ended, if it did.
    pub ended: Option<i64>,
    /// How far the review of the work is; `None` while there is none.
    pub review: Option<ReviewState>,
    /// What stands out in the newest state, counted by the timer when it was scanned; `None` while
    /// nothing was counted.
    pub notable: Option<NotableState>,
    /// Whether the fork point of the work is only an approximation: the shallow clone held no
    /// common commit, so the tip of the project branch stands in for it.
    pub fork_approximate: bool,
}

/// What stands out in a work, counted once per state and only read by the list.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub struct NotableState {
    /// The changed symbols that need the most attention (level `high`).
    pub high: u32,
    /// The changed symbols that a new layer violation or cycle touches.
    pub layer_breaks: u32,
    /// The checked items that changed again since (0 while the work has no review).
    pub changed_again: u32,
}

/// How far the review of a work is, counted from what is stored (no comparison is made).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub struct ReviewState {
    /// The items of the review.
    pub total: usize,
    /// The items the person checked.
    pub checked: usize,
}

/// The works of a project.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct WorkListAnswer {
    /// Whether the area is on; if not, nothing is asked and the list stays as it was.
    pub enabled: bool,
    /// Whether the project follows its branches (`work.follow`, ADR 0316); if not, nothing is asked
    /// for it.
    pub follow: bool,
    /// Whether asking was paused after a refused login; `work.resume` takes it up again. Always
    /// false while the area is off.
    pub stopped: bool,
    /// The works, the newest change first.
    pub works: Vec<WorkRow>,
}

/// The input of `work.drop`: the project and the work.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct WorkDropInput {
    /// Id of the project.
    pub project: u64,
    /// Id of the work.
    pub work: u64,
}

/// What `work.drop` did.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub struct WorkDropped {
    /// Whether the work was running and has ended now; false if it had ended before.
    pub dropped: bool,
}

/// What `work.resume` did.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub struct WorkResumed {
    /// Whether the asking was paused, so that the timer will take it up again.
    pub requested: bool,
}

fn row_of(
    work: &Work,
    (review, notable): (Option<ReviewState>, Option<NotableState>),
    fork_approximate: bool,
) -> WorkRow {
    let seconds = |time: Timestamp| time.0;
    WorkRow {
        id: work.id.get(),
        kind: work.kind.label().to_owned(),
        name: work.name.as_str().to_owned(),
        phase: work.phase.label().to_owned(),
        created: seconds(work.created),
        updated: seconds(work.updated),
        ended: work.ended.map(seconds),
        review,
        notable,
        fork_approximate,
    }
}

/// The review that follows `work` among `reviews`, if there is one.
pub(crate) fn followed_review(reviews: &[Review], work: WorkId) -> Option<ReviewId> {
    reviews
        .iter()
        .find(|review| {
            review
                .work
                .as_ref()
                .is_some_and(|found| found.follows && found.work == work)
        })
        .map(|review| review.id)
}

impl WorkPorts {
    /// What stands out in each of `works`. A count that cannot be read counts as none.
    fn notables(&self, project: ProjectId, works: &[Work]) -> Vec<Option<NotableState>> {
        works
            .iter()
            .map(|work| {
                let found = self.signals.notable(project, work.id).ok().flatten()?;
                Some(NotableState {
                    high: found.high,
                    layer_breaks: found.layer_breaks,
                    changed_again: found.changed_again,
                })
            })
            .collect()
    }

    /// How far the review of each of `works` is. A review that cannot be read counts as none: the
    /// list must not fail for a detail.
    fn review_states(&self, project: ProjectId, works: &[Work]) -> Vec<Option<ReviewState>> {
        let reviews = self.reviews.reviews(project).unwrap_or_default();
        let counts = self.reviews.review_counts(project).unwrap_or_default();
        works
            .iter()
            .map(|work| {
                let id = followed_review(&reviews, work.id)?;
                let found = counts.iter().find(|counted| counted.review == id)?;
                Some(ReviewState {
                    total: found.total,
                    checked: found.checked,
                })
            })
            .collect()
    }
}

/// Lists the works of a project.
pub struct WorkList {
    /// The ports of the command.
    pub ports: Arc<WorkPorts>,
}

impl Command for WorkList {
    type Input = WorkInput;
    type Output = WorkListAnswer;

    const DESCRIPTOR: CommandDescriptor = CommandDescriptor {
        id: CommandId::new(WORK_LIST),
        title_key: WORK_LIST_TITLE,
        description_key: WORK_LIST_DESCRIPTION,
        shortcut: None,
        read_only: true,
        permission: Permission::Read,
    };

    /// # Errors
    /// `AUTH-401` without the right to read, `PRJ-201` for an unknown project.
    fn execute(&self, request: Request<'_, Self>) -> Result<WorkListAnswer, CodedError> {
        access::require(request.principal, Permission::Read)?;
        let project = ProjectId::new(request.input.project);
        let works = self.ports.store.works(project)?;
        Ok(WorkListAnswer {
            enabled: self.ports.enabled,
            follow: self.ports.signals.is_followed(project).unwrap_or(false),
            stopped: self.ports.enabled && self.ports.signals.is_stopped(project)?,
            works: works
                .iter()
                .zip(
                    self.ports
                        .review_states(project, &works)
                        .into_iter()
                        .zip(self.ports.notables(project, &works)),
                )
                .map(|(work, counts)| {
                    let approximate = self
                        .ports
                        .signals
                        .fork_approximate(project, work.id)
                        .unwrap_or(false);
                    row_of(work, counts, approximate)
                })
                .collect(),
        })
    }
}

/// Resumes asking for the works of a project after a refused login.
pub struct WorkResume {
    /// The ports of the command.
    pub ports: Arc<WorkPorts>,
}

impl Command for WorkResume {
    type Input = WorkInput;
    type Output = WorkResumed;

    const DESCRIPTOR: CommandDescriptor = CommandDescriptor {
        id: CommandId::new(WORK_RESUME),
        title_key: WORK_RESUME_TITLE,
        description_key: WORK_RESUME_DESCRIPTION,
        shortcut: None,
        read_only: false,
        permission: Permission::Scan,
    };

    /// # Errors
    /// `AUTH-401` without the right to scan, `PRJ-201` for an unknown project.
    fn execute(&self, request: Request<'_, Self>) -> Result<WorkResumed, CodedError> {
        access::require(request.principal, Permission::Scan)?;
        let project = ProjectId::new(request.input.project);
        // An unknown project is refused here, before anything is written for it.
        self.ports.store.works(project)?;
        // With the area off there is no timer that could take the request up.
        let requested = self.ports.enabled
            && self.ports.signals.is_followed(project)?
            && self.ports.signals.is_stopped(project)?;
        if requested {
            self.ports.signals.request_resume(project)?;
        }
        Ok(WorkResumed { requested })
    }
}

/// Drops a work: the person does not want it followed any more.
pub struct WorkDrop {
    /// The ports of the command.
    pub ports: Arc<WorkPorts>,
}

impl Command for WorkDrop {
    type Input = WorkDropInput;
    type Output = WorkDropped;

    const DESCRIPTOR: CommandDescriptor = CommandDescriptor {
        id: CommandId::new(WORK_DROP),
        title_key: WORK_DROP_TITLE,
        description_key: WORK_DROP_DESCRIPTION,
        shortcut: None,
        read_only: false,
        permission: Permission::Scan,
    };

    /// # Errors
    /// `AUTH-401` without the right to scan, `PRJ-201` for an unknown project, `WRK-201` if the
    /// project has no such work.
    fn execute(&self, request: Request<'_, Self>) -> Result<WorkDropped, CodedError> {
        access::require(request.principal, Permission::Scan)?;
        let project = ProjectId::new(request.input.project);
        let id = WorkId::new(request.input.work);
        let work = self.ports.store.work(project, id)?;
        let dropped = !work.phase.is_ended();
        if dropped {
            let now = self.ports.clock.now();
            self.ports
                .store
                .set_phase(project, id, WorkPhase::Dropped, now)?;
        }
        Ok(WorkDropped { dropped })
    }
}

/// The input of `work.follow_set`: the project and the switch.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct WorkFollowInput {
    /// Id of the project.
    pub project: u64,
    /// Whether the project follows the branches of its remote.
    pub follow: bool,
}

/// The switch of a project.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub struct WorkFollowing {
    /// Whether the project follows the branches of its remote.
    pub follow: bool,
}

/// Tells whether a project follows its branches.
pub struct WorkFollowGet {
    /// The ports of the command.
    pub ports: Arc<WorkPorts>,
}

impl Command for WorkFollowGet {
    type Input = WorkInput;
    type Output = WorkFollowing;

    const DESCRIPTOR: CommandDescriptor = CommandDescriptor {
        id: CommandId::new(WORK_FOLLOW_GET),
        title_key: WORK_FOLLOW_GET_TITLE,
        description_key: WORK_FOLLOW_GET_DESCRIPTION,
        shortcut: None,
        read_only: true,
        permission: Permission::Read,
    };

    /// # Errors
    /// `AUTH-401` without the right to read, `PRJ-201` for an unknown project.
    fn execute(&self, request: Request<'_, Self>) -> Result<WorkFollowing, CodedError> {
        access::require(request.principal, Permission::Read)?;
        let project = ProjectId::new(request.input.project);
        self.ports.store.works(project)?;
        Ok(WorkFollowing {
            follow: self.ports.signals.is_followed(project)?,
        })
    }
}

/// Switches the following of the branches of a project. The switch makes the program ask the
/// remote with the credential of the project, so it needs the right `scan`, and it is no MCP tool
/// (ADR 0316).
pub struct WorkFollowSet {
    /// The ports of the command.
    pub ports: Arc<WorkPorts>,
}

impl Command for WorkFollowSet {
    type Input = WorkFollowInput;
    type Output = WorkFollowing;

    const DESCRIPTOR: CommandDescriptor = CommandDescriptor {
        id: CommandId::new(WORK_FOLLOW_SET),
        title_key: WORK_FOLLOW_SET_TITLE,
        description_key: WORK_FOLLOW_SET_DESCRIPTION,
        shortcut: None,
        read_only: false,
        permission: Permission::Scan,
    };

    /// # Errors
    /// `AUTH-401` without the right to scan, `PRJ-201` for an unknown project.
    fn execute(&self, request: Request<'_, Self>) -> Result<WorkFollowing, CodedError> {
        access::require(request.principal, Permission::Scan)?;
        let project = ProjectId::new(request.input.project);
        self.ports.store.works(project)?;
        self.ports
            .signals
            .set_followed(project, request.input.follow)?;
        tracing::info!(
            project = project.get(),
            follow = request.input.follow,
            setting = WORK_FOLLOW_SET
        );
        Ok(WorkFollowing {
            follow: request.input.follow,
        })
    }
}

/// Registers one command; a refusal of the registry is a wiring bug.
fn add<C>(
    registry: &mut codeskimr_application::registry::Registry,
    command: C,
) -> Result<(), CodedError>
where
    C: Command,
    C::Input: serde::de::DeserializeOwned,
{
    registry.register(command).map_err(CodedError::caused_by)
}

/// Registers `work.changes`, `work.task`, `work.since` and `work.seen`, the commands that read what
/// a work did and what the person has seen of it.
///
/// # Errors
/// A coded error if the registry refuses a command.
pub fn register_work_reads(
    registry: &mut codeskimr_application::registry::Registry,
    changes: &Arc<crate::work_changes::WorkChangesPorts>,
    task: &Arc<crate::work_task::WorkTaskPorts>,
) -> Result<(), CodedError> {
    add(
        registry,
        crate::work_since::WorkMarkSeen {
            ports: Arc::clone(changes),
        },
    )?;
    add(
        registry,
        crate::work_since::WorkSince {
            ports: Arc::clone(changes),
        },
    )?;
    add(
        registry,
        crate::work_states::WorkStates {
            store: Arc::clone(&changes.store),
        },
    )?;
    add(
        registry,
        crate::work_changes::WorkChanges {
            ports: Arc::clone(changes),
        },
    )?;
    add(
        registry,
        crate::work_task::WorkTask {
            ports: Arc::clone(task),
        },
    )
}

/// Registers the commands of the area.
///
/// # Errors
/// A coded error if the registry refuses a command.
pub fn register_work(
    registry: &mut codeskimr_application::registry::Registry,
    ports: &Arc<WorkPorts>,
) -> Result<(), CodedError> {
    let ports = || Arc::clone(ports);
    add(registry, WorkList { ports: ports() })?;
    add(registry, WorkResume { ports: ports() })?;
    add(registry, WorkDrop { ports: ports() })?;
    add(registry, WorkFollowGet { ports: ports() })?;
    add(registry, WorkFollowSet { ports: ports() })
}

/// A review for tests: named by `id`, of the snapshots 1 and 2, linked to `work` if given.
#[cfg(test)]
pub(crate) fn sample_review(id: u64, work: Option<codeskimr_domain::ReviewWork>) -> Review {
    use codeskimr_domain::{Author, ReviewName, ReviewScope, SnapshotId, Timestamp};
    let scope = ReviewScope {
        targets: vec![SnapshotId::new(2)],
        target_label: None,
        base_label: None,
        base: SnapshotId::new(1),
    };
    Review {
        id: ReviewId::new(id),
        project: ProjectId::new(1),
        name: ReviewName::new(format!("Review {id}")).unwrap(),
        scope,
        author: Author::new("anna").unwrap(),
        work,
        created: Timestamp(1),
        updated: Timestamp(1),
    }
}

#[cfg(test)]
mod tests {
    use codeskimr_domain::ReviewWork;

    use super::*;

    #[test]
    fn of_two_reviews_of_a_work_only_the_one_that_follows_it_counts() {
        let work = WorkId::new(7);
        let link = |follows| Some(ReviewWork { work, follows });
        let reviews = [
            sample_review(1, link(false)),
            sample_review(
                2,
                Some(ReviewWork {
                    work: WorkId::new(8),
                    follows: true,
                }),
            ),
            sample_review(3, link(true)),
        ];
        assert_eq!(followed_review(&reviews, work), Some(ReviewId::new(3)));
        assert_eq!(followed_review(&reviews[..2], work), None);
    }
}
