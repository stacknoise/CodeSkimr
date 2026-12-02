//! How many occurrences level 1 could not narrow down to one target (`RES-301`).

use std::collections::HashMap;

use codeskimr_domain::{Confidence, FileId, Reference, Span, SymbolId};

/// The number of occurrences that have several unchecked targets. One occurrence is counted once,
/// however many targets it has, so the number tells how many places are uncertain.
#[must_use]
pub fn ambiguous_occurrences<'a>(references: impl Iterator<Item = &'a Reference>) -> u64 {
    let mut targets: HashMap<(FileId, Span), u64> = HashMap::new();
    for reference in references.filter(|r| !r.verified && r.confidence == Confidence::Probable) {
        *targets.entry((reference.file, reference.span)).or_default() += 1;
    }
    let several = targets.values().filter(|count| **count > 1).count();
    u64::try_from(several).unwrap_or(u64::MAX)
}

/// What the ambiguous places look like (`RES-301`): how many there are, how large their share is
/// among all places that refer to a symbol, and which names they are about.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct AmbiguityProfile {
    /// Places that have several unchecked targets.
    pub places: u64,
    /// All places that refer to a symbol (one reference for each place and target counts once).
    pub total: u64,
    /// The names that are ambiguous at most places, most frequent first, at most `top` of them.
    pub names: Vec<String>,
}

/// Describes the ambiguous places of `references`. A place is named by its first target
/// (smallest id), looked up with `name_of`; a place whose target `name_of` does not know has no
/// name. At most `top` names are returned, most frequent first, equal counts in name order.
pub fn ambiguity_profile<'a>(
    references: impl Iterator<Item = &'a Reference>,
    name_of: impl Fn(SymbolId) -> Option<String>,
    top: usize,
) -> AmbiguityProfile {
    let mut rows = 0_u64;
    let mut targets: HashMap<(FileId, Span), Vec<SymbolId>> = HashMap::new();
    for reference in references {
        rows += 1;
        if !reference.verified && reference.confidence == Confidence::Probable {
            targets
                .entry((reference.file, reference.span))
                .or_default()
                .push(reference.to);
        }
    }
    let mut counts: HashMap<String, u64> = HashMap::new();
    let mut places = 0_u64;
    let mut extra = 0_u64;
    for found in targets.values().filter(|found| found.len() > 1) {
        places += 1;
        extra += u64::try_from(found.len() - 1).unwrap_or(u64::MAX);
        let first = found.iter().min().copied();
        if let Some(name) = first.and_then(&name_of) {
            *counts.entry(name).or_default() += 1;
        }
    }
    let mut ranked: Vec<(String, u64)> = counts.into_iter().collect();
    ranked.sort_by(|left, right| right.1.cmp(&left.1).then_with(|| left.0.cmp(&right.0)));
    AmbiguityProfile {
        places,
        total: rows.saturating_sub(extra),
        names: ranked.into_iter().take(top).map(|(name, _)| name).collect(),
    }
}
