//! Helpers of the golden tests of `metrics.scm` (ADR 0015), shared by the languages.

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::time::Duration;

use codeskimr_application::ids::IdSequence;
use codeskimr_application::ports::FileFacts;
use codeskimr_domain::{BodyCounts, FolderPath, SymbolCounts};
use codeskimr_parsing::{LanguagePacks, TreeSitterAnalyzer};
use tree_sitter::{Language, Query};

use super::common::analyze_file;

/// The folder with the language packs.
pub fn languages() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../languages")
}

/// Analyzes `languages/<language>/tests/<file>`.
pub fn facts(language: &str, file: &str) -> FileFacts {
    facts_with_calls(language, file, &[])
}

/// Like [`facts`], for a project whose `conventions.allowed_numbers` and `allowed_strings` are
/// `numbers` and `strings` (ADR 0246).
#[allow(dead_code)] // only some of the test crates that share this module need it
pub fn facts_with_allowed(
    language: &str,
    file: &str,
    (numbers, strings): (&[&str], &[&str]),
) -> FileFacts {
    facts_configured(language, file, |analyzer| {
        analyzer.with_allowed_literals(&owned(numbers), &owned(strings))
    })
}

/// Like [`facts`], for a project whose `conventions.exempt_calls` is `calls` (ADR 0149).
pub fn facts_with_calls(language: &str, file: &str, calls: &[&str]) -> FileFacts {
    facts_configured(language, file, |analyzer| {
        analyzer.with_exempt_calls(&owned(calls))
    })
}

fn owned(list: &[&str]) -> Vec<String> {
    list.iter().map(|entry| (*entry).to_owned()).collect()
}

/// Analyzes a fixture with an analyzer that `configure` sets up.
fn facts_configured(
    language: &str,
    file: &str,
    configure: impl FnOnce(TreeSitterAnalyzer) -> TreeSitterAnalyzer,
) -> FileFacts {
    let analyzer = configure(TreeSitterAnalyzer::new(
        LanguagePacks::load(&languages()).expect("packs load"),
        Duration::from_secs(10),
    ));
    let tests = languages().join(language).join("tests");
    let root = FolderPath::new(tests.to_string_lossy()).expect("root");
    analyze_file(
        &analyzer,
        &IdSequence::starting_at(1),
        &root,
        file,
        language,
    )
}

/// Counts by the simple name of the symbol, and also by its qualified name (`file.Class.member`)
/// for the names that repeat, such as constructors.
pub fn by_name(facts: &FileFacts) -> HashMap<String, SymbolCounts> {
    let names: HashMap<_, _> = facts
        .symbols
        .iter()
        .map(|s| (s.id, (s.name.to_string(), s.qualified_name.to_string())))
        .collect();
    let mut found = HashMap::new();
    for count in &facts.counts {
        let (simple, qualified) = names[&count.symbol].clone();
        found.insert(simple, *count);
        found.insert(qualified, *count);
    }
    found
}

/// The body counts of the callable `name`.
pub fn body(counts: &HashMap<String, SymbolCounts>, name: &str) -> BodyCounts {
    counts[name]
        .body
        .unwrap_or_else(|| panic!("{name} has no body counts"))
}

/// Checks that `languages/<language>/highlights.scm` compiles against the grammar.
pub fn highlights_compile(language: &str, grammar: &Language) {
    let path = languages().join(language).join("highlights.scm");
    let text = std::fs::read_to_string(path).expect("query");
    Query::new(grammar, &text).expect("highlights.scm compiles");
}
