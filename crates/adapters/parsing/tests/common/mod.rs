//! Helpers shared by the integration tests.

use codeskimr_application::ids::IdSequence;
use codeskimr_application::ports::{AnalyzeRequest, DiscoveredFile, FileAnalyzer, FileFacts};
use codeskimr_domain::{ContentHash, FolderPath, LanguageId, RelativePath, SnapshotId};
use codeskimr_parsing::{LanguagePacks, TreeSitterAnalyzer};
use std::path::Path;
use std::time::Duration;

/// An analyzer with the language packs of the repository.
#[allow(dead_code)] // only some of the test crates that share this module need it
pub fn repository_analyzer() -> TreeSitterAnalyzer {
    let languages = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../languages");
    TreeSitterAnalyzer::new(
        LanguagePacks::load(&languages).expect("packs"),
        Duration::from_secs(10),
    )
}

#[allow(dead_code)] // only some of the test crates that share this module need it
/// Analyzes `file` (relative to `root`) as `language`; ids start at 1 for every call.
pub fn analyze_file(
    analyzer: &TreeSitterAnalyzer,
    ids: &IdSequence,
    root: &FolderPath,
    file: &str,
    language: &str,
) -> FileFacts {
    analyze_file_in(analyzer, ids, root, (file, language), None)
}

/// A changed file `file` of `language`, as the scan finds it.
pub fn changed_file(file: &str, language: &str) -> DiscoveredFile {
    DiscoveredFile {
        path: RelativePath::new(file).expect("path"),
        language: LanguageId::new(language).expect("language"),
        content_hash: ContentHash::new("hash").expect("hash"),
        changed: true,
    }
}

#[allow(dead_code)] // only some of the test crates that share this module need it
/// Like [`analyze_file`], for a project whose packages start in `starting_folder` (ADR 0119).
pub fn analyze_file_in(
    analyzer: &TreeSitterAnalyzer,
    ids: &IdSequence,
    root: &FolderPath,
    (file, language): (&str, &str),
    starting_folder: Option<&RelativePath>,
) -> FileFacts {
    let discovered = changed_file(file, language);
    let request = AnalyzeRequest {
        root,
        snapshot: SnapshotId::new(1),
        file: &discovered,
        ids,
        starting_folder,
        packages: &[],
    };
    analyzer.analyze(&request).expect("analyzes")
}
