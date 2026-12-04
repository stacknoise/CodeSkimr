//! Analysis and resolution together, for the integration tests that check what a resolver finds.

use std::path::Path;
use std::time::Duration;

use codeskimr_application::cancel::CancelToken;
use codeskimr_application::ids::IdSequence;
use codeskimr_application::ports::{FileFacts, Reach, ReferenceResolver};
use codeskimr_application::resolve::ScopedResolver;
use codeskimr_domain::{FolderPath, Reference};
use codeskimr_parsing::{LanguagePacks, TreeSitterAnalyzer};

/// An analyzer with the language packs of the repository.
pub fn repository_analyzer() -> TreeSitterAnalyzer {
    let languages = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../languages");
    TreeSitterAnalyzer::new(
        LanguagePacks::load(&languages).expect("packs"),
        Duration::from_secs(10),
    )
}

/// Analyzes the `files` below `root` as `language` with the packs of the repository and resolves
/// their references together; returns the facts of every file and the resolved references.
pub fn resolve_files(
    root: &str,
    language: &str,
    files: &[&str],
) -> (Vec<FileFacts>, Vec<Reference>) {
    let analyzer = repository_analyzer();
    let root = FolderPath::new(root).expect("root");
    let ids = IdSequence::starting_at(1);
    let facts: Vec<FileFacts> = files
        .iter()
        .map(|file| super::common::analyze_file(&analyzer, &ids, &root, file, language))
        .collect();
    let symbols: Vec<_> = facts.iter().flat_map(|f| f.symbols.clone()).collect();
    let pending: Vec<_> = facts.iter().flat_map(|f| f.pending.clone()).collect();
    let found = ScopedResolver::default()
        .resolve(
            &symbols,
            &pending,
            &Reach::default(),
            (&ids, &CancelToken::new()),
        )
        .expect("resolves")
        .references;
    (facts, found)
}
