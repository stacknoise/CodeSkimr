//! How many occurrences level 1 could not narrow down to one target (`RES-301`).

use std::collections::HashMap;

use codeskimr_domain::{Confidence, FileId, Reference, Span, SymbolId};

/// The places of `references` that have several unchecked targets, with the targets of each, and
/// the number of references that were looked at. One place is one `(file, span)`; this is the one
/// grouping that the count and the profile of `RES-301` share.
fn ambiguous_places<'a>(
    references: impl Iterator<Item = &'a Reference>,
) -> (u64, Vec<Vec<SymbolId>>) {
    let all: Vec<&Reference> = references.collect();
    let rows = u64::try_from(all.len()).unwrap_or(u64::MAX);
    let mut targets: HashMap<(FileId, Span), Vec<SymbolId>> = HashMap::new();
    for reference in all {
        if !reference.verified && reference.confidence == Confidence::Probable {
            targets
                .entry((reference.file, reference.span))
                .or_default()
                .push(reference.to);
        }
    }
    let several = targets.into_values().filter(|found| found.len() > 1);
    (rows, several.collect())
}

/// The number of occurrences that have several unchecked targets. One occurrence is counted once,
/// however many targets it has, so the number tells how many places are uncertain.
#[must_use]
pub fn ambiguous_occurrences<'a>(references: impl Iterator<Item = &'a Reference>) -> u64 {
    u64::try_from(ambiguous_places(references).1.len()).unwrap_or(u64::MAX)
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
    let (rows, several) = ambiguous_places(references);
    let places = u64::try_from(several.len()).unwrap_or(u64::MAX);
    // A place with n targets is n rows of the references but one place.
    let targets: usize = several.iter().map(Vec::len).sum();
    let extra = u64::try_from(targets)
        .unwrap_or(u64::MAX)
        .saturating_sub(places);
    let mut named: Vec<String> = several
        .iter()
        .filter_map(|found| found.iter().min().copied())
        .filter_map(&name_of)
        .collect();
    named.sort();
    let mut ranked: Vec<(usize, &str)> = named
        .chunk_by(|left, right| left == right)
        .filter_map(|run| run.first().map(|name| (run.len(), name.as_str())))
        .collect();
    ranked.sort_by(|left, right| right.0.cmp(&left.0).then_with(|| left.1.cmp(right.1)));
    AmbiguityProfile {
        places,
        total: rows.saturating_sub(extra),
        names: ranked
            .into_iter()
            .take(top)
            .map(|(_, name)| name.to_owned())
            .collect(),
    }
}
