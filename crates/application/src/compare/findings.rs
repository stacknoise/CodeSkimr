//! Which symbols of a comparison have a finding that the base did not have (ADR 0291).
//!
//! The step after a scan stores the findings of the convention check that the baseline did not
//! hold, per snapshot. A finding is new if the newest target has it and the base has not. If one
//! of the two snapshots was not checked, nothing is compared and no symbol has the reason, which
//! the answer says (`new_finding_checked`): a missing signal is not "no new finding". The places
//! are read once per pair: a review reads the comparison page by page.

use std::collections::HashSet;
use std::sync::{Arc, PoisonError};

use codeskimr_domain::{SnapshotId, SymbolFact};

use super::ScanComparer;
use crate::error::CodedError;
use crate::ports::FindingPlace;

/// The places of the findings that the target has and the base has not; `None` if one of the two
/// snapshots was not checked.
pub(super) type NewPlaces = Option<Arc<HashSet<FindingPlace>>>;

/// The new places of one pair of snapshots.
pub(super) struct FindingsCache {
    base: SnapshotId,
    target: SnapshotId,
    places: NewPlaces,
}

/// The place a finding of the symbol would have.
pub(super) fn place_of(symbol: &SymbolFact) -> FindingPlace {
    FindingPlace::of(symbol.path.as_str(), &symbol.qualified_name)
}

impl ScanComparer {
    /// The places of the new findings between `base` and the newest target, read again only for
    /// another pair.
    pub(super) fn findings_between(
        &self,
        base: SnapshotId,
        target: SnapshotId,
    ) -> Result<NewPlaces, CodedError> {
        let mut cache = self
            .findings_cache
            .lock()
            .unwrap_or_else(PoisonError::into_inner);
        let same = |held: &FindingsCache| held.base == base && held.target == target;
        if let Some(held) = cache.as_ref().filter(|held| same(held)) {
            return Ok(held.places.clone());
        }
        let found = &self.ports.findings;
        let places = match (found.places(base)?, found.places(target)?) {
            (Some(before), Some(after)) => {
                Some(Arc::new(after.difference(&before).cloned().collect()))
            }
            _ => None,
        };
        *cache = Some(FindingsCache {
            base,
            target,
            places: places.clone(),
        });
        Ok(places)
    }
}
