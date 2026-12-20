//! Stages the files of a run on the host before the copy into the container: exactly the listed
//! regular files below `project`, an empty folder `output`, and modes that let the user of the
//! container, who is not root, write into both.

use std::path::{Component, Path, PathBuf};

use codeskimr_application::cancel::CancelToken;
use codeskimr_application::ports::{
    EngineFailure, Injected, RUN_OUTPUT_FOLDER, RUN_PROJECT_FOLDER,
};
use codeskimr_domain::RelativePath;
use std::io::Write;
use tempfile::TempDir;

use crate::consts::{BAD_FILE_TEXT, STAGING_FAILED_TEXT, STAGING_PREFIX};

fn failed(text: &str) -> EngineFailure {
    EngineFailure::Failed(text.to_owned())
}

/// Copies `files` (relative to `root`) into a new folder below `scratch`. Nothing is read through
/// a link: the folder of a file is resolved and must lie inside the resolved project folder, the
/// file itself must not be a link, and it is opened once and copied from that handle. A file that
/// is not a regular file, or a path that leaves the project, ends the call. `cancel` is looked at
/// before every file. Only `project/` and `output/` are opened for every user; the folder above
/// them keeps the mode that only the owner can enter.
///
/// # Errors
/// [`EngineFailure::Failed`] if a file is not allowed or the copy fails,
/// [`EngineFailure::Cancelled`] if `cancel` was raised.
#[cfg(test)]
pub fn stage(
    scratch: &Path,
    root: &Path,
    files: &[RelativePath],
    cancel: &CancelToken,
) -> Result<TempDir, EngineFailure> {
    stage_with(scratch, root, files, &[], cancel)
}

/// Like [`stage`], and writes the `injected` files from their own bytes after the others. A path
/// that is also in `files` or that climbs out of the project ends the call: the bytes must be the
/// only ones at that place.
///
/// # Errors
/// As [`stage`]; also [`EngineFailure::Failed`] for an injected file that is not allowed.
pub fn stage_with(
    scratch: &Path,
    root: &Path,
    files: &[RelativePath],
    injected: &[Injected<'_>],
    cancel: &CancelToken,
) -> Result<TempDir, EngineFailure> {
    let staged = tempfile::Builder::new()
        .prefix(STAGING_PREFIX)
        .tempdir_in(scratch)
        .map_err(|_| failed(STAGING_FAILED_TEXT))?;
    keep_private(staged.path()).map_err(|_| failed(STAGING_FAILED_TEXT))?;
    let project = staged.path().join(RUN_PROJECT_FOLDER);
    let output = staged.path().join(RUN_OUTPUT_FOLDER);
    for folder in [&project, &output] {
        std::fs::create_dir_all(folder).map_err(|_| failed(STAGING_FAILED_TEXT))?;
    }
    let real_root = root.canonicalize().map_err(|_| failed(BAD_FILE_TEXT))?;
    for file in files {
        if cancel.is_cancelled() {
            return Err(EngineFailure::Cancelled);
        }
        copy_one(&real_root, &project, file.as_str())?;
    }
    for file in injected {
        write_injected(&project, file)?;
    }
    for folder in [&project, &output] {
        open_for_every_user(folder).map_err(|_| failed(STAGING_FAILED_TEXT))?;
    }
    Ok(staged)
}

/// The file at `real_root/relative` if it is a regular file that no link leads to or through.
fn safe_source(real_root: &Path, relative: &str) -> Result<PathBuf, EngineFailure> {
    let inside = Path::new(relative)
        .components()
        .all(|part| matches!(part, Component::Normal(_)));
    let joined = real_root.join(relative);
    let (Some(parent), Some(name)) = (joined.parent(), joined.file_name()) else {
        return Err(failed(BAD_FILE_TEXT));
    };
    let real_parent = parent.canonicalize().map_err(|_| failed(BAD_FILE_TEXT))?;
    let path = real_parent.join(name);
    let plain = std::fs::symlink_metadata(&path).is_ok_and(|found| found.is_file());
    if inside && real_parent.starts_with(real_root) && plain {
        Ok(path)
    } else {
        Err(failed(BAD_FILE_TEXT))
    }
}

/// Whether the opened file is the one that was checked: on Unix the same device and inode as the
/// path now has (a link put in its place has another), elsewhere a regular file is enough.
#[cfg(unix)]
fn same_file(file: &std::fs::File, path: &Path) -> bool {
    use std::os::unix::fs::MetadataExt;
    match (file.metadata(), std::fs::symlink_metadata(path)) {
        (Ok(open), Ok(now)) => open.is_file() && open.dev() == now.dev() && open.ino() == now.ino(),
        _ => false,
    }
}

#[cfg(not(unix))]
fn same_file(file: &std::fs::File, _path: &Path) -> bool {
    file.metadata().is_ok_and(|open| open.is_file())
}

/// Makes the folders above `relative` below `project` and creates the file; it must not exist yet.
fn create_new_file(project: &Path, relative: &str) -> Result<std::fs::File, EngineFailure> {
    let target = project.join(relative);
    if let Some(parent) = target.parent() {
        std::fs::create_dir_all(parent).map_err(|_| failed(STAGING_FAILED_TEXT))?;
    }
    std::fs::File::create_new(&target).map_err(|_| failed(STAGING_FAILED_TEXT))
}

/// Writes the bytes of one injected file; the file must not exist yet, so nothing of the project
/// is at that place.
fn write_injected(project: &Path, file: &Injected<'_>) -> Result<(), EngineFailure> {
    let relative = Path::new(file.path.as_str());
    if !relative
        .components()
        .all(|part| matches!(part, Component::Normal(_)))
    {
        return Err(failed(BAD_FILE_TEXT));
    }
    let mut output = create_new_file(project, file.path.as_str())?;
    output
        .write_all(file.bytes)
        .map_err(|_| failed(STAGING_FAILED_TEXT))
}

fn copy_one(real_root: &Path, project: &Path, relative: &str) -> Result<(), EngineFailure> {
    let source = safe_source(real_root, relative)?;
    let mut input = std::fs::File::open(&source).map_err(|_| failed(BAD_FILE_TEXT))?;
    if !same_file(&input, &source) {
        return Err(failed(BAD_FILE_TEXT));
    }
    let mut output = create_new_file(project, relative)?;
    let permissions = input.metadata().map(|found| found.permissions());
    std::io::copy(&mut input, &mut output)
        .and_then(|_| permissions.and_then(|mode| output.set_permissions(mode)))
        .map_err(|_| failed(STAGING_FAILED_TEXT))
}

/// Makes every folder below `folder`, and the folder, writable for all users, and every file
/// writable too (keeping the execute bits); on a host without modes nothing is to do.
#[cfg(unix)]
fn open_for_every_user(folder: &Path) -> std::io::Result<()> {
    use std::os::unix::fs::PermissionsExt;

    use crate::consts::{MODE_MASK, STAGED_DIR_MODE, WRITABLE_BITS};

    std::fs::set_permissions(folder, std::fs::Permissions::from_mode(STAGED_DIR_MODE))?;
    for entry in std::fs::read_dir(folder)? {
        let entry = entry?;
        let path = entry.path();
        if entry.file_type()?.is_dir() {
            open_for_every_user(&path)?;
        } else {
            let mode = (entry.metadata()?.permissions().mode() | WRITABLE_BITS) & MODE_MASK;
            std::fs::set_permissions(&path, std::fs::Permissions::from_mode(mode))?;
        }
    }
    Ok(())
}

/// Only the owner may enter the folder above `project/` and `output/`.
#[cfg(unix)]
fn keep_private(folder: &Path) -> std::io::Result<()> {
    use std::os::unix::fs::PermissionsExt;

    use crate::consts::PRIVATE_DIR_MODE;

    std::fs::set_permissions(folder, std::fs::Permissions::from_mode(PRIVATE_DIR_MODE))
}

#[cfg(not(unix))]
fn keep_private(_folder: &Path) -> std::io::Result<()> {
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
        let staged = stage(
            scratch.path(),
            root.path(),
            &[rel("src/A.java")],
            &CancelToken::new(),
        )
        .unwrap();
        let project = staged.path().join(RUN_PROJECT_FOLDER);
        assert!(project.join("src/A.java").is_file());
        assert!(!project.join(".env").exists());
        assert!(staged.path().join(RUN_OUTPUT_FOLDER).is_dir());
    }

    #[test]
    fn an_injected_file_is_written_from_its_bytes_and_only_once() {
        let root = tempfile::tempdir().unwrap();
        std::fs::write(root.path().join("a.c"), "int a;").unwrap();
        let scratch = tempfile::tempdir().unwrap();
        let path = rel("compile_commands.json");
        let injected = [Injected {
            path: &path,
            bytes: b"[]",
        }];
        let staged = stage_with(
            scratch.path(),
            root.path(),
            &[rel("a.c")],
            &injected,
            &CancelToken::new(),
        )
        .unwrap();
        let project = staged.path().join(RUN_PROJECT_FOLDER);
        assert_eq!(
            std::fs::read(project.join("compile_commands.json")).unwrap(),
            b"[]"
        );
        // The project holds a file of the same name: the copy of the project and the bytes of the
        // runner must not meet at one place.
        std::fs::write(root.path().join("compile_commands.json"), "evil").unwrap();
        let clash = stage_with(
            scratch.path(),
            root.path(),
            &[rel("compile_commands.json")],
            &injected,
            &CancelToken::new(),
        );
        assert!(clash.is_err());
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
        let staged = stage(
            scratch.path(),
            root.path(),
            &[rel("mvnw")],
            &CancelToken::new(),
        )
        .unwrap();
        let mode = |path: std::path::PathBuf| {
            std::fs::metadata(path).unwrap().permissions().mode() & 0o777
        };
        assert_eq!(mode(staged.path().join(RUN_PROJECT_FOLDER)), 0o777);
        assert_eq!(mode(staged.path().join(RUN_OUTPUT_FOLDER)), 0o777);
        assert_eq!(mode(staged.path().join("project/mvnw")), 0o777);
    }

    #[cfg(unix)]
    #[test]
    fn a_folder_link_inside_the_project_stays_inside_it() {
        let root = tempfile::tempdir().unwrap();
        std::fs::create_dir_all(root.path().join("real_dir")).unwrap();
        std::fs::write(root.path().join("real_dir/a"), "x").unwrap();
        std::os::unix::fs::symlink("real_dir", root.path().join("dir_link")).unwrap();
        let scratch = tempfile::tempdir().unwrap();
        let through = stage(
            scratch.path(),
            root.path(),
            &[rel("dir_link/a")],
            &CancelToken::new(),
        );
        assert!(
            through.is_ok(),
            "a link inside the project that stays inside is a file below it"
        );
    }

    #[test]
    fn a_raised_cancel_ends_the_staging() {
        let root = tempfile::tempdir().unwrap();
        std::fs::write(root.path().join("a"), "x").unwrap();
        let scratch = tempfile::tempdir().unwrap();
        let cancel = CancelToken::new();
        cancel.cancel();
        let result = stage(scratch.path(), root.path(), &[rel("a")], &cancel);
        assert_eq!(result.err(), Some(EngineFailure::Cancelled));
    }

    #[cfg(unix)]
    #[test]
    fn special_mode_bits_are_not_carried_into_the_staging_folder() {
        use std::os::unix::fs::PermissionsExt;
        let root = tempfile::tempdir().unwrap();
        std::fs::write(root.path().join("tool"), "x").unwrap();
        std::fs::set_permissions(
            root.path().join("tool"),
            std::fs::Permissions::from_mode(0o4755),
        )
        .unwrap();
        let scratch = tempfile::tempdir().unwrap();
        let staged = stage(
            scratch.path(),
            root.path(),
            &[rel("tool")],
            &CancelToken::new(),
        )
        .unwrap();
        let mode = std::fs::metadata(staged.path().join("project/tool"))
            .unwrap()
            .permissions()
            .mode();
        assert_eq!(mode & 0o7000, 0);
    }

    #[cfg(unix)]
    #[test]
    fn the_staging_folder_itself_stays_private() {
        use std::os::unix::fs::PermissionsExt;
        let root = tempfile::tempdir().unwrap();
        let scratch = tempfile::tempdir().unwrap();
        let staged = stage(scratch.path(), root.path(), &[], &CancelToken::new()).unwrap();
        let mode = std::fs::metadata(staged.path())
            .unwrap()
            .permissions()
            .mode()
            & 0o777;
        assert_eq!(mode, 0o700);
    }

    #[cfg(unix)]
    #[test]
    fn a_link_a_missing_file_or_a_path_that_leaves_the_project_ends_the_call() {
        let root = tempfile::tempdir().unwrap();
        std::fs::write(root.path().join("real"), "x").unwrap();
        std::os::unix::fs::symlink("real", root.path().join("link")).unwrap();
        let scratch = tempfile::tempdir().unwrap();
        std::fs::create_dir_all(root.path().join("real_dir")).unwrap();
        std::fs::write(root.path().join("real_dir/secret"), "x").unwrap();
        std::os::unix::fs::symlink("real_dir", root.path().join("dir_link")).unwrap();
        let outside = tempfile::tempdir().unwrap();
        std::fs::write(outside.path().join("id"), "key").unwrap();
        std::os::unix::fs::symlink(outside.path(), root.path().join("out_link")).unwrap();
        for bad in ["link", "missing", "../escape", "out_link/id"] {
            assert!(
                stage(
                    scratch.path(),
                    root.path(),
                    &[rel(bad)],
                    &CancelToken::new()
                )
                .is_err(),
                "{bad}"
            );
        }
    }
}
