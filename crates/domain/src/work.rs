//! A piece of work that an agent does: a branch or a folder that a person follows (ADR 0315).
//!
//! A work belongs to the project, not to a snapshot. Its states are base snapshots that carry the
//! id of the work, so the history of the project does not see them (ADR 0305). The task text is
//! text of an agent or a person and is never trusted: it is shown, never run and never put into an
//! AI prompt.

use crate::ModelError;
use crate::consts::{
    MAX_WORK_NAME_CHARS, PLAN_STATE_APPROVED, PLAN_STATE_CHANGES_REQUESTED, PLAN_STATE_WAITING,
    PLAN_STATE_WAITING_AFTER_APPROVAL, TASK_SOURCE_AGENT, TASK_SOURCE_FILE, TASK_SOURCE_PERSON,
    WORK_DEBUG_HAS_TASK, WORK_DEBUG_ID, WORK_DEBUG_KIND, WORK_DEBUG_NAME, WORK_DEBUG_PHASE,
    WORK_DEBUG_PROJECT, WORK_KIND_BRANCH, WORK_KIND_FOLDER, WORK_PHASE_DONE, WORK_PHASE_DROPPED,
    WORK_PHASE_PLAN, WORK_PHASE_REVIEW, WORK_PHASE_WORK,
};
use crate::project::ProjectId;
use crate::release::one_line;
use crate::snapshot::{CommitHash, Timestamp};
use crate::vocabulary::{bounded_text_type, display_as, id_type, labeled_enum};

id_type!(
    /// Identifies a work.
    WorkId
);

/// The name of a work: the name of the branch or the path of the folder, trimmed, one line, not
/// empty and at most [`MAX_WORK_NAME_CHARS`] characters. A name is unique per project and kind.
#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct WorkName(String);

impl WorkName {
    /// Creates the name.
    ///
    /// # Errors
    /// [`ModelError::EmptyText`], [`ModelError::ControlCharacter`] or [`ModelError::TooLong`].
    pub fn new(value: impl AsRef<str>) -> Result<Self, ModelError> {
        one_line(value.as_ref(), MAX_WORK_NAME_CHARS).map(Self)
    }

    /// The name.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

display_as!(WorkName, value => value.0.as_str());

bounded_text_type!(
    /// The task of a work (limit: `work.task_chars`). Text of an agent or a person, never trusted.
    WorkTask
);

labeled_enum!(
    /// What is followed.
    WorkKind {
        /// A branch of the Git project.
        Branch => WORK_KIND_BRANCH,
        /// A folder on this machine.
        Folder => WORK_KIND_FOLDER,
    }
);

labeled_enum!(
    /// How far a work is.
    WorkPhase {
        /// The agent has named its plan and waits for the person.
        Plan => WORK_PHASE_PLAN,
        /// The agent writes.
        Work => WORK_PHASE_WORK,
        /// The person reviews.
        Review => WORK_PHASE_REVIEW,
        /// The work is merged.
        Done => WORK_PHASE_DONE,
        /// The work ended without a merge.
        Dropped => WORK_PHASE_DROPPED,
    }
);

impl WorkPhase {
    /// Whether the work has ended: its states run out after their retention.
    #[must_use]
    pub const fn is_ended(self) -> bool {
        matches!(self, Self::Done | Self::Dropped)
    }
}

labeled_enum!(
    /// Where the plan of an agent stands (ADR 0317).
    PlanState {
        /// The person has not decided on this version.
        Waiting => PLAN_STATE_WAITING,
        /// The person has not decided on this version, but approved an earlier one: the plan
        /// changed after an approval, so the approval does not hold.
        WaitingAfterApproval => PLAN_STATE_WAITING_AFTER_APPROVAL,
        /// The person approved this version.
        Approved => PLAN_STATE_APPROVED,
        /// The person asked for changes to this version.
        ChangesRequested => PLAN_STATE_CHANGES_REQUESTED,
    }
);

impl PlanState {
    /// Whether the person has decided (approved or asked for changes).
    #[must_use]
    pub const fn is_decided(self) -> bool {
        matches!(self, Self::Approved | Self::ChangesRequested)
    }
}

labeled_enum!(
    /// Where the task text of a work came from.
    TaskSource {
        /// A file in the branch.
        File => TASK_SOURCE_FILE,
        /// A person typed it.
        Person => TASK_SOURCE_PERSON,
        /// An agent wrote it, through MCP.
        Agent => TASK_SOURCE_AGENT,
    }
);

/// A work of a project.
#[derive(Clone, PartialEq, Eq)]
pub struct Work {
    /// Identity.
    pub id: WorkId,
    /// The project it belongs to.
    pub project: ProjectId,
    /// What is followed.
    pub kind: WorkKind,
    /// The branch name or the folder path.
    pub name: WorkName,
    /// How far it is.
    pub phase: WorkPhase,
    /// The commit where it left the branch of the project, if it is known.
    pub fork_commit: Option<CommitHash>,
    /// The task and where it came from.
    pub task: Option<(WorkTask, TaskSource)>,
    /// When it was first seen.
    pub created: Timestamp,
    /// When it changed last.
    pub updated: Timestamp,
    /// When it ended (merged or dropped).
    pub ended: Option<Timestamp>,
    /// The tip of the branch it ended on, if it is known (ADR 0315, addendum on reused names).
    pub end_commit: Option<CommitHash>,
}

/// The task text is untrusted text of an agent or a person: it never reaches a log through
/// `Debug`.
impl std::fmt::Debug for Work {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct(WORK_DEBUG_NAME)
            .field(WORK_DEBUG_ID, &self.id)
            .field(WORK_DEBUG_PROJECT, &self.project)
            .field(WORK_DEBUG_KIND, &self.kind)
            .field(WORK_DEBUG_PHASE, &self.phase)
            .field(WORK_DEBUG_HAS_TASK, &self.task.is_some())
            .finish_non_exhaustive()
    }
}
