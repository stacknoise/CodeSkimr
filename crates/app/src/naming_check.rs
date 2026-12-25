//! Whether the newest scan of a project was named under other rules than this program uses.
//!
//! A program that names code differently (for example after the packages of Rust) leaves the
//! stored names of a project as they were until a full scan. The list of projects says so, so
//! that the screens can offer that scan.

use std::path::{Path, PathBuf};
use std::sync::{Arc, OnceLock};

use codeskimr_application::pipeline::packs_changed;
use codeskimr_application::ports::ProjectRepository;
use codeskimr_domain::ProjectId;
use codeskimr_parsing::LanguagePacks;
use serde::Serialize;

/// The scan that a project needs before its screens are right.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum ScanAdvice {
    /// The names of the newest scan come from other naming rules than this program has, so that
    /// only a full scan brings the layers and rules back in line.
    FullScan,
}

/// Compares the naming rules of the newest snapshot of a project with those of the packs.
pub struct NamingCheck {
    /// Where the language packs lie.
    languages_dir: PathBuf,
    /// Where the rules of the newest snapshot are read.
    store: Arc<dyn ProjectRepository>,
    /// The rules of the packs; read once, when the first project is asked about.
    current: OnceLock<String>,
}

impl NamingCheck {
    /// A check of the packs below `languages_dir` against what `store` holds.
    #[must_use]
    pub fn new(languages_dir: &Path, store: Arc<dyn ProjectRepository>) -> Self {
        Self {
            languages_dir: languages_dir.to_path_buf(),
            store,
            current: OnceLock::new(),
        }
    }

    /// The naming rules of the packs; `None` if the packs cannot be read (the scan reports that).
    fn current(&self) -> Option<&str> {
        if self.current.get().is_none() {
            let packs = LanguagePacks::load(&self.languages_dir).ok()?;
            return Some(self.current.get_or_init(|| packs.naming_rules()).as_str());
        }
        self.current.get().map(String::as_str)
    }

    /// Whether the names of the newest snapshot of project `id` were made under other rules of
    /// the packs than the ones of this program. `false` if there is no snapshot, no record of its
    /// rules, or something cannot be read: a hint that is not sure stays away.
    #[must_use]
    pub fn names_are_old(&self, id: ProjectId) -> bool {
        let Some(current) = self.current() else {
            return false;
        };
        matches!(self.store.latest_naming_rules(id), Ok(Some(stored)) if packs_changed(&stored, current))
    }
}

#[cfg(test)]
mod tests {
    use std::num::NonZeroU32;

    use codeskimr_domain::ProjectId;
    use codeskimr_storage::SqliteStore;

    use codeskimr_application::ports::FileAnalyzer;

    use super::*;

    fn check_over(languages: &Path) -> NamingCheck {
        let store = SqliteStore::open_in_memory(NonZeroU32::MIN).unwrap();
        NamingCheck::new(languages, Arc::new(store))
    }

    #[test]
    fn a_project_without_a_scan_has_no_old_names() {
        let packs = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../languages");
        assert!(!check_over(&packs).names_are_old(ProjectId::new(1)));
    }

    #[test]
    fn the_rules_a_scan_stores_are_no_change_for_the_check() {
        let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../languages");
        let analyzer = codeskimr_parsing::TreeSitterAnalyzer::new(
            LanguagePacks::load(&dir).unwrap(),
            std::time::Duration::from_secs(1),
        );
        let stored = [
            analyzer.naming_rules().as_str(),
            ";starting_folder=src;packages=core=a,app=b",
        ]
        .concat();
        let current = LanguagePacks::load(&dir).unwrap().naming_rules();
        assert!(!packs_changed(&stored, &current), "the hint would never go");
    }

    #[test]
    fn unreadable_packs_leave_the_hint_away() {
        let missing = Path::new(env!("CARGO_MANIFEST_DIR")).join("no-such-packs-folder");
        assert!(!check_over(&missing).names_are_old(ProjectId::new(1)));
    }
}
