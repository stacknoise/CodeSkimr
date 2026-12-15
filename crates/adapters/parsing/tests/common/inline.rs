//! Analyzes the text of one source file, for tests that need no sample file on disk.

use std::path::Path;
use std::time::Duration;

use super::common::analyze_file;
use codeskimr_application::ids::IdSequence;
use codeskimr_application::ports::FileFacts;
use codeskimr_domain::FolderPath;
use codeskimr_parsing::{LanguagePacks, TreeSitterAnalyzer};

/// The facts of `source` analyzed as `language`, written to a file `file` of a temporary folder.
pub fn facts_of(language: &str, file: &str, source: &str) -> FileFacts {
    let languages = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../languages");
    let packs = LanguagePacks::load(&languages).expect("packs");
    let analyzer = TreeSitterAnalyzer::new(packs, Duration::from_secs(10));
    let dir = tempfile::tempdir().expect("dir");
    let target = dir.path().join(file);
    std::fs::create_dir_all(target.parent().expect("folder")).expect("folders");
    std::fs::write(target, source).expect("source");
    let root = FolderPath::new(dir.path().to_string_lossy()).expect("root");
    let ids = IdSequence::starting_at(1);
    analyze_file(&analyzer, &ids, &root, file, language)
}
