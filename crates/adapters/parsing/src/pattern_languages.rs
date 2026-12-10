//! The languages whose packs deliver the facts of the design pattern rules (ADR 0185).

use std::collections::BTreeSet;
use std::path::{Path, PathBuf};
use std::sync::OnceLock;

use codeskimr_application::ports::PatternLanguages;

use crate::packs::pattern_languages;

/// Reads `[patterns] judged` of every `language.toml` below one folder, once. A folder that cannot
/// be read gives the empty set and is tried again at the next call, so the page names every
/// language as not judged instead of failing.
pub struct PackPatternLanguages {
    root: PathBuf,
    found: OnceLock<BTreeSet<String>>,
}

impl PackPatternLanguages {
    /// The languages of the packs below `root`.
    #[must_use]
    pub fn new(root: &Path) -> Self {
        Self {
            root: root.to_path_buf(),
            found: OnceLock::new(),
        }
    }
}

impl PatternLanguages for PackPatternLanguages {
    fn judged(&self) -> BTreeSet<String> {
        if let Some(found) = self.found.get() {
            return found.clone();
        }
        match pattern_languages(&self.root) {
            Ok(ids) => self.found.get_or_init(|| ids.into_iter().collect()).clone(),
            Err(_) => BTreeSet::new(),
        }
    }
}
