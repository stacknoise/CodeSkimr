//! `WalkBrowser`: files, lines, languages and markers per folder.
#![allow(missing_docs)]

mod common;

use codeskimr_application::cancel::CancelToken;
use codeskimr_application::ports::{BrowsedFolder, FolderBrowser};
use codeskimr_codes::{Coded, ErrorCode};
use codeskimr_source::{DiscoveryConfig, WalkBrowser};
use common::{TestResult, folder, languages, write};

fn browser(max_total_bytes: u64) -> TestResult<WalkBrowser> {
    Ok(WalkBrowser::new(
        DiscoveryConfig {
            excluded_folders: vec!["target".to_owned()],
            max_total_bytes,
        },
        languages()?,
        vec!["Cargo.toml".to_owned(), "*.csproj".to_owned()],
    ))
}

fn paths(folders: &[BrowsedFolder]) -> Vec<&str> {
    folders.iter().map(|folder| folder.path.as_str()).collect()
}

fn at<'a>(folders: &'a [BrowsedFolder], path: &str) -> TestResult<&'a BrowsedFolder> {
    Ok(folders
        .iter()
        .find(|folder| folder.path == path)
        .ok_or(path.to_owned())?)
}

#[test]
fn counts_files_and_lines_at_and_below_each_folder() -> TestResult {
    let dir = tempfile::tempdir()?;
    write(dir.path(), "src/backend/a.rs", "fn a() {}\nfn b() {}\n")?;
    write(dir.path(), "src/backend/deep/c.rs", "fn c() {}")?;
    write(
        dir.path(),
        "src/web/run.py",
        "print(1)\nprint(2)\nprint(3)\n",
    )?;
    let folders = browser(u64::MAX)?.browse(&folder(dir.path())?, &CancelToken::new())?;
    assert_eq!(
        paths(&folders),
        ["", "src", "src/backend", "src/backend/deep", "src/web"]
    );
    assert_eq!((at(&folders, "")?.files, at(&folders, "")?.lines), (3, 6));
    assert_eq!(
        (
            at(&folders, "src/backend")?.files,
            at(&folders, "src/backend")?.lines
        ),
        (2, 3)
    );
    assert_eq!(
        (
            at(&folders, "src/web")?.files,
            at(&folders, "src/web")?.lines
        ),
        (1, 3)
    );
    Ok(())
}

#[test]
fn names_the_languages_most_files_first() -> TestResult {
    let dir = tempfile::tempdir()?;
    write(dir.path(), "app/a.py", "x")?;
    write(dir.path(), "app/b.rs", "x")?;
    write(dir.path(), "app/c.rs", "x")?;
    let folders = browser(u64::MAX)?.browse(&folder(dir.path())?, &CancelToken::new())?;
    let found: Vec<(&str, u64)> = at(&folders, "app")?
        .languages
        .iter()
        .map(|item| (item.language.as_str(), item.files))
        .collect();
    assert_eq!(found, [("rust", 2), ("python", 1)]);
    Ok(())
}

#[test]
fn finds_markers_by_name_and_by_ending_in_their_own_folder() -> TestResult {
    let dir = tempfile::tempdir()?;
    write(dir.path(), "core/Cargo.toml", "[package]")?;
    write(dir.path(), "core/src/lib.rs", "x")?;
    write(dir.path(), "shop/Shop.CSPROJ", "<Project/>")?;
    write(dir.path(), "shop/readme.md", "x")?;
    let folders = browser(u64::MAX)?.browse(&folder(dir.path())?, &CancelToken::new())?;
    assert_eq!(at(&folders, "core")?.markers, ["Cargo.toml"]);
    assert_eq!(at(&folders, "core/src")?.markers, Vec::<String>::new());
    assert_eq!(at(&folders, "shop")?.markers, ["Shop.CSPROJ"]);
    assert_eq!(at(&folders, "")?.markers, Vec::<String>::new());
    Ok(())
}

#[test]
fn leaves_out_folders_without_code_and_markers() -> TestResult {
    let dir = tempfile::tempdir()?;
    write(dir.path(), "docs/notes.txt", "text")?;
    write(dir.path(), "src/a.rs", "x")?;
    let folders = browser(u64::MAX)?.browse(&folder(dir.path())?, &CancelToken::new())?;
    assert_eq!(paths(&folders), ["", "src"]);
    Ok(())
}

#[test]
fn honours_gitignore_and_excluded_folders_like_a_scan() -> TestResult {
    let dir = tempfile::tempdir()?;
    write(dir.path(), ".gitignore", "generated/\n")?;
    write(dir.path(), "generated/g.rs", "x")?;
    write(dir.path(), "target/debug/b.rs", "x")?;
    write(dir.path(), "kept/k.rs", "x")?;
    let folders = browser(u64::MAX)?.browse(&folder(dir.path())?, &CancelToken::new())?;
    assert_eq!(paths(&folders), ["", "kept"]);
    Ok(())
}

#[test]
fn counts_a_last_line_without_a_break_and_an_empty_file() -> TestResult {
    let dir = tempfile::tempdir()?;
    write(dir.path(), "a.rs", "one\ntwo")?;
    write(dir.path(), "b.rs", "")?;
    let folders = browser(u64::MAX)?.browse(&folder(dir.path())?, &CancelToken::new())?;
    assert_eq!((at(&folders, "")?.files, at(&folders, "")?.lines), (2, 2));
    Ok(())
}

#[test]
fn fails_like_a_scan_when_the_files_are_too_large() -> TestResult {
    let dir = tempfile::tempdir()?;
    write(dir.path(), "a.rs", "fn a() {}")?;
    let failed = browser(1)?.browse(&folder(dir.path())?, &CancelToken::new());
    assert_eq!(failed.unwrap_err().code(), ErrorCode::SourceTooLarge);
    Ok(())
}

#[test]
fn a_folder_with_more_entries_than_the_limit_fails_like_one_that_is_too_large() -> TestResult {
    let dir = tempfile::tempdir()?;
    for name in ["a.rs", "b.rs", "c.rs"] {
        write(dir.path(), name, "fn f() {}")?;
    }
    let error = browser(u64::MAX)?
        .with_entry_limit(2)
        .browse(&folder(dir.path())?, &CancelToken::new())
        .unwrap_err();
    assert_eq!(error.code(), ErrorCode::SourceTooLarge);
    let enough = browser(u64::MAX)?
        .with_entry_limit(4)
        .browse(&folder(dir.path())?, &CancelToken::new())?;
    assert_eq!(enough.len(), 1);
    Ok(())
}
