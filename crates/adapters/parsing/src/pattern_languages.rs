//! The languages whose packs deliver the facts of the design pattern rules (ADR 0185).

use std::collections::BTreeSet;
use std::path::{Path, PathBuf};
use std::sync::OnceLock;

use codeskimr_application::ports::PatternLanguages;

use crate::packs::{pattern_languages, structural_languages};

/// Reads `[patterns] judged` of every `language.toml` below one folder, once. A folder that cannot
/// be read gives the empty set and is tried again at the next call, so the page names every
/// language as not judged instead of failing.
pub struct PackPatternLanguages {
    root: PathBuf,
    found: OnceLock<BTreeSet<String>>,
    structural: OnceLock<BTreeSet<String>>,
}

impl PackPatternLanguages {
    /// The languages of the packs below `root`.
    #[must_use]
    pub fn new(root: &Path) -> Self {
        Self {
            root: root.to_path_buf(),
            found: OnceLock::new(),
            structural: OnceLock::new(),
        }
    }
}

/// The ids that `read` finds below `root`, kept in `cell` once they were read; a folder that cannot
/// be read gives the empty set.
fn cached(
    cell: &OnceLock<BTreeSet<String>>,
    read: impl Fn(&Path) -> Result<Vec<String>, crate::ParsingError>,
    root: &Path,
) -> BTreeSet<String> {
    if let Some(found) = cell.get() {
        return found.clone();
    }
    match read(root) {
        Ok(ids) => cell.get_or_init(|| ids.into_iter().collect()).clone(),
        Err(_) => BTreeSet::new(),
    }
}

impl PatternLanguages for PackPatternLanguages {
    fn judged(&self) -> BTreeSet<String> {
        cached(&self.found, pattern_languages, &self.root)
    }

    fn structural(&self) -> BTreeSet<String> {
        cached(&self.structural, structural_languages, &self.root)
    }
}
