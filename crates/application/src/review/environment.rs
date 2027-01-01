//! "Environment changed" (ADR 0315, package 5): a checked item whose own hash is unchanged, but
//! whose direct callee changed its signature or content. The hash over the direct callees is kept
//! at the tick (`ReviewItem::env`) and compared with the hash of the newest state when a review
//! is read. The walk goes `work.env_depth` steps deep (one by default).

use codeskimr_domain::{
    ContentHash, Direction, Freshness, ItemState, ItemTarget, QualifiedName, ReviewItem,
    SnapshotId, UsageQuery,
};

use crate::alerts::observe::baseline_of;
use crate::consts::{REVIEW_ENV_CALLEES, REVIEW_ENV_DEPTH_SEPARATOR, REVIEW_ENV_ITEMS};
use crate::error::CodedError;
use crate::ports::{CodeIndex, ContentDigest, SymbolKey, SymbolStates, UsageIndex};
use codeskimr_codes::ErrorCode;

/// What the hash over the callees is read from.
#[derive(Clone, Copy)]
pub struct EnvironmentReads<'a> {
    /// The symbols of a snapshot by name.
    pub code: &'a dyn CodeIndex,
    /// The references of a snapshot.
    pub usages: &'a dyn UsageIndex,
    /// The hashes of a symbol.
    pub states: &'a dyn SymbolStates,
    /// The hashing.
    pub digest: &'a dyn ContentDigest,
    /// How many steps of callees count (`work.env_depth`).
    pub depth: u32,
}

/// The hash over the direct callees of each of `targets` in `snapshot`, in the order given. `None`
/// for a file, for a symbol the snapshot does not have and for one that calls nothing.
///
/// # Errors
/// A coded failure of the `STO` group, or of the digest.
pub fn environment_of(
    reads: EnvironmentReads<'_>,
    snapshot: SnapshotId,
    targets: &[&ItemTarget],
) -> Result<Vec<Option<ContentHash>>, CodedError> {
    targets
        .iter()
        .map(|target| match target {
            ItemTarget::Symbol(symbol) => one(reads, snapshot, &symbol.name),
            ItemTarget::File(_) => Ok(None),
        })
        .collect()
}

fn one(
    reads: EnvironmentReads<'_>,
    snapshot: SnapshotId,
    name: &QualifiedName,
) -> Result<Option<ContentHash>, CodedError> {
    let Some(found) = reads
        .code
        .symbol(snapshot, &SymbolKey::Qualified(name.clone()))?
    else {
        return Ok(None);
    };
    let query = UsageQuery {
        symbol: found.symbol.id,
        direction: Direction::Outgoing,
        depth: reads.depth,
        include_tests: false,
    };
    let page = reads.usages.usages(snapshot, &query, REVIEW_ENV_CALLEES)?;
    let mut names: Vec<QualifiedName> = page
        .entries
        .iter()
        .map(|entry| entry.to.qualified_name.clone())
        .collect();
    names.sort();
    names.dedup();
    if names.is_empty() {
        return Ok(None);
    }
    hash_of(reads, snapshot, &names).map(Some)
}

/// The hash over the state of each of `names`, with the depth in front.
fn hash_of(
    reads: EnvironmentReads<'_>,
    snapshot: SnapshotId,
    names: &[QualifiedName],
) -> Result<ContentHash, CodedError> {
    let mut states = reads.states.states(snapshot, names)?;
    states.sort_by(|left, right| left.name.cmp(&right.name));
    let mut texts: Vec<String> = Vec::new();
    for state in &states {
        let baseline = baseline_of((reads.states, reads.digest), snapshot, state)?;
        texts.push(state.name.as_str().to_owned());
        texts.push(baseline.content_hash.as_str().to_owned());
        texts.push(baseline.signature_hash.as_str().to_owned());
    }
    let parts: Vec<&str> = texts.iter().map(String::as_str).collect();
    let hash = reads.digest.digest(&parts)?;
    with_depth(reads.depth, &hash)
}

/// The hash with the depth it was made at in front, so that a change of `work.env_depth` is not
/// mistaken for a change of the code.
fn with_depth(depth: u32, hash: &ContentHash) -> Result<ContentHash, CodedError> {
    let mut text = depth.to_string();
    text.push(REVIEW_ENV_DEPTH_SEPARATOR);
    text.push_str(hash.as_str());
    ContentHash::new(text).map_err(|_| CodedError::new(ErrorCode::RequestInvalid))
}

/// The depth a kept hash was made at; `None` for a value without one.
fn depth_of(kept: &ContentHash) -> Option<u32> {
    kept.as_str()
        .split_once(REVIEW_ENV_DEPTH_SEPARATOR)
        .and_then(|(depth, _)| depth.parse().ok())
}

/// Whether the environment of each of `items` changed since it was checked: a checked item that
/// is still current, whose callees hash differs from the one kept at the tick, unless that was made
/// at another depth (`work.env_depth` changed since). Only the first
/// `REVIEW_ENV_ITEMS` such items are read; the others count as unchanged.
///
/// # Errors
/// A coded failure of the `STO` group, or of the digest.
pub fn changed_environments(
    reads: EnvironmentReads<'_>,
    snapshot: SnapshotId,
    items: &[ReviewItem],
) -> Result<Vec<bool>, CodedError> {
    let mut changed = vec![false; items.len()];
    let due: Vec<(usize, &ReviewItem, &ContentHash)> = items
        .iter()
        .enumerate()
        .filter(|(_, item)| {
            item.state == ItemState::Checked && item.freshness == Freshness::Current
        })
        .filter_map(|(index, item)| item.env.as_ref().map(|env| (index, item, env)))
        .take(REVIEW_ENV_ITEMS)
        .collect();
    let targets: Vec<&ItemTarget> = due.iter().map(|(_, item, _)| &item.target).collect();
    let now = environment_of(reads, snapshot, &targets)?;
    for ((index, _, kept), current) in due.into_iter().zip(now) {
        if let Some(slot) = changed.get_mut(index) {
            *slot = depth_of(kept) == Some(reads.depth) && current.as_ref() != Some(kept);
        }
    }
    Ok(changed)
}

#[cfg(test)]
mod tests {
    use super::*;

    const DEPTH_ONE: u32 = 1;
    const DEPTH_TWO: u32 = 2;

    #[test]
    fn a_kept_hash_tells_the_depth_it_was_made_at() {
        let hash = ContentHash::new("abc").unwrap();
        let kept = with_depth(DEPTH_TWO, &hash).unwrap();
        assert_eq!(depth_of(&kept), Some(DEPTH_TWO));
        assert_ne!(depth_of(&kept), Some(DEPTH_ONE));
    }

    #[test]
    fn a_kept_value_without_a_depth_is_never_read_as_one() {
        assert_eq!(depth_of(&ContentHash::new("abc").unwrap()), None);
    }
}
