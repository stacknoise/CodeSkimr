//! Guard for ADR 0263 (point 12 b and i): the console, the exports and MCP never read the stored
//! Git history. Only the reader, the wiring of the services and the screens may name its types.
//! The scan is a watchman, not a proof; the canary suite covers the runtime side.

#[cfg(test)]
mod product;

use std::fs;
use std::path::Path;

/// Crates whose production code must stay free of Git history data.
const GUARDED: [&str; 3] = ["mcp/src/", "cli/src/", "app/src/"];

/// The attribute that opens an inline test module.
const TEST_ATTRIBUTE: &str = "#[cfg(test)]";

/// Names of the Git history ports, tables and screens, also the detours through them.
const FORBIDDEN: [&str; 14] = [
    "GitHistoryStore",
    "GitCommitRead",
    "GitBlameRead",
    "git_commits",
    "git_file_changes",
    "git_authors",
    "git_history",
    "GitHistory",
    "GitKnowledge",
    "git_knowledge",
    "git_tickets",
    "git_blame",
    "git_import",
    "git_changes",
];

/// The files that may name them, each with its reason.
const EXCEPTIONS: [(&str, &str); 4] = [
    (
        "app/src/git_history_reader.rs",
        "reads the repository and hands the commits to the store, no output channel",
    ),
    (
        "app/src/screens_wiring.rs",
        "exposes the screen commands of the user interface, which show counts and names only by setting",
    ),
    (
        "app/src/background_jobs.rs",
        "wires the ports of the import jobs, no output channel",
    ),
    (
        "app/src/main.rs",
        "declares the modules, no code that reads data",
    ),
];

/// The text of a file without its inline test modules (an attribute in the first column; an
/// indented one stands before a method and does not open a module) and without comment lines. A module ends
/// at the first line that is only a closing brace; a test module declared in its own file
/// (`mod x;`) takes nothing away. Code behind a test module is still looked at.
#[cfg(test)]
fn production_text(path: &Path) -> String {
    let text = fs::read_to_string(path).unwrap();
    let lines: Vec<&str> = text.lines().collect();
    let mut kept = Vec::new();
    let mut in_test_module = false;
    for (at, line) in lines.iter().enumerate() {
        let opens = *line == TEST_ATTRIBUTE
            && lines
                .get(at + 1)
                .is_some_and(|next| next.trim_end().ends_with('{'));
        in_test_module |= opens;
        let hidden = in_test_module || line.trim_start().starts_with("//");
        if !hidden {
            kept.push(*line);
        }
        if in_test_module && *line == "}" {
            in_test_module = false;
        }
    }
    kept.join("\n")
}

#[cfg(test)]
fn is_test_file(path: &str) -> bool {
    path.contains("/tests/") || path.ends_with("_tests.rs") || path.ends_with("/tests.rs")
}

#[test]
fn no_channel_of_output_names_the_git_history() {
    let files = product::product_sources();
    let mut checked = 0;
    let mut offenders = Vec::new();
    for file in &files {
        let path = file.to_string_lossy().replace('\\', "/");
        let Some(guarded) = GUARDED.iter().find(|part| path.contains(*part)) else {
            continue;
        };
        if is_test_file(&path) || EXCEPTIONS.iter().any(|(name, _)| path.ends_with(name)) {
            continue;
        }
        checked += 1;
        let text = production_text(file);
        offenders.extend(
            FORBIDDEN
                .iter()
                .filter(|name| text.contains(**name))
                .map(|name| format!("{path} ({guarded}) names {name}")),
        );
    }
    assert!(checked > 100, "the scan found too few files: {checked}");
    assert!(offenders.is_empty(), "{offenders:#?}");
}

#[test]
fn every_exception_still_exists_and_still_needs_its_place() {
    for (name, reason) in EXCEPTIONS {
        let file = product::product_sources()
            .into_iter()
            .find(|file| file.to_string_lossy().replace('\\', "/").ends_with(name))
            .unwrap_or_else(|| panic!("{name} is gone, drop the exception ({reason})"));
        let text = production_text(&file);
        assert!(
            FORBIDDEN.iter().any(|forbidden| text.contains(forbidden)),
            "{name} names no Git history any more, drop the exception"
        );
    }
}
