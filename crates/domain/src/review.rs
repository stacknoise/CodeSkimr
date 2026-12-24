//! A review of a change: what a person has looked at and what changed again since (ADR 0291).
//!
//! An item is a symbol, or a file for a change that has no symbol. Ticking an item keeps the
//! hashes of its state; a later scan compares them (`Freshness`). A review belongs to the project,
//! not to a snapshot, so retention and the manual deleting of snapshots do not touch it.

use crate::ModelError;
use crate::alert::SymbolBaseline;
use crate::annotation::{AnnotationTarget, Author};
use crate::consts::{
    FRESHNESS_BOTH, FRESHNESS_CONTENT, FRESHNESS_CURRENT, FRESHNESS_GONE, FRESHNESS_SIGNATURE,
    ITEM_STATE_CHECKED, ITEM_STATE_LATER, ITEM_STATE_OPEN, MAX_REVIEW_NAME_CHARS,
    MAX_REVIEW_NOTE_CHARS,
};
use crate::file::{ContentHash, RelativePath};
use crate::project::ProjectId;
use crate::release::one_line;
use crate::snapshot::{SnapshotId, Timestamp};
use crate::vocabulary::{display_as, id_type, labeled_enum};

id_type!(
    /// Identifies a review.
    ReviewId
);

/// The name of a review: trimmed, one line, not empty and at most [`MAX_REVIEW_NAME_CHARS`]
/// characters. Names are unique within a project.
#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct ReviewName(String);

impl ReviewName {
    /// Creates the name from user input.
    ///
    /// # Errors
    /// [`ModelError::EmptyText`], [`ModelError::ControlCharacter`] or [`ModelError::TooLong`].
    pub fn new(value: impl AsRef<str>) -> Result<Self, ModelError> {
        one_line(value.as_ref(), MAX_REVIEW_NAME_CHARS).map(Self)
    }

    /// The name.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

display_as!(ReviewName, value => value.0.as_str());

/// The remark of a person on one item: one line of at most [`MAX_REVIEW_NOTE_CHARS`] characters.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ReviewNote(String);

impl ReviewNote {
    /// Creates the note from user input.
    ///
    /// # Errors
    /// [`ModelError::EmptyText`], [`ModelError::ControlCharacter`] or [`ModelError::TooLong`].
    pub fn new(value: impl AsRef<str>) -> Result<Self, ModelError> {
        one_line(value.as_ref(), MAX_REVIEW_NOTE_CHARS).map(Self)
    }

    /// The note.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

display_as!(ReviewNote, value => value.0.as_str());

labeled_enum!(
    /// What the person did with an item.
    ItemState {
        /// Nobody looked at it yet.
        Open => ITEM_STATE_OPEN,
        /// The person checked it.
        Checked => ITEM_STATE_CHECKED,
        /// The person put it off.
        Later => ITEM_STATE_LATER,
    }
);

labeled_enum!(
    /// How an item compares with the state the person looked at.
    Freshness {
        /// Equal to the state at the tick, or never ticked.
        Current => FRESHNESS_CURRENT,
        /// The content differs: the tick is lost.
        ChangedContent => FRESHNESS_CONTENT,
        /// The signature differs: the tick is lost.
        ChangedSignature => FRESHNESS_SIGNATURE,
        /// Content and signature differ: the tick is lost.
        ChangedBoth => FRESHNESS_BOTH,
        /// The symbol or file no longer exists.
        Gone => FRESHNESS_GONE,
    }
);

impl Freshness {
    /// Whether the item changed after the person looked at it (or is gone): such an item is shown
    /// as "changed again" and is not checked any more.
    #[must_use]
    pub const fn is_changed_again(self) -> bool {
        !matches!(self, Self::Current)
    }
}

/// What an item stands for.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum ItemTarget {
    /// A symbol, named by kind, qualified name and parameter types, as for annotations.
    Symbol(AnnotationTarget),
    /// A file, for a change without symbols (a workflow, a setting, a lock file).
    File(RelativePath),
}

/// What the person saw when they ticked an item: the hashes of the target state.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Seen {
    /// A symbol: content hash, signature hash, lines and complexity.
    Symbol(SymbolBaseline),
    /// A file: its hash.
    File(ContentHash),
}

/// The part of a comparison a review covers: the base and the target snapshots (ADR 0278), and the
/// text that names them, a release or a commit, so the scope stays readable when a snapshot is
/// deleted.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ReviewScope {
    /// The base snapshot.
    pub base: SnapshotId,
    /// The target snapshots, the newest last; at least one.
    pub targets: Vec<SnapshotId>,
    /// The name of the base (a release name or a commit), if it has one.
    pub base_label: Option<String>,
    /// The name of the target (a release name or a commit), if it has one.
    pub target_label: Option<String>,
}

/// One item of a review.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ReviewItem {
    /// What the item stands for.
    pub target: ItemTarget,
    /// What the person did with it.
    pub state: ItemState,
    /// How it compares with the state the person saw.
    pub freshness: Freshness,
    /// What the person saw; `None` for an item that was never ticked.
    pub seen: Option<Seen>,
    /// When the person ticked it.
    pub checked_at: Option<Timestamp>,
    /// Who ticked it (a team server only).
    pub author: Option<Author>,
    /// The remark of the person.
    pub note: Option<ReviewNote>,
}

/// A review: a name, a scope and the state of every item.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Review {
    /// Identity.
    pub id: ReviewId,
    /// The project it belongs to.
    pub project: ProjectId,
    /// Its name.
    pub name: ReviewName,
    /// What it covers.
    pub scope: ReviewScope,
    /// Who made it.
    pub author: Author,
    /// When it was made.
    pub created: Timestamp,
    /// When it was changed last.
    pub updated: Timestamp,
}

/// How far a review is.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Progress {
    /// All items.
    pub total: usize,
    /// Items that are checked and have not changed again.
    pub checked: usize,
    /// Items put off.
    pub later: usize,
    /// Items that changed again (or are gone) since the person looked at them.
    pub changed_again: usize,
}

/// Counts the items of a review by what is left to do.
#[must_use]
pub fn progress(items: &[ReviewItem]) -> Progress {
    let count = |wanted: fn(&ReviewItem) -> bool| items.iter().filter(|item| wanted(item)).count();
    Progress {
        total: items.len(),
        checked: count(|item| {
            item.state == ItemState::Checked && !item.freshness.is_changed_again()
        }),
        later: count(|item| item.state == ItemState::Later),
        changed_again: count(|item| item.freshness.is_changed_again()),
    }
}
