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

#[test]
fn the_configuration_of_the_repository_runs_and_includes_nothing() -> TestResult {
    let dir = tempfile::tempdir()?;
    repository(dir.path())?;
    let marker = dir.path().join("ran");
    let include = dir.path().join("included");
    write(
        dir.path(),
        "included",
        "[core]\n\tfsmonitor = false\n\tsshCommand = included\n",
    )?;
    let config = format!(
        "\n[core]\n\tfsmonitor = touch {marker}\n[include]\n\tpath = {include}\n[includeIf \"gitdir:**\"]\n\tpath = {include}\n",
        marker = marker.display(),
        include = include.display(),
    );
    let path = dir.path().join(".git/config");
    let mut text = std::fs::read_to_string(&path)?;
    text.push_str(&config);
    std::fs::write(&path, text)?;
    write(
        dir.path(),
        ".git/hooks/post-checkout",
        "#!/bin/sh\ntouch ran\n",
    )?;
    let fetched = fetch_folder(dir.path())?;
    assert!(fetched.commit.is_some(), "the repository is still read");
    assert!(!marker.exists(), "no program of the configuration ran");
    Ok(())
}

#[test]
fn a_worktree_that_points_at_a_repository_elsewhere_is_not_read() -> TestResult {
    let dir = tempfile::tempdir()?;
    repository(dir.path())?;
    write(dir.path(), ".git/commondir", "/elsewhere\n")?;
    assert!(fetch_folder(dir.path())?.commit.is_none());
    Ok(())
}

#[cfg(unix)]
#[test]
fn a_link_inside_the_git_folder_is_not_followed() -> TestResult {
    for name in ["HEAD", "refs", "objects"] {
        let dir = tempfile::tempdir()?;
        repository(dir.path())?;
        let outside = tempfile::tempdir()?;
        let inside = dir.path().join(".git").join(name);
        let moved = outside.path().join(name);
        std::fs::rename(&inside, &moved)?;
        std::os::unix::fs::symlink(&moved, &inside)?;
        assert!(fetch_folder(dir.path())?.commit.is_none(), "{name}");
    }
    Ok(())
}

#[test]
fn a_broken_or_oversized_tag_object_gives_no_tag_and_does_not_stop_the_read() -> TestResult {
    let dir = tempfile::tempdir()?;
    repository(dir.path())?;
    let big = "x".repeat(100 * 1024);
    git(dir.path(), &["tag", "-a", "big", "-m", &big])?;
    git(dir.path(), &["tag", "-a", "broken", "-m", "will be broken"])?;
    let id = git_output(dir.path(), &["rev-parse", "broken"])?;
    let object = dir
        .path()
        .join(".git/objects")
        .join(&id[..2])
        .join(&id[2..]);
    std::fs::remove_file(&object)?;
    std::fs::write(&object, b"not an object")?;
    let fetched = fetch_folder(dir.path())?;
    assert!(fetched.commit.is_some());
    assert!(fetched.refs.tag.is_none());
    Ok(())
}

#[test]
fn a_long_name_is_kept_whole_for_the_app_to_mask_before_it_cuts() -> TestResult {
    let dir = tempfile::tempdir()?;
    git(dir.path(), &["init", "-q", "-b", "main"])?;
    write(dir.path(), "lib.rs", "fn one() {}")?;
    git(dir.path(), &["add", "."])?;
    git(dir.path(), &["commit", "-q", "-m", "one"])?;
    let long = format!("b{}", "a".repeat(200));
    git(dir.path(), &["checkout", "-q", "-b", &long])?;
    let fetched = fetch_folder(dir.path())?;
    let name = fetched.refs.branch.ok_or("no branch")?;
    assert_eq!(
        name.as_str(),
        long,
        "the adapter does not cut a secret in half"
    );
    Ok(())
}

#[cfg(unix)]
#[test]
fn a_repository_of_another_owner_is_not_read() -> TestResult {
    use std::os::unix::fs::MetadataExt;
    let dir = tempfile::tempdir()?;
    repository(dir.path())?;
    let own = std::fs::metadata(dir.path())?.uid();
    let other = own + 1;
    // Only a process that may give files away (root) can make the situation; others skip it.
    let changed = walk(&dir.path().join(".git"))
        .into_iter()
        .chain([dir.path().to_path_buf(), dir.path().join(".git")])
        .all(|path| std::os::unix::fs::lchown(&path, Some(other), None).is_ok());
    if changed {
        assert!(fetch_folder(dir.path())?.commit.is_none());
    }
    Ok(())
}

#[cfg(unix)]
fn walk(root: &Path) -> Vec<std::path::PathBuf> {
    let mut found = Vec::new();
    if let Ok(entries) = std::fs::read_dir(root) {
        for entry in entries.flatten() {
            found.push(entry.path());
            if entry.path().is_dir() {
                found.extend(walk(&entry.path()));
            }
        }
    }
    found
}

fn git_output(dir: &Path, args: &[&str]) -> TestResult<String> {
    let output = std::process::Command::new("git")
        .current_dir(dir)
        .args(args)
        .output()?;
    Ok(String::from_utf8(output.stdout)?.trim().to_owned())
}
