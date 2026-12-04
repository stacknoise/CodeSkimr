//! Stages the files of a run on the host before the copy into the container: exactly the listed
//! regular files below `project`, an empty folder `output`, and modes that let the user of the
//! container, who is not root, write into both.

use std::path::{Component, Path};

use codeskimr_application::ports::{EngineFailure, RUN_OUTPUT_FOLDER, RUN_PROJECT_FOLDER};
use codeskimr_domain::RelativePath;
use tempfile::TempDir;

use crate::consts::{BAD_FILE_TEXT, STAGING_FAILED_TEXT, STAGING_PREFIX};

fn failed(text: &str) -> EngineFailure {
    EngineFailure::Failed(text.to_owned())
}

/// Copies `files` (relative to `root`) into a new folder below `scratch`. A file that is not a
/// regular file (a link, a device), or a path that leaves the project, ends the call.
///
/// # Errors
/// [`EngineFailure::Failed`] if a file is not allowed or the copy fails.
pub fn stage(
    scratch: &Path,
    root: &Path,
    files: &[RelativePath],
) -> Result<TempDir, EngineFailure> {
    let staged = tempfile::Builder::new()
        .prefix(STAGING_PREFIX)
        .tempdir_in(scratch)
        .map_err(|_| failed(STAGING_FAILED_TEXT))?;
    let project = staged.path().join(RUN_PROJECT_FOLDER);
    std::fs::create_dir_all(&project).map_err(|_| failed(STAGING_FAILED_TEXT))?;
    std::fs::create_dir_all(staged.path().join(RUN_OUTPUT_FOLDER))
        .map_err(|_| failed(STAGING_FAILED_TEXT))?;
    for file in files {
        copy_one(root, &project, file.as_str())?;
    }
    open_for_every_user(staged.path()).map_err(|_| failed(STAGING_FAILED_TEXT))?;
    Ok(staged)
}

fn copy_one(root: &Path, project: &Path, relative: &str) -> Result<(), EngineFailure> {
    let inside = Path::new(relative)
        .components()
        .all(|part| matches!(part, Component::Normal(_)));
    let source = root.join(relative);
    let regular = std::fs::symlink_metadata(&source).is_ok_and(|found| found.is_file());
    if !inside || !regular {
        return Err(failed(BAD_FILE_TEXT));
    }
    let target = project.join(relative);
    if let Some(parent) = target.parent() {
        std::fs::create_dir_all(parent).map_err(|_| failed(STAGING_FAILED_TEXT))?;
    }
    std::fs::copy(&source, &target)
        .map(drop)
        .map_err(|_| failed(STAGING_FAILED_TEXT))
}

/// Makes every folder below `folder`, and the folder, writable for all users, and every file
/// writable too (keeping the execute bits); on a host without modes nothing is to do.
#[cfg(unix)]
fn open_for_every_user(folder: &Path) -> std::io::Result<()> {
    use std::os::unix::fs::PermissionsExt;

    use crate::consts::{STAGED_DIR_MODE, WRITABLE_BITS};

    std::fs::set_permissions(folder, std::fs::Permissions::from_mode(STAGED_DIR_MODE))?;
    for entry in std::fs::read_dir(folder)? {
        let entry = entry?;
        let path = entry.path();
        if entry.file_type()?.is_dir() {
            open_for_every_user(&path)?;
        } else {
            let mode = entry.metadata()?.permissions().mode() | WRITABLE_BITS;
            std::fs::set_permissions(&path, std::fs::Permissions::from_mode(mode))?;
        }
    }
    Ok(())
}

#[cfg(not(unix))]
fn open_for_every_user(_folder: &Path) -> std::io::Result<()> {
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn rel(text: &str) -> RelativePath {
        RelativePath::new(text).unwrap()
    }

    #[test]
    fn only_the_listed_regular_files_are_staged_below_project() {
        let root = tempfile::tempdir().unwrap();
        std::fs::create_dir_all(root.path().join("src")).unwrap();
        std::fs::write(root.path().join("src/A.java"), "a").unwrap();
        std::fs::write(root.path().join(".env"), "secret").unwrap();
        let scratch = tempfile::tempdir().unwrap();
        let staged = stage(scratch.path(), root.path(), &[rel("src/A.java")]).unwrap();
        let project = staged.path().join(RUN_PROJECT_FOLDER);
        assert!(project.join("src/A.java").is_file());
        assert!(!project.join(".env").exists());
        assert!(staged.path().join(RUN_OUTPUT_FOLDER).is_dir());
    }

    #[cfg(unix)]
    #[test]
    fn staged_folders_and_files_are_writable_for_every_user() {
        use std::os::unix::fs::PermissionsExt;
        let root = tempfile::tempdir().unwrap();
        std::fs::write(root.path().join("mvnw"), "x").unwrap();
        std::fs::set_permissions(
            root.path().join("mvnw"),
            std::fs::Permissions::from_mode(0o755),
        )
        .unwrap();
        let scratch = tempfile::tempdir().unwrap();
        let staged = stage(scratch.path(), root.path(), &[rel("mvnw")]).unwrap();
        let mode = |path: std::path::PathBuf| {
            std::fs::metadata(path).unwrap().permissions().mode() & 0o777
        };
        assert_eq!(mode(staged.path().join(RUN_PROJECT_FOLDER)), 0o777);
        assert_eq!(mode(staged.path().join(RUN_OUTPUT_FOLDER)), 0o777);
        assert_eq!(mode(staged.path().join("project/mvnw")), 0o777);
    }

    #[cfg(unix)]
    #[test]
    fn a_link_a_missing_file_or_a_path_that_leaves_the_project_ends_the_call() {
        let root = tempfile::tempdir().unwrap();
        std::fs::write(root.path().join("real"), "x").unwrap();
        std::os::unix::fs::symlink("real", root.path().join("link")).unwrap();
        let scratch = tempfile::tempdir().unwrap();
        for bad in ["link", "missing", "../escape"] {
            assert!(
                stage(scratch.path(), root.path(), &[rel(bad)]).is_err(),
                "{bad}"
            );
        }
    }
}
