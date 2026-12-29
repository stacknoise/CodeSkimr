//! Analysis and resolution together, for the integration tests that check what a resolver finds.

use codeskimr_application::cancel::CancelToken;
use codeskimr_application::ids::IdSequence;
use codeskimr_application::ports::{FileFacts, Reach, ReferenceResolver};
use codeskimr_application::resolve::ScopedResolver;
use codeskimr_domain::{FolderPath, Reference};

/// Analyzes the `files` below `root` as `language` with the packs of the repository and resolves
/// their references together; returns the facts of every file and the resolved references.
#[allow(dead_code)]
pub fn resolve_files(
    root: &str,
    language: &str,
    files: &[&str],
) -> (Vec<FileFacts>, Vec<Reference>) {
    let files: Vec<(&str, &str)> = files.iter().map(|file| (*file, language)).collect();
    resolve_mixed(root, &files)
}

/// Like `resolve_files`, for files of different languages: each is a file name and its language.
pub fn resolve_mixed(root: &str, files: &[(&str, &str)]) -> (Vec<FileFacts>, Vec<Reference>) {
    let analyzer = super::common::repository_analyzer();
    let root = FolderPath::new(root).expect("root");
    let ids = IdSequence::starting_at(1);
    let facts: Vec<FileFacts> = files
        .iter()
        .map(|(file, language)| super::common::analyze_file(&analyzer, &ids, &root, file, language))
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

/// The 0-based lines of the uses of the method `target`.
#[allow(dead_code)]
pub fn usage_lines(
    found: &[Reference],
    facts: &[codeskimr_application::ports::FileFacts],
    target: &str,
) -> Vec<u32> {
    let mut lines: Vec<u32> = found
        .iter()
        .filter(|r| {
            facts
                .iter()
                .flat_map(|file| file.symbols.iter())
                .any(|s| s.id == r.to && s.qualified_name.to_string() == target)
        })
        .map(|r| r.span.start().line)
        .collect();
    lines.sort_unstable();
    lines.dedup();
    lines
}
