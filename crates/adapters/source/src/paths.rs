//! Paths relative to a project root.

use std::fs;
use std::path::{Path, PathBuf};

use codeskimr_domain::RelativePath;

use crate::consts::{CURRENT_PART, PARENT_PART, RELATIVE_PATH_SEPARATOR};

/// The path below `root` with forward slashes, `None` if `full` is not below `root` or is not
/// valid UTF-8.
#[must_use]
pub fn relative_path(root: &Path, full: &Path) -> Option<RelativePath> {
    let parts: Option<Vec<&str>> = full
        .strip_prefix(root)
        .ok()?
        .components()
        .map(|part| part.as_os_str().to_str())
        .collect();
    let separator = RELATIVE_PATH_SEPARATOR.to_string();
    RelativePath::new(parts?.join(&separator)).ok()
}

/// The real path of `path` below `root`, `None` if there is no such file or it leaves the root.
///
/// Both sides are resolved, so a link inside the project that points outside does not lead out.
pub(crate) fn inside(root: &Path, path: &RelativePath) -> Option<PathBuf> {
    let base = fs::canonicalize(root).ok()?;
    let joined: PathBuf = path
        .as_str()
        .split(RELATIVE_PATH_SEPARATOR)
        .collect::<PathBuf>();
    let real = fs::canonicalize(base.join(joined)).ok()?;
    (real.starts_with(&base) && real.is_file()).then_some(real)
}

/// The real path of the folder `path` below `root` for a sub project (ADR 0256), `None` if it is
/// no folder, or if `root` or any part of the path is a link. A link is never followed, so a
/// sub project cannot lead out of the source of its main project, and the sub folder that is
/// registered is the one that is scanned.
#[must_use]
pub fn sub_folder(root: &Path, path: &RelativePath) -> Option<PathBuf> {
    let base = fs::canonicalize(root).ok()?;
    let mut walked = base.clone();
    for part in path.as_str().split(RELATIVE_PATH_SEPARATOR) {
        if part.is_empty() || part == CURRENT_PART || part == PARENT_PART {
            return None;
        }
        walked.push(part);
        let kind = fs::symlink_metadata(&walked).ok()?.file_type();
        if kind.is_symlink() || !kind.is_dir() {
            return None;
        }
    }
    let real = fs::canonicalize(&walked).ok()?;
    (real.starts_with(&base) && real != base).then_some(real)
}

/// The real folder of a sub project whose source is a folder (ADR 0256, B2): the folder `own`
/// must still be the sub `path` below the folder of its main project, with no link on the way.
/// The main folder is `own` without the parts of `path`. `None` if that no longer holds.
#[must_use]
pub fn folder_sub_project(own: &Path, path: &RelativePath) -> Option<PathBuf> {
    let parts = path.as_str().split(RELATIVE_PATH_SEPARATOR).count();
    let main = own.ancestors().nth(parts)?;
    let found = sub_folder(main, path)?;
    (found == fs::canonicalize(own).ok()?).then_some(found)
}

#[cfg(test)]
mod sub_folder_tests {
    use super::*;

    fn path(text: &str) -> RelativePath {
        RelativePath::new(text).unwrap()
    }

    #[test]
    fn a_folder_inside_the_root_is_found_and_a_file_or_a_missing_folder_is_not() {
        let dir = tempfile::tempdir().unwrap();
        fs::create_dir_all(dir.path().join("src/backend")).unwrap();
        fs::write(dir.path().join("src/file.txt"), "x").unwrap();
        let found = sub_folder(dir.path(), &path("src/backend")).unwrap();
        assert!(found.ends_with("backend"));
        assert!(sub_folder(dir.path(), &path("src/file.txt")).is_none());
        assert!(sub_folder(dir.path(), &path("src/missing")).is_none());
        assert!(sub_folder(dir.path(), &path("src/../src")).is_none());
    }

    #[test]
    fn a_folder_sub_project_must_still_lie_at_its_path_below_the_main_folder() {
        let dir = tempfile::tempdir().unwrap();
        fs::create_dir_all(dir.path().join("src/backend")).unwrap();
        let own = dir.path().join("src").join("backend");
        assert!(folder_sub_project(&own, &path("src/backend")).is_some());
        assert!(folder_sub_project(&own, &path("other/backend")).is_none());
        assert!(folder_sub_project(&own, &path("a/b/src/backend")).is_none());
        fs::remove_dir(&own).unwrap();
        assert!(folder_sub_project(&own, &path("src/backend")).is_none());
    }

    #[cfg(unix)]
    #[test]
    fn a_link_in_the_path_is_never_followed() {
        let dir = tempfile::tempdir().unwrap();
        let outside = tempfile::tempdir().unwrap();
        fs::create_dir_all(outside.path().join("deep")).unwrap();
        std::os::unix::fs::symlink(outside.path(), dir.path().join("link")).unwrap();
        fs::create_dir_all(dir.path().join("real")).unwrap();
        std::os::unix::fs::symlink(dir.path().join("real"), dir.path().join("alias")).unwrap();
        assert!(sub_folder(dir.path(), &path("link")).is_none());
        assert!(sub_folder(dir.path(), &path("link/deep")).is_none());
        assert!(sub_folder(dir.path(), &path("alias")).is_none());
        assert!(sub_folder(dir.path(), &path("real")).is_some());
    }
}
