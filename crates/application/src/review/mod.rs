//! The rules of a review (ADR 0291): what a person did with an item stays valid only while the
//! item looks as it did at the tick. The newest snapshot of the project is the state it is
//! compared with, so a scan after the tick shows an item as "changed again" without any further
//! mechanism, and nothing is written when a review is read.
//!
//! The rules in short:
//! - **A tick keeps what the person saw**: the hashes of the symbol or file at the newest snapshot.
//! - **Changed again means content or signature differs**, the same rule as the alerts of critical
//!   symbols (`alerts::compare`); a change of layout alone changes nothing.
//! - **A symbol or file that is gone** is shown as gone, never as checked.
//! - **A tick of a gone item stays gone**, even if the symbol comes back, until it is ticked again.
//! - **An item that was never ticked** has nothing to compare and is always current.

pub mod code;
pub mod environment;
pub mod levels_cache;
pub mod objection;
pub mod start;

use std::sync::Arc;

use codeskimr_codes::ErrorCode;
use codeskimr_domain::{
    AlertChange, AnnotationTarget, Author, ContentHash, Freshness, ItemState, ItemTarget, Progress,
    ProjectId, RelativePath, ReviewId, ReviewItem, ReviewNote, Seen, SnapshotId, Timestamp,
    progress,
};

use crate::alerts::compare::differences;
use crate::alerts::observe::current_baselines;
use crate::error::CodedError;
use crate::ports::{
    ContentDigest, FileHashes, ItemChange, ReviewDetail, ReviewStore, SymbolStates,
};

/// What the rules read besides the store of reviews.
#[derive(Clone, Copy)]
pub struct ReviewReads<'a> {
    /// The symbols of a snapshot.
    pub states: &'a dyn SymbolStates,
    /// The hashing of the baselines.
    pub digest: &'a dyn ContentDigest,
    /// The files of a snapshot.
    pub files: &'a dyn FileHashes,
}

/// What reading a review needs, in one piece for the surfaces that only read (MCP).
#[derive(Clone)]
pub struct ReviewReaders {
    /// The reviews.
    pub store: Arc<dyn ReviewStore>,
    /// The symbols of a snapshot.
    pub states: Arc<dyn SymbolStates>,
    /// The files of a snapshot.
    pub files: Arc<dyn FileHashes>,
    /// The hashing of the baselines.
    pub digest: Arc<dyn ContentDigest>,
}

impl ReviewReaders {
    /// The readers over one store that is the reviews, the symbols and the files, with the digest
    /// that hashes the baselines.
    #[must_use]
    pub fn over<S>(store: &Arc<S>, digest: Arc<dyn ContentDigest>) -> Self
    where
        S: ReviewStore + SymbolStates + FileHashes + 'static,
    {
        Self {
            store: store.clone(),
            states: store.clone(),
            files: store.clone(),
            digest,
        }
    }

    /// A review with the freshness of its items against `snapshot`; see [`view`].
    ///
    /// # Errors
    /// `PRJ-201`, `RVW-201`, or a coded failure of the `STO` group.
    pub fn view(
        &self,
        (project, id): (ProjectId, ReviewId),
        snapshot: SnapshotId,
    ) -> Result<ReviewView, CodedError> {
        let reads = ReviewReads {
            states: self.states.as_ref(),
            digest: self.digest.as_ref(),
            files: self.files.as_ref(),
        };
        view(reads, self.store.as_ref(), (project, id), snapshot)
    }
}

/// A review as it looks in the newest snapshot.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ReviewView {
    /// The review with its items, their freshness brought up to date.
    pub detail: ReviewDetail,
    /// How far it is.
    pub progress: Progress,
    /// The snapshot the items were compared with.
    pub snapshot: SnapshotId,
}

/// What each of `targets` looks like in `snapshot`, in the order given; `None` for one that the
/// snapshot does not have.
///
/// # Errors
/// A coded failure of the `STO` group, or of the digest.
pub fn current_state(
    reads: ReviewReads<'_>,
    snapshot: SnapshotId,
    targets: &[&ItemTarget],
) -> Result<Vec<Option<Seen>>, CodedError> {
    let symbols: Vec<&AnnotationTarget> = targets
        .iter()
        .filter_map(|target| match target {
            ItemTarget::Symbol(symbol) => Some(symbol),
            ItemTarget::File(_) => None,
        })
        .collect();
    let paths: Vec<RelativePath> = targets
        .iter()
        .filter_map(|target| match target {
            ItemTarget::File(path) => Some(path.clone()),
            ItemTarget::Symbol(_) => None,
        })
        .collect();
    let mut baselines =
        current_baselines((reads.states, reads.digest), snapshot, &symbols)?.into_iter();
    let mut hashes = reads.files.file_hashes(snapshot, &paths)?.into_iter();
    Ok(targets
        .iter()
        .map(|target| match target {
            ItemTarget::Symbol(_) => baselines.next().flatten().map(Seen::Symbol),
            ItemTarget::File(_) => hashes.next().flatten().map(Seen::File),
        })
        .collect())
}

/// How an item compares with the state the person saw. Without a tick there is nothing to compare.
#[must_use]
pub fn freshness_of(seen: Option<&Seen>, now: Option<&Seen>) -> Freshness {
    let Some(seen) = seen else {
        return Freshness::Current;
    };
    let Some(now) = now else {
        return Freshness::Gone;
    };
    let changes = match (seen, now) {
        (Seen::Symbol(before), Seen::Symbol(after)) => differences(before, after),
        (Seen::File(before), Seen::File(after)) if before != after => vec![AlertChange::Content],
        _ => Vec::new(),
    };
    let content = changes.contains(&AlertChange::Content);
    let signature = changes.contains(&AlertChange::Signature);
    match (content, signature) {
        (true, true) => Freshness::ChangedBoth,
        (true, false) => Freshness::ChangedContent,
        (false, true) => Freshness::ChangedSignature,
        (false, false) => Freshness::Current,
    }
}

/// A review with the freshness of every item compared with `snapshot`, the newest one of the
/// project. A review exists only after a scan, so there is always one.
///
/// # Errors
/// `PRJ-201`, `RVW-201`, or a coded failure of the `STO` group.
pub fn view(
    reads: ReviewReads<'_>,
    store: &dyn ReviewStore,
    (project, id): (ProjectId, ReviewId),
    snapshot: SnapshotId,
) -> Result<ReviewView, CodedError> {
    let mut detail = store.review(project, id)?;
    let mut ticked: Vec<&mut ReviewItem> = detail
        .items
        .iter_mut()
        .filter(|item| item.seen.is_some())
        .collect();
    let targets: Vec<&ItemTarget> = ticked.iter().map(|item| &item.target).collect();
    let now = current_state(reads, snapshot, &targets)?;
    for (item, state) in ticked.iter_mut().zip(now) {
        item.freshness = freshness_of(item.seen.as_ref(), state.as_ref());
    }
    let progress = progress(&detail.items);
    Ok(ReviewView {
        detail,
        progress,
        snapshot,
    })
}

/// What a person wants to do with one item.
#[derive(Debug, Clone)]
pub struct Tick {
    /// The project.
    pub project: ProjectId,
    /// The review.
    pub review: ReviewId,
    /// The item.
    pub target: ItemTarget,
    /// The new state.
    pub state: ItemState,
    /// The remark of the person.
    pub note: Option<ReviewNote>,
    /// The hash over the direct callees at the newest snapshot, kept with a tick to find out
    /// later that the environment changed (`environment::environment_of`); `None` if there is
    /// none or the caller does not keep it.
    pub env: Option<ContentHash>,
    /// Who does it (a team server only).
    pub author: Option<Author>,
    /// The time of the request.
    pub now: Timestamp,
}

/// Sets what the person did with an item. A tick takes over what the item looks like in the
/// `snapshot`, the newest of the project; an item that is open again or put off forgets it.
///
/// # Errors
/// `PRJ-201`, `RVW-201`, `RVW-202`, or a coded failure of the `STO` group.
pub fn set_state(
    reads: ReviewReads<'_>,
    store: &dyn ReviewStore,
    snapshot: SnapshotId,
    tick: Tick,
) -> Result<ReviewItem, CodedError> {
    let seen = match tick.state {
        ItemState::Checked => current_state(reads, snapshot, &[&tick.target])?
            .into_iter()
            .next()
            .flatten(),
        ItemState::Open | ItemState::Later => None,
    };
    let freshness = if tick.state == ItemState::Checked && seen.is_none() {
        Freshness::Gone
    } else {
        Freshness::Current
    };
    store.change_item(
        tick.project,
        tick.review,
        &ItemChange {
            target: tick.target.clone(),
            state: tick.state,
            freshness,
            seen,
            env: tick.env.filter(|_| tick.state == ItemState::Checked),
            author: tick.author,
            note: tick.note,
            now: tick.now,
        },
    )?;
    let detail = store.review(tick.project, tick.review)?;
    detail
        .items
        .into_iter()
        .find(|item| item.target == tick.target)
        .ok_or_else(|| CodedError::new(ErrorCode::ReviewItemNotFound))
}
