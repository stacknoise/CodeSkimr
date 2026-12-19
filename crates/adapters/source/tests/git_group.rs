//! Git sources with sub projects (ADR 0256): the probe clone and the sparse shared clone.
#![allow(missing_docs)]

mod common;

use std::path::Path;

use std::sync::Arc;

use codeskimr_application::cancel::CancelToken;
use codeskimr_application::ports::{SourceProvider, SubPlacement};
use codeskimr_codes::{Coded, ErrorCode};
use codeskimr_domain::{BranchName, GitUrl, ProjectSource, RelativePath};
use codeskimr_source::{
    DiscoveryConfig, GitCache, GitProbe, SourceFetcher, SparseSet, WalkBrowser,
};
use common::{TestResult, TestStore, git, languages, write};

fn origin(dir: &Path) -> TestResult<GitUrl> {
    git(dir, &["init", "-q", "-b", "main"])?;
    write(dir, "src/backend/a.rs", "fn a() {}\nfn b() {}\n")?;
    write(dir, "src/backend/Cargo.toml", "[package]\n")?;
    write(dir, "src/web/run.py", "print(1)\n")?;
    write(dir, "target/skip.rs", "fn skip() {}\n")?;
    write(dir, "docs/readme.md", "text\n")?;
    git(dir, &["add", "."])?;
    git(dir, &["commit", "-q", "-m", "one"])?;
    Ok(GitUrl::new(format!("file://{}", dir.display()))?)
}

fn probe(cache: &Path) -> TestResult<GitProbe> {
    let browser = WalkBrowser::new(
        DiscoveryConfig {
            excluded_folders: vec!["target".to_owned()],
            max_total_bytes: u64::MAX,
        },
        languages()?,
        vec!["Cargo.toml".to_owned()],
    );
    Ok(GitProbe::new(cache, browser))
}

fn main_branch() -> TestResult<BranchName> {
    Ok(BranchName::new("main")?)
}

fn leftovers(cache: &Path) -> usize {
    std::fs::read_dir(cache.join(".probes")).map_or(0, |entries| entries.flatten().count())
}

#[test]
fn the_probe_counts_the_tree_and_leaves_nothing_behind() -> TestResult {
    let remote = tempfile::tempdir()?;
    let cache = tempfile::tempdir()?;
    let url = origin(remote.path())?;
    let folders = probe(cache.path())?.browse(&url, &main_branch()?, None, &CancelToken::new())?;
    let paths: Vec<&str> = folders.iter().map(|folder| folder.path.as_str()).collect();
    assert_eq!(paths, ["", "src", "src/backend", "src/web"]);
    let backend = folders.iter().find(|folder| folder.path == "src/backend");
    assert_eq!(
        backend.map(|folder| (folder.files, folder.lines)),
        Some((1, 2))
    );
    assert_eq!(
        backend.map(|folder| folder.markers.clone()),
        Some(vec!["Cargo.toml".to_owned()])
    );
    assert_eq!(leftovers(cache.path()), 0);
    Ok(())
}

#[test]
fn a_failed_probe_leaves_nothing_behind_and_a_leftover_is_cleaned_up() -> TestResult {
    let cache = tempfile::tempdir()?;
    let url = GitUrl::new("file:///does/not/exist")?;
    let probe = probe(cache.path())?;
    assert!(
        probe
            .browse(&url, &main_branch()?, None, &CancelToken::new())
            .is_err()
    );
    assert_eq!(leftovers(cache.path()), 0);
    write(cache.path(), ".probes/probe-1-x-2/file", "x")?;
    write(cache.path(), ".probes/probe-3-y-4/file", "x")?;
    write(cache.path(), ".probes/keep-me/file", "x")?;
    let old = std::time::SystemTime::now() - std::time::Duration::from_secs(3_600);
    for name in ["probe-1-x-2/file", "probe-1-x-2", "keep-me/file", "keep-me"] {
        let path = cache.path().join(".probes").join(name);
        let file = std::fs::File::open(&path)?;
        file.set_modified(old)?;
    }
    probe.clean_up();
    // The one that is old goes, the one that was just written (a probe that may still run) and
    // the one without the prefix stay.
    assert!(!cache.path().join(".probes/probe-1-x-2").exists());
    assert!(cache.path().join(".probes/probe-3-y-4").exists());
    assert!(cache.path().join(".probes/keep-me").exists());
    Ok(())
}

#[test]
fn a_cancelled_probe_fails() -> TestResult {
    let remote = tempfile::tempdir()?;
    let cache = tempfile::tempdir()?;
    let url = origin(remote.path())?;
    let cancel = CancelToken::new();
    cancel.cancel();
    assert!(
        probe(cache.path())?
            .browse(&url, &main_branch()?, None, &cancel)
            .is_err()
    );
    assert_eq!(leftovers(cache.path()), 0);
    Ok(())
}

#[test]
fn a_sparse_clone_writes_only_the_folders_of_the_set_and_grows_with_it() -> TestResult {
    let remote = tempfile::tempdir()?;
    let cache = tempfile::tempdir()?;
    let url = origin(remote.path())?;
    let git_cache = GitCache::new(cache.path().to_path_buf());
    let set = |folders: &[&str]| -> TestResult<SparseSet> {
        let folders: Result<Vec<_>, _> = folders.iter().map(|f| RelativePath::new(*f)).collect();
        Ok(SparseSet::new(&folders?))
    };
    let cancel = CancelToken::new();
    let first = git_cache.fetch_sparse(
        (&url, &main_branch()?),
        (None, &cancel),
        Some(&set(&["src/backend"])?),
    )?;
    let root = Path::new(first.root.as_str());
    assert!(root.join("src/backend/a.rs").is_file());
    assert!(!root.join("src/web").exists());
    assert!(!root.join("docs").exists());
    let second = git_cache.fetch_sparse(
        (&url, &main_branch()?),
        (None, &cancel),
        Some(&set(&["src/backend", "src/web"])?),
    )?;
    let root = Path::new(second.root.as_str());
    assert!(root.join("src/backend/a.rs").is_file());
    assert!(root.join("src/web/run.py").is_file());
    assert!(!root.join("docs").exists());
    assert_eq!(first.commit, second.commit);
    Ok(())
}

fn placed(path: &str, set: &[&str]) -> TestResult<SubPlacement> {
    let set: Result<Vec<_>, _> = set
        .iter()
        .map(|folder| RelativePath::new(*folder))
        .collect();
    Ok(SubPlacement {
        path: RelativePath::new(path)?,
        set: set?,
    })
}

#[test]
fn a_sub_project_scans_its_folder_in_the_shared_clone_and_a_bad_path_is_refused() -> TestResult {
    let remote = tempfile::tempdir()?;
    let cache = tempfile::tempdir()?;
    let url = origin(remote.path())?;
    let source = ProjectSource::Git {
        url,
        branch: main_branch()?,
        credential: None,
    };
    let fetcher = SourceFetcher::new(
        GitCache::new(cache.path().to_path_buf()),
        Arc::new(TestStore::default()),
    );
    let both = ["src/backend", "src/web"];
    let cancel = CancelToken::new();
    let backend = fetcher.fetch_placed(&source, &placed("src/backend", &both)?, &cancel)?;
    let web = fetcher.fetch_placed(&source, &placed("src/web", &both)?, &cancel)?;
    assert!(Path::new(backend.root.as_str()).join("a.rs").is_file());
    assert!(Path::new(web.root.as_str()).join("run.py").is_file());
    assert_eq!(backend.commit, web.commit);
    let error = fetcher
        .fetch_placed(&source, &placed("docs", &both)?, &cancel)
        .unwrap_err();
    assert_eq!(error.code(), ErrorCode::SubPathInvalid);
    Ok(())
}
