//! What the entries of a list setting would match in the files of a project (the preview of the
//! dialog "Parameter", mock 67): the files of the newest scan that each folder name or glob of
//! `conventions.test_folders` and `conventions.test_patterns` catches.

use codeskimr_domain::RelativePath;

use super::checker::{in_test_folder, test_pattern_set};

/// Which setting the entries belong to.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PreviewKind {
    /// `conventions.test_folders`: names of folders.
    Folders,
    /// `conventions.test_patterns`: globs on the path.
    Patterns,
}

/// The files one entry catches.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EntryMatches {
    /// The entry as given.
    pub entry: String,
    /// Whether the entry is valid; a glob that does not compile is not, and catches nothing.
    pub valid: bool,
    /// How many files it catches.
    pub count: u32,
    /// The first files it catches, in the order of the scan, at most the limit asked for.
    pub samples: Vec<RelativePath>,
}

/// The files each entry catches among `files`; `samples` limits the example files per entry.
#[must_use]
pub fn preview(
    kind: PreviewKind,
    entries: &[String],
    files: &[RelativePath],
    samples: usize,
) -> Vec<EntryMatches> {
    entries
        .iter()
        .map(|entry| matches_of(kind, entry, files, samples))
        .collect()
}

fn matches_of(
    kind: PreviewKind,
    entry: &str,
    files: &[RelativePath],
    samples: usize,
) -> EntryMatches {
    let single = [entry.to_owned()];
    let set = test_pattern_set(&single);
    let valid = kind == PreviewKind::Folders || !set.is_empty();
    let caught = |file: &&RelativePath| {
        valid
            && match kind {
                PreviewKind::Folders => in_test_folder(file, &single),
                PreviewKind::Patterns => set.is_match(file.as_str()),
            }
    };
    let found: Vec<&RelativePath> = files.iter().filter(caught).collect();
    EntryMatches {
        entry: entry.to_owned(),
        valid,
        count: u32::try_from(found.len()).unwrap_or(u32::MAX),
        samples: found.into_iter().take(samples).cloned().collect(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn paths(names: &[&str]) -> Vec<RelativePath> {
        names
            .iter()
            .map(|name| RelativePath::new(*name).expect("path"))
            .collect()
    }

    fn entries(names: &[&str]) -> Vec<String> {
        names.iter().map(|name| (*name).to_owned()).collect()
    }

    #[test]
    fn a_folder_name_catches_the_files_below_a_folder_of_that_name() {
        let files = paths(&["tests/a.rs", "src/tests/b.rs", "src/c.rs", "tests"]);
        let found = preview(PreviewKind::Folders, &entries(&["tests"]), &files, 1);
        assert_eq!(found[0].count, 2);
        assert_eq!(found[0].samples, paths(&["tests/a.rs"]));
    }

    #[test]
    fn a_glob_catches_by_the_rules_of_the_check() {
        let files = paths(&["a/x.testing.ts", "x.testing.ts", "a/x.ts"]);
        let found = preview(
            PreviewKind::Patterns,
            &entries(&["**/*.testing.ts", "*.ts"]),
            &files,
            5,
        );
        assert_eq!(found[0].count, 2);
        // `*` stays inside one folder
        assert_eq!(found[1].samples, paths(&["x.testing.ts"]));
    }

    #[test]
    fn a_broken_glob_is_invalid_and_catches_nothing() {
        let found = preview(
            PreviewKind::Patterns,
            &entries(&["[unclosed"]),
            &paths(&["a.ts"]),
            5,
        );
        assert!(!found[0].valid);
        assert_eq!(found[0].count, 0);
    }
}
