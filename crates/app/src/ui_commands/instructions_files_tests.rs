//! The checks of the paths of the import and the export of the instructions (ADR 0153): nothing
//! leaves the project folder, no link is followed, and no file is replaced without a request.

use std::fs;
use std::path::Path;

use codeskimr_codes::{Coded, ErrorCode};
use codeskimr_domain::{FolderPath, ProjectSource};

use super::instructions_files::{
    Target, Wrote, candidates, create_failing, export_name, export_target, folder_of, read_import,
    write_export,
};

// The tests with links are `cfg(unix)`: on Windows a link needs a privilege (or developer mode)
// that the CI runner does not give, and a junction has no function in the standard library. They
// are left out there on purpose; the checks they cover (`symlink_metadata` for every part, the
// real path against the folder) are the same code on every platform, and the race that Windows
// keeps is named in blueprint S-07.

const MAX: usize = 64;
const NOT_ALLOWED: ErrorCode = ErrorCode::InstructionPathNotAllowed;

fn project() -> tempfile::TempDir {
    tempfile::tempdir().unwrap()
}

fn refused(root: &Path, path: &str) -> ErrorCode {
    read_import(root, path, MAX).unwrap_err().code()
}

#[test]
fn a_text_file_inside_the_folder_is_read_with_its_hash() {
    let root = project();
    fs::create_dir_all(root.path().join("docs")).unwrap();
    fs::write(root.path().join("docs/RULES.md"), "Reserve first.").unwrap();
    let file = read_import(root.path(), "docs/RULES.md", MAX).unwrap();
    assert_eq!(file.text, "Reserve first.");
    assert_eq!(file.name, "RULES.md");
    assert_eq!(file.path, "docs/RULES.md");
    assert_eq!(
        file.hash,
        blake3::hash(b"Reserve first.").to_hex().to_string()
    );
}

#[test]
fn a_path_that_leaves_the_folder_or_is_not_plain_is_refused() {
    let root = project();
    let outside = project();
    fs::write(outside.path().join("SECRET.md"), "x").unwrap();
    fs::write(root.path().join("A.md"), "x").unwrap();
    let absolute = outside.path().join("SECRET.md").display().to_string();
    for path in [
        "../SECRET.md",
        "docs/../../SECRET.md",
        "./A.md",
        "",
        "/etc/passwd.md",
        absolute.as_str(),
        "A.md\0",
        "dir/",
    ] {
        assert_eq!(refused(root.path(), path), NOT_ALLOWED, "{path:?}");
    }
}

#[test]
fn only_text_extensions_a_regular_file_and_utf8_are_read() {
    let root = project();
    fs::write(root.path().join("run.sh"), "rm -rf /").unwrap();
    fs::create_dir_all(root.path().join("folder.md")).unwrap();
    fs::write(root.path().join("binary.md"), [0xff, 0xfe, 0x00]).unwrap();
    for path in ["run.sh", "folder.md", "binary.md", "missing.md"] {
        assert_eq!(refused(root.path(), path), NOT_ALLOWED, "{path}");
    }
}

#[test]
fn a_file_over_the_limit_is_too_large_however_it_is_measured() {
    let root = project();
    fs::write(root.path().join("BIG.md"), "x".repeat(MAX + 1)).unwrap();
    assert_eq!(
        refused(root.path(), "BIG.md"),
        ErrorCode::InstructionTextTooLarge
    );
    fs::write(root.path().join("EDGE.md"), "x".repeat(MAX)).unwrap();
    assert!(read_import(root.path(), "EDGE.md", MAX).is_ok());
}

#[cfg(unix)]
#[test]
fn a_link_is_never_followed_neither_a_file_nor_a_folder_on_the_way() {
    use std::os::unix::fs::symlink;

    let root = project();
    let outside = project();
    fs::write(outside.path().join("SECRET.md"), "outside").unwrap();
    symlink(
        outside.path().join("SECRET.md"),
        root.path().join("LINK.md"),
    )
    .unwrap();
    symlink(outside.path(), root.path().join("linked")).unwrap();
    fs::write(root.path().join("REAL.md"), "inside").unwrap();
    symlink(root.path().join("REAL.md"), root.path().join("INNER.md")).unwrap();
    for path in ["LINK.md", "linked/SECRET.md", "INNER.md"] {
        assert_eq!(refused(root.path(), path), NOT_ALLOWED, "{path}");
    }
}

#[test]
fn the_candidates_are_the_known_files_at_the_root_that_exist() {
    let root = project();
    fs::write(root.path().join("CLAUDE.md"), "abc").unwrap();
    fs::write(root.path().join("NOTES.md"), "x").unwrap();
    fs::create_dir_all(root.path().join("AGENTS.md")).unwrap();
    assert_eq!(candidates(root.path()), vec![("CLAUDE.md".to_owned(), 3)]);
}

#[test]
fn a_git_project_has_no_folder_to_read_from_or_write_to() {
    let root = project();
    let folder = ProjectSource::Folder(FolderPath::new(root.path().display().to_string()).unwrap());
    assert!(folder_of(&folder).is_ok());
    let gone = ProjectSource::Folder(FolderPath::new("/no/such/folder/for/codeskimr").unwrap());
    assert_eq!(folder_of(&gone).unwrap_err().code(), NOT_ALLOWED);
}

#[test]
fn an_export_writes_only_the_fixed_names() {
    assert_eq!(export_name("CLAUDE.md").unwrap(), "CLAUDE.md");
    for name in [
        "BLUEPRINT.md",
        "../CLAUDE.md",
        "docs/CLAUDE.md",
        "claude.md",
        "",
    ] {
        assert_eq!(export_name(name).unwrap_err().code(), NOT_ALLOWED, "{name}");
        let root = project();
        let wrote = write_export(root.path(), name, ("x", true));
        assert_eq!(wrote.unwrap_err().code(), NOT_ALLOWED, "{name}");
        assert!(fs::read_dir(root.path()).unwrap().next().is_none());
    }
}

#[test]
fn an_export_replaces_a_file_only_when_asked() {
    let root = project();
    assert_eq!(
        write_export(root.path(), "CLAUDE.md", ("first", false)).unwrap(),
        Wrote::Written
    );
    assert_eq!(
        write_export(root.path(), "CLAUDE.md", ("second", false)).unwrap(),
        Wrote::Exists
    );
    assert_eq!(
        fs::read_to_string(root.path().join("CLAUDE.md")).unwrap(),
        "first"
    );
    assert_eq!(
        write_export(root.path(), "CLAUDE.md", ("second", true)).unwrap(),
        Wrote::Written
    );
    assert_eq!(
        fs::read_to_string(root.path().join("CLAUDE.md")).unwrap(),
        "second"
    );
    let leftovers = fs::read_dir(root.path()).unwrap().count();
    assert_eq!(leftovers, 1, "no temporary file stays");
}

#[cfg(unix)]
#[test]
fn an_export_never_writes_through_a_link_or_over_a_folder() {
    use std::os::unix::fs::symlink;

    let root = project();
    let outside = project();
    fs::write(outside.path().join("target.txt"), "keep").unwrap();
    symlink(
        outside.path().join("target.txt"),
        root.path().join("CLAUDE.md"),
    )
    .unwrap();
    fs::create_dir_all(root.path().join("AGENTS.md")).unwrap();
    for name in ["CLAUDE.md", "AGENTS.md"] {
        for replace in [false, true] {
            let wrote = write_export(root.path(), name, ("overwritten", replace));
            assert_eq!(wrote.unwrap_err().code(), NOT_ALLOWED, "{name} {replace}");
        }
    }
    assert_eq!(
        fs::read_to_string(outside.path().join("target.txt")).unwrap(),
        "keep"
    );
}

#[test]
fn a_file_that_cannot_be_filled_is_removed_again() {
    let root = project();
    let path = root.path().join("CLAUDE.md");
    assert!(create_failing(&path).is_err());
    assert!(!path.exists(), "no half file stays");
    fs::write(&path, "mine").unwrap();
    assert!(create_failing(&path).is_err());
    assert_eq!(
        fs::read_to_string(&path).unwrap(),
        "mine",
        "a file of someone else stays"
    );
}

#[test]
fn the_target_of_an_export_is_free_a_file_or_blocked() {
    let root = project();
    assert_eq!(export_target(root.path(), "CLAUDE.md"), Target::Free);
    fs::write(root.path().join("CLAUDE.md"), "x").unwrap();
    assert_eq!(export_target(root.path(), "CLAUDE.md"), Target::File);
    fs::create_dir(root.path().join("AGENTS.md")).unwrap();
    assert_eq!(export_target(root.path(), "AGENTS.md"), Target::Blocked);
    #[cfg(unix)]
    {
        fs::remove_file(root.path().join("CLAUDE.md")).unwrap();
        fs::write(root.path().join("real.md"), "x").unwrap();
        std::os::unix::fs::symlink(root.path().join("real.md"), root.path().join("CLAUDE.md"))
            .unwrap();
        assert_eq!(export_target(root.path(), "CLAUDE.md"), Target::Blocked);
    }
}
