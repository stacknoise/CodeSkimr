//! "Environment changed" (ADR 0315, package 5): a checked item whose own hash is unchanged, but
//! whose direct callee changed its signature or content. The hash over the direct callees is kept
//! at the tick (`ReviewItem::env`) and compared with the hash of the newest state when a review
//! is read. The walk goes `work.env_depth` steps deep (one by default).

use codeskimr_domain::{
    ContentHash, Direction, Freshness, ItemState, ItemTarget, QualifiedName, ReviewItem,
    SnapshotId, UsageQuery,
};

use crate::alerts::observe::baseline_of;
use crate::consts::{REVIEW_ENV_CALLEES, REVIEW_ENV_ITEMS};
use crate::error::CodedError;
use crate::ports::{CodeIndex, ContentDigest, SymbolKey, SymbolStates, UsageIndex};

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
    let mut states = reads.states.states(snapshot, &names)?;
    states.sort_by(|left, right| left.name.cmp(&right.name));
    let mut texts: Vec<String> = Vec::new();
    for state in &states {
        let baseline = baseline_of((reads.states, reads.digest), snapshot, state)?;
        texts.push(state.name.as_str().to_owned());
        texts.push(baseline.content_hash.as_str().to_owned());
        texts.push(baseline.signature_hash.as_str().to_owned());
    }
    let parts: Vec<&str> = texts.iter().map(String::as_str).collect();
    reads.digest.digest(&parts).map(Some)
}

/// Whether the environment of each of `items` changed since it was checked: a checked item that
/// is still current, whose callees hash differs from the one kept at the tick. Only the first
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
            *slot = current.as_ref() != Some(kept);
        }
    }
    Ok(changed)
}
