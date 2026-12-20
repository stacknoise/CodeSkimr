//! Branch, commit and tag of a source, read only (ADR 0263, blueprint S-07).
#![allow(missing_docs)]

mod common;

use codeskimr_application::cancel::CancelToken;
use codeskimr_application::ports::{FetchedSource, SourceProvider};
use codeskimr_domain::{ProjectSource, RefLabel};
use codeskimr_source::{GitCache, SourceFetcher};
use common::{TestResult, TestStore, folder, git, write};
use std::path::Path;
use std::sync::Arc;

fn fetch_folder(dir: &Path) -> TestResult<FetchedSource> {
    let cache = tempfile::tempdir()?;
    let fetcher = SourceFetcher::new(
        GitCache::new(cache.path().to_path_buf()),
        Arc::new(TestStore::default()),
    );
    Ok(fetcher.fetch(&ProjectSource::Folder(folder(dir)?), &CancelToken::new())?)
}

fn repository(dir: &Path) -> TestResult {
    git(dir, &["init", "-q", "-b", "feature"])?;
    write(dir, "lib.rs", "fn one() {}")?;
    git(dir, &["add", "."])?;
    git(dir, &["commit", "-q", "-m", "one"])
}

#[test]
fn a_folder_with_a_repository_tells_commit_branch_and_tag() -> TestResult {
    let dir = tempfile::tempdir()?;
    repository(dir.path())?;
    git(dir.path(), &["tag", "v1.0"])?;
    git(dir.path(), &["tag", "-a", "v1.1", "-m", "annotated"])?;
    let fetched = fetch_folder(dir.path())?;
    assert_eq!(fetched.commit.map(|hash| hash.to_string().len()), Some(40));
    assert_eq!(
        fetched.refs.branch.as_ref().map(RefLabel::as_str),
        Some("feature")
    );
    assert_eq!(
        fetched.refs.tag.as_ref().map(RefLabel::as_str),
        Some("v1.1")
    );
    Ok(())
}

#[test]
fn a_detached_head_has_no_branch_and_a_later_commit_no_tag() -> TestResult {
    let dir = tempfile::tempdir()?;
    repository(dir.path())?;
    git(dir.path(), &["tag", "v1.0"])?;
    write(dir.path(), "lib.rs", "fn two() {}")?;
    git(dir.path(), &["commit", "-q", "-a", "-m", "two"])?;
    git(dir.path(), &["checkout", "-q", "--detach"])?;
    let fetched = fetch_folder(dir.path())?;
    assert!(fetched.commit.is_some());
    assert!(fetched.refs.branch.is_none());
    assert!(fetched.refs.tag.is_none());
    Ok(())
}

#[test]
fn a_folder_without_a_repository_has_no_refs() -> TestResult {
    let dir = tempfile::tempdir()?;
    write(dir.path(), "lib.rs", "fn one() {}")?;
    let fetched = fetch_folder(dir.path())?;
    assert!(fetched.commit.is_none());
    assert!(fetched.refs.branch.is_none() && fetched.refs.tag.is_none());
    Ok(())
}

#[test]
fn a_repository_that_borrows_objects_is_not_read() -> TestResult {
    let dir = tempfile::tempdir()?;
    repository(dir.path())?;
    write(
        dir.path(),
        ".git/objects/info/alternates",
        "/elsewhere/objects\n",
    )?;
    let fetched = fetch_folder(dir.path())?;
    assert!(fetched.commit.is_none());
    Ok(())
}

#[cfg(unix)]
#[test]
fn a_git_folder_that_is_a_link_is_not_read() -> TestResult {
    let outside = tempfile::tempdir()?;
    repository(outside.path())?;
    let dir = tempfile::tempdir()?;
    std::os::unix::fs::symlink(outside.path().join(".git"), dir.path().join(".git"))?;
    let fetched = fetch_folder(dir.path())?;
    assert!(fetched.commit.is_none());
    Ok(())
}

#[test]
fn a_git_file_that_leads_elsewhere_is_not_read() -> TestResult {
    let outside = tempfile::tempdir()?;
    repository(outside.path())?;
    let dir = tempfile::tempdir()?;
    let target = outside.path().join(".git");
    write(
        dir.path(),
        ".git",
        &format!("gitdir: {}\n", target.display()),
    )?;
    let fetched = fetch_folder(dir.path())?;
    assert!(fetched.commit.is_none());
    Ok(())
}
