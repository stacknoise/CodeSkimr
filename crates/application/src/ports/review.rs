//! Reviews of a change: what a person has looked at (ADR 0291; adapter: `codeskimr_storage`).

use codeskimr_domain::{
    Author, ContentHash, Freshness, ItemState, ItemTarget, ProjectId, RelativePath, Review,
    ReviewId, ReviewItem, ReviewName, ReviewNote, ReviewScope, Seen, SnapshotId, Timestamp,
};

use crate::error::CodedError;

/// A review to make: its name and scope and the items it starts with, all open.
#[derive(Debug, Clone)]
pub struct NewReview {
    /// The project it belongs to.
    pub project: ProjectId,
    /// Its name, unique within the project.
    pub name: ReviewName,
    /// What it covers.
    pub scope: ReviewScope,
    /// Who makes it.
    pub author: Author,
    /// The symbols and files to look at, in the order of the review; one listed twice counts once.
    pub items: Vec<ItemTarget>,
    /// The time of the request.
    pub now: Timestamp,
}

/// A new scope for a review that exists: the items of the new scope that the review does not have
/// yet are added open; the items it has stay as they are, with their ticks and notes, also those
/// that are not in the new scope.
#[derive(Debug, Clone)]
pub struct ScopeChange {
    /// The new scope.
    pub scope: ReviewScope,
    /// The symbols and files of the new scope, in the order of the review.
    pub items: Vec<ItemTarget>,
    /// The time of the request.
    pub now: Timestamp,
}

/// What a person did with one item.
#[derive(Debug, Clone)]
pub struct ItemChange {
    /// The item.
    pub target: ItemTarget,
    /// The new state.
    pub state: ItemState,
    /// How the item compares with the state the person saw; `Current` for a new tick.
    pub freshness: Freshness,
    /// What the person saw; `None` takes the hashes away (an item that is open again).
    pub seen: Option<Seen>,
    /// Who did it (a team server only).
    pub author: Option<Author>,
    /// The remark of the person.
    pub note: Option<ReviewNote>,
    /// The time of the request.
    pub now: Timestamp,
}

/// A review with its items.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ReviewDetail {
    /// The review.
    pub review: Review,
    /// Its items in the order of the review.
    pub items: Vec<ReviewItem>,
}

/// Reads and writes the reviews of one project. A review belongs to the project, not to a
/// snapshot, so scans and the retention of snapshots do not touch it.
pub trait ReviewStore: Send + Sync {
    /// Makes a review with its items, all open.
    ///
    /// # Errors
    /// `PRJ-201` if the project does not exist, `RVW-101` if the scope has no target or a target
    /// that is not newer than the base, `RVW-301` if another review has the name, otherwise a coded failure of the `STO` group.
    fn create_review(&self, new: &NewReview) -> Result<ReviewDetail, CodedError>;

    /// The reviews of a project, newest first, without their items.
    ///
    /// # Errors
    /// `PRJ-201` if the project does not exist, otherwise a coded failure of the `STO` group.
    fn reviews(&self, project: ProjectId) -> Result<Vec<Review>, CodedError>;

    /// One review with its items.
    ///
    /// # Errors
    /// `PRJ-201` if the project does not exist, `RVW-201` if it has no such review.
    fn review(&self, project: ProjectId, id: ReviewId) -> Result<ReviewDetail, CodedError>;

    /// Sets what the person did with an item and marks the review as changed.
    ///
    /// # Errors
    /// `PRJ-201` if the project does not exist, `RVW-201` if it has no such review, `RVW-202` if
    /// the review has no such item.
    fn change_item(
        &self,
        project: ProjectId,
        id: ReviewId,
        change: &ItemChange,
    ) -> Result<(), CodedError>;

    /// Gives a review another scope (ADR 0291): the items of the new scope that it does not have
    /// are added open, every item it has stays with its state and note, and the review is marked as
    /// changed.
    ///
    /// # Errors
    /// `PRJ-201` if the project does not exist, `RVW-201` if it has no such review, `RVW-101` if
    /// the scope has no target or a target that is not newer than the base.
    fn change_scope(
        &self,
        project: ProjectId,
        id: ReviewId,
        change: &ScopeChange,
    ) -> Result<ReviewDetail, CodedError>;

    /// Deletes a review with its items.
    ///
    /// # Errors
    /// `PRJ-201` if the project does not exist, `RVW-201` if it has no such review.
    fn delete_review(&self, project: ProjectId, id: ReviewId) -> Result<(), CodedError>;
}

/// What the files of a snapshot look like, for the items of a review that stand for a file.
pub trait FileHashes: Send + Sync {
    /// The content hash of each of `paths` in `snapshot`, in the order given; `None` for a file the
    /// snapshot does not have.
    ///
    /// # Errors
    /// A coded failure of the `STO` group.
    fn file_hashes(
        &self,
        snapshot: SnapshotId,
        paths: &[RelativePath],
    ) -> Result<Vec<Option<ContentHash>>, CodedError>;
}
