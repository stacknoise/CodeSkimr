//! The languages whose packs give the facts that the pattern rules ask for (ADR 0185).

use std::collections::BTreeSet;

/// Names the languages the design pattern rules judge. Language knowledge lives in the packs
/// (`[patterns] judged` in `language.toml`), so the core asks instead of keeping a list.
pub trait PatternLanguages: Send + Sync {
    /// The ids of the languages that the rules judge; empty if the packs cannot be read.
    fn judged(&self) -> BTreeSet<String>;
}

/// A fixed set of languages, for tests and for callers that know the set already.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct FixedPatternLanguages(pub BTreeSet<String>);

impl PatternLanguages for FixedPatternLanguages {
    fn judged(&self) -> BTreeSet<String> {
        self.0.clone()
    }
}
