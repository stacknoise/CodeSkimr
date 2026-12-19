//! The sparse set of a shared clone (ADR 0256): the folders whose files are written into the
//! working tree. Everything outside stays in the Git data only and is never checked out.

use codeskimr_domain::RelativePath;

use crate::consts::RELATIVE_PATH_SEPARATOR;

/// The folders of a clone that are written to disk: the union of the sub paths of the sub
/// projects that use the clone. A file is in the set when it lies at or below one of them.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SparseSet {
    folders: Vec<String>,
}

impl SparseSet {
    /// The set of `folders`, each in the form of a project path (forward slashes, no separator at
    /// the end). The order does not matter.
    #[must_use]
    pub fn new(folders: &[RelativePath]) -> Self {
        let mut folders: Vec<String> = folders
            .iter()
            .map(|folder| folder.as_str().to_owned())
            .collect();
        folders.sort();
        folders.dedup();
        Self { folders }
    }

    /// Whether the file at `path` (forward slashes, from the root of the repository) is in the
    /// set.
    #[must_use]
    pub fn contains(&self, path: &str) -> bool {
        self.folders.iter().any(|folder| {
            path.strip_prefix(folder.as_str())
                .is_some_and(|rest| rest.starts_with(RELATIVE_PATH_SEPARATOR))
        })
    }

    /// The folders of the set, in path order.
    #[must_use]
    pub fn folders(&self) -> &[String] {
        &self.folders
    }

    /// Whether the set has no folder, so nothing is written.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.folders.is_empty()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn set(folders: &[&str]) -> SparseSet {
        let folders: Vec<RelativePath> = folders
            .iter()
            .map(|folder| RelativePath::new(*folder).unwrap())
            .collect();
        SparseSet::new(&folders)
    }

    #[test]
    fn a_file_is_in_the_set_when_it_lies_below_a_folder_of_it() {
        let sparse = set(&["src/backend", "web"]);
        assert!(sparse.contains("src/backend/main.cs"));
        assert!(sparse.contains("src/backend/deep/er/file.cs"));
        assert!(sparse.contains("web/app.ts"));
    }

    #[test]
    fn a_name_that_only_starts_like_a_folder_is_not_in_the_set() {
        let sparse = set(&["src/backend", "web"]);
        assert!(!sparse.contains("src/backend2/main.cs"));
        assert!(!sparse.contains("webapp/app.ts"));
        assert!(!sparse.contains("src/frontend/a.ts"));
        assert!(!sparse.contains("README.md"));
        assert!(!sparse.contains("web"));
    }

    #[test]
    fn the_folders_are_sorted_and_listed_once() {
        let sparse = set(&["web", "a", "web"]);
        assert_eq!(sparse.folders(), ["a", "web"]);
        assert!(!sparse.is_empty());
        assert!(set(&[]).is_empty());
    }
}
