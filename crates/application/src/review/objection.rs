//! Objecting to an item of a review (ADR 0315, package 5). An objection and a tick exclude each
//! other: objecting to a checked item makes it open again, and checking an item takes its
//! objection away. An objected item is not counted as checked. When a later state changes the
//! objected symbol, the objection shows as "improved" and the item returns to the queue.

use codeskimr_domain::{
    Author, Freshness, ItemState, ItemTarget, Objection, ObjectionKind, ObjectionReason, ProjectId,
    ReviewId, ReviewItem, ReviewNote, SnapshotId, Timestamp,
};

use crate::error::CodedError;
use crate::ports::{ItemChange, ReviewObjections, ReviewStore};
use crate::review::{ReviewReads, Tick, current_state, freshness_of, set_state};
use codeskimr_codes::ErrorCode;

/// What a person objects to, and why.
#[derive(Debug, Clone)]
pub struct Objecting {
    /// The project.
    pub project: ProjectId,
    /// The review.
    pub review: ReviewId,
    /// The item.
    pub target: ItemTarget,
    /// The kind, from the fixed list.
    pub kind: ObjectionKind,
    /// What the person typed.
    pub reason: ObjectionReason,
    /// Who objects (a team server only).
    pub author: Option<Author>,
    /// The time of the request.
    pub now: Timestamp,
}

/// An objection with how its item looks now.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ObjectionView {
    /// The item.
    pub target: ItemTarget,
    /// The objection.
    pub objection: Objection,
    /// Whether the symbol or file changed since the person objected.
    pub improved: bool,
}

fn item_of(
    store: &dyn ReviewStore,
    project: ProjectId,
    review: ReviewId,
    target: &ItemTarget,
) -> Result<ReviewItem, CodedError> {
    store
        .review(project, review)?
        .items
        .into_iter()
        .find(|item| &item.target == target)
        .ok_or_else(|| CodedError::new(ErrorCode::ReviewItemNotFound))
}

/// Sets the objection to an item, with what the item looks like in `snapshot`. A checked item is
/// open again, its remark stays.
///
/// # Errors
/// `PRJ-201`, `RVW-201`, `RVW-202`, or a coded failure of the `STO` group.
pub fn object(
    (reads, store, objections): (ReviewReads<'_>, &dyn ReviewStore, &dyn ReviewObjections),
    snapshot: SnapshotId,
    objecting: Objecting,
) -> Result<(), CodedError> {
    let item = item_of(
        store,
        objecting.project,
        objecting.review,
        &objecting.target,
    )?;
    if item.state == ItemState::Checked {
        reopen(store, &objecting, item.note)?;
    }
    let seen = current_state(reads, snapshot, &[&objecting.target])?
        .into_iter()
        .next()
        .flatten();
    objections.object(
        objecting.project,
        objecting.review,
        &objecting.target,
        &Objection {
            kind: objecting.kind,
            reason: objecting.reason,
            seen,
            author: objecting.author,
            created: objecting.now,
        },
    )
}

/// Makes a checked item open again; its remark stays.
fn reopen(
    store: &dyn ReviewStore,
    objecting: &Objecting,
    note: Option<ReviewNote>,
) -> Result<(), CodedError> {
    store.change_item(
        objecting.project,
        objecting.review,
        &ItemChange {
            target: objecting.target.clone(),
            state: ItemState::Open,
            freshness: Freshness::Current,
            seen: None,
            env: None,
            author: objecting.author.clone(),
            note,
            now: objecting.now,
        },
    )
}

/// Takes the objection to an item away; an item without one stays as it is.
///
/// # Errors
/// `PRJ-201`, `RVW-201`, `RVW-202` if the review has no such item, or a coded failure of the
/// `STO` group.
pub fn withdraw(
    (store, objections): (&dyn ReviewStore, &dyn ReviewObjections),
    (project, review): (ProjectId, ReviewId),
    target: &ItemTarget,
    now: Timestamp,
) -> Result<(), CodedError> {
    item_of(store, project, review, target)?;
    objections.withdraw(project, review, target, now)
}

/// Sets the state of an item like [`set_state`], and takes the objection to it away when the item
/// is checked.
///
/// # Errors
/// As [`set_state`].
pub fn set_state_clearing(
    (reads, store, objections): (ReviewReads<'_>, &dyn ReviewStore, &dyn ReviewObjections),
    snapshot: SnapshotId,
    tick: Tick,
) -> Result<ReviewItem, CodedError> {
    let (project, review, target, checked, now) = (
        tick.project,
        tick.review,
        tick.target.clone(),
        tick.state == ItemState::Checked,
        tick.now,
    );
    let item = set_state(reads, store, snapshot, tick)?;
    if checked {
        objections.withdraw(project, review, &target, now)?;
    }
    Ok(item)
}

/// The objections of a review with whether each item changed since, compared with `snapshot`.
///
/// # Errors
/// `PRJ-201`, `RVW-201`, or a coded failure of the `STO` group.
pub fn views(
    reads: ReviewReads<'_>,
    objections: &dyn ReviewObjections,
    (project, review): (ProjectId, ReviewId),
    snapshot: SnapshotId,
) -> Result<Vec<ObjectionView>, CodedError> {
    let found = objections.objections(project, review)?;
    let targets: Vec<&ItemTarget> = found.iter().map(|(target, _)| target).collect();
    let now = current_state(reads, snapshot, &targets)?;
    Ok(found
        .into_iter()
        .zip(now)
        .map(|((target, objection), state)| {
            let improved = objection.seen.is_some()
                && state.is_some()
                && freshness_of(objection.seen.as_ref(), state.as_ref()) != Freshness::Current;
            ObjectionView {
                target,
                objection,
                improved,
            }
        })
        .collect())
}
