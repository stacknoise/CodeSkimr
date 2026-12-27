//! The levels of a review, kept between two calls of `review.levels` (ADR 0291, stage 2).
//!
//! Reading the levels walks every page of the comparison with the usages, as making the review
//! does. The working mode asks for them whenever it opens, so the answer is kept for one review as
//! long as nothing changes that the levels are read from: the scope of the review and the
//! snapshots of the project. A new scan changes the hot files and the open usages, a deleted
//! snapshot makes the comparison fail with `CMP-201`; both change the list of snapshots, so the
//! levels are read afresh then. A critical mark set in between shows with the next scan.

use std::collections::HashMap;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use codeskimr_domain::{ProjectId, ReviewId, ReviewScope, SnapshotId};

use super::start::Leveled;
use crate::error::CodedError;

/// What a set of levels was read for.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LevelsKey {
    /// The scope of the review.
    pub scope: ReviewScope,
    /// The snapshots of the project that were kept when the levels were read.
    pub snapshots: Vec<SnapshotId>,
}

/// The levels of a review with what they were read for.
type Held = (LevelsKey, Arc<Vec<Leveled>>);

/// The levels of the reviews that were read last, one set per review (project and review id).
#[derive(Default)]
pub struct LevelsCache {
    held: Mutex<HashMap<(u64, u64), Held>>,
}

impl LevelsCache {
    /// The levels held for the review if they were read for `key`; otherwise what `read` gives,
    /// which is kept for the next call. A failed read keeps nothing.
    ///
    /// # Errors
    /// What `read` fails with.
    pub fn get_or_read(
        &self,
        (project, review): (ProjectId, ReviewId),
        key: LevelsKey,
        read: impl FnOnce() -> Result<Vec<Leveled>, CodedError>,
    ) -> Result<Arc<Vec<Leveled>>, CodedError> {
        let slot = (project.get(), review.get());
        if let Some((held, levels)) = self.lock().get(&slot)
            && *held == key
        {
            return Ok(levels.clone());
        }
        let levels = Arc::new(read()?);
        self.lock().insert(slot, (key, levels.clone()));
        Ok(levels)
    }

    fn lock(&self) -> MutexGuard<'_, HashMap<(u64, u64), Held>> {
        self.held.lock().unwrap_or_else(PoisonError::into_inner)
    }
}
