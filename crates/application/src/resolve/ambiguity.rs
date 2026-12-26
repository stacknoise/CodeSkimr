//! How many occurrences level 1 could not narrow down to one target (`RES-301`).

use std::collections::HashMap;

use codeskimr_domain::{
    Confidence, FileId, QualifiedName, Reference, RelativePath, Span, SymbolId,
};

use crate::consts::{
    EXAMPLE_FILE_MARKS, EXAMPLE_FILE_PREFIX, EXAMPLE_FOLDERS, PATH_SEPARATOR, SEVERAL_TARGETS,
};
use crate::ports::ReferencePlace;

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

/// One place with several unchecked targets (`RES-301`): where it is and what it could mean.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AmbiguousSite {
    /// The file that holds the place.
    pub path: RelativePath,
    /// The range of the occurrence, zero-based.
    pub span: Span,
    /// The symbol that contains the occurrence.
    pub from: QualifiedName,
    /// The symbols it could mean, in name order.
    pub targets: Vec<QualifiedName>,
}

/// Whether `path` is a test, test data or an example by its folders and its file name. A place
/// in such a file may be ambiguous on purpose (a test that holds two symbols of one name).
#[must_use]
pub fn is_example_path(path: &RelativePath) -> bool {
    let mut parts = path.as_str().split(PATH_SEPARATOR).peekable();
    while let Some(part) = parts.next() {
        if parts.peek().is_some() {
            if EXAMPLE_FOLDERS.contains(&part) {
                return true;
            }
        } else {
            return part.starts_with(EXAMPLE_FILE_PREFIX)
                || EXAMPLE_FILE_MARKS.iter().any(|mark| part.contains(mark));
        }
    }
    false
}

/// The ambiguous places of a snapshot: how many there are, and the first of them.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct AmbiguousSites {
    /// All places with several unchecked targets.
    pub total: u64,
    /// How many of them are in tests, test data and examples (`is_example_path`).
    pub examples: u64,
    /// The first places in the order of file and range, real code first and then tests and
    /// examples, at most the limit of the collector.
    pub shown: Vec<AmbiguousSite>,
}

/// Makes places out of the rows of `ReferencePlaces::for_each_ambiguous_reference`: rows that
/// share file and range are one place, and a place counts when it has several targets.
#[derive(Debug)]
pub struct AmbiguousCollector {
    limit: usize,
    open: Option<AmbiguousSite>,
    found: AmbiguousSites,
    /// The first places in tests and examples, put behind those of real code at the end.
    example_sites: Vec<AmbiguousSite>,
}

impl AmbiguousCollector {
    /// A collector that keeps at most `limit` places and counts the others.
    #[must_use]
    pub fn new(limit: usize) -> Self {
        Self {
            limit,
            open: None,
            found: AmbiguousSites::default(),
            example_sites: Vec::new(),
        }
    }

    /// Takes the next row; rows of one place follow each other.
    pub fn push(&mut self, row: ReferencePlace) {
        if let Some(site) = self.open.as_mut()
            && site.path == row.path
            && site.span == row.span
        {
            site.targets.push(row.to);
            return;
        }
        self.close();
        self.open = Some(AmbiguousSite {
            path: row.path,
            span: row.span,
            from: row.from,
            targets: vec![row.to],
        });
    }

    /// Settles the place that is still open.
    fn close(&mut self) {
        let Some(site) = self.open.take() else {
            return;
        };
        if site.targets.len() < SEVERAL_TARGETS {
            return;
        }
        self.found.total += 1;
        let (kept, count) = if is_example_path(&site.path) {
            (&mut self.example_sites, Some(&mut self.found.examples))
        } else {
            (&mut self.found.shown, None)
        };
        if let Some(examples) = count {
            *examples += 1;
        }
        if kept.len() < self.limit {
            kept.push(site);
        }
    }

    /// The places that were collected.
    #[must_use]
    pub fn finish(mut self) -> AmbiguousSites {
        self.close();
        let room = self.limit.saturating_sub(self.found.shown.len());
        self.found
            .shown
            .extend(self.example_sites.into_iter().take(room));
        self.found
    }
}
