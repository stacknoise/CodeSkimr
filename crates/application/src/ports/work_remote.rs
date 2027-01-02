//! The remote side of the polling of works (ADR 0315; adapter: `codeskimr_source`).

use codeskimr_domain::{BranchPattern, CommitHash, ProjectId, WorkId, WorkName};

use crate::cancel::CancelToken;
use crate::error::CodedError;

/// The fork point of a work: the commit where it left the branch of the project, and whether that
/// commit is only an approximation (the shallow clone held no common commit, so the tip of the
/// project branch stands in).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ForkPoint {
    /// The commit.
    pub commit: CommitHash,
    /// Whether the commit is an approximation.
    pub approximate: bool,
}

/// A branch of the remote and the commit it points to.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RemoteTip {
    /// The name of the branch without `refs/heads/`.
    pub name: WorkName,
    /// The commit the branch points to, in hex.
    pub commit: String,
}

/// How much a listing of the branches of the remote may read.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ListLimits {
    /// The most references the remote may advertise for branches.
    pub max_refs: u32,
    /// The most bytes the names and hashes of these references may take.
    pub max_bytes: u64,
    /// The most seconds the whole listing may take.
    pub seconds: u64,
}

/// How much the fetch of one branch tip may load.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FetchLimits {
    /// The depth of the shallow fetch.
    pub depth: u32,
    /// The most bytes the fetch may load.
    pub max_bytes: u64,
    /// The most seconds the fetch may take.
    pub seconds: u64,
}

/// The work whose branch tip is fetched.
#[derive(Debug, Clone, Copy)]
pub struct FetchTarget<'a> {
    /// The work; its refs take the fetched tip.
    pub work: WorkId,
    /// The name of the branch.
    pub name: &'a WorkName,
}

/// What the polling asks of the remote of a project.
pub trait WorkRemote: Send + Sync {
    /// The branches of the remote of `project` whose names match `pattern`.
    ///
    /// # Errors
    /// `WRK-301` if the remote offers more than the limits allow, or the code of the failure of
    /// the connection (`SRC-...`); a raised `cancel` ends the call.
    fn list_tips(
        &self,
        project: ProjectId,
        pattern: &BranchPattern,
        limits: ListLimits,
        cancel: &CancelToken,
    ) -> Result<Vec<RemoteTip>, CodedError>;

    /// The commit where the work left the branch of the project: the merge base of its tip and
    /// that branch, or the tip of that branch if the shallow clone holds no common commit. `None`
    /// if the clone or a reference is missing.
    ///
    /// # Errors
    /// The code of a cancel, or `WRK-302` for a source without a Git remote.
    fn fork_point(
        &self,
        project: ProjectId,
        work: WorkId,
        name: &WorkName,
        cancel: &CancelToken,
    ) -> Result<Option<ForkPoint>, CodedError>;

    /// Removes the refs that the fetches of an ended work left behind; nothing if there are none.
    ///
    /// # Errors
    /// The code of a cancel, or `WRK-302` for a source without a Git remote.
    fn forget_work(
        &self,
        project: ProjectId,
        work: WorkId,
        cancel: &CancelToken,
    ) -> Result<(), CodedError>;

    /// Fetches the tip of one branch into the refs of the work, never over a ref that exists and
    /// never moving the checkout.
    ///
    /// # Errors
    /// `WRK-301` if the fetch is over its limits, `WRK-302` if the branch is not on the remote,
    /// or the code of the failure of the connection (`SRC-...`).
    fn fetch_tip(
        &self,
        project: ProjectId,
        target: FetchTarget<'_>,
        limits: FetchLimits,
        cancel: &CancelToken,
    ) -> Result<(), CodedError>;
}
