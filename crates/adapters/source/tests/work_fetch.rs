//! The fetch of the tip of a followed branch (ADR 0315).
#![allow(missing_docs)]

mod common;

use std::path::Path;
use std::sync::Arc;

use codeskimr_application::cancel::CancelToken;
use codeskimr_application::ports::SourceProvider;
use codeskimr_codes::{Coded, ErrorCode};
use codeskimr_domain::{BranchName, GitUrl, ProjectSource, WorkId};
use codeskimr_source::{BaseFetchLimits, GitCache, SourceFetcher};
use common::{TestResult, TestStore, git, origin_with, write};

const WIDE: BaseFetchLimits = BaseFetchLimits {
    seconds: 60,
    bytes: 1 << 30,
};
const DEPTH: u32 = 5;
const WORK: WorkId = WorkId::new(7);

struct World {
    _remote: tempfile::TempDir,
    cache: GitCache,
    _cache_dir: tempfile::TempDir,
    url: GitUrl,
    branch: BranchName,
}

/// A remote with `main` and a branch `claude/example` that is one commit ahead, and a clone of `main`.
fn world() -> TestResult<World> {
    let remote = tempfile::tempdir()?;
    let url = origin_with(remote.path(), &[("a.txt", "one")])?;
    git(remote.path(), &["checkout", "-q", "-b", "claude/example"])?;
    write(remote.path(), "a.txt", "two")?;
    git(remote.path(), &["commit", "-q", "-am", "two"])?;
    git(remote.path(), &["checkout", "-q", "main"])?;
    let cache_dir = tempfile::tempdir()?;
    let cache = GitCache::new(cache_dir.path().to_path_buf());
    let branch = BranchName::new("main")?;
    let source = ProjectSource::Git {
        url: url.clone(),
        branch: branch.clone(),
        credential: None,
    };
    SourceFetcher::new(cache.clone(), Arc::new(TestStore::default()))
        .fetch(&source, &CancelToken::new())?;
    Ok(World {
        _remote: remote,
        cache,
        _cache_dir: cache_dir,
        url,
        branch,
    })
}

impl World {
    fn fetch(&self, name: &str, limits: BaseFetchLimits) -> Result<(), ErrorCode> {
        self.cache
            .fetch_work_tip(
                (&self.url, &self.branch),
                (WORK, name, DEPTH),
                (None, &CancelToken::new()),
                limits,
            )
            .map_err(|error| error.code())
    }

    fn clone_dir(&self) -> std::path::PathBuf {
        self.cache.checkout_dir(&self.url, &self.branch)
    }
}

fn git_output(dir: &Path, args: &[&str]) -> TestResult<String> {
    let out = std::process::Command::new("git")
        .current_dir(dir)
        .args(args)
        .output()?;
    Ok(String::from_utf8(out.stdout)?.trim().to_owned())
}

#[test]
fn the_tip_lands_in_the_namespace_of_its_work_and_head_does_not_move() -> TestResult {
    let world = world()?;
    let head = git_output(&world.clone_dir(), &["rev-parse", "HEAD"])?;
    world.fetch("claude/example", WIDE).unwrap();
    assert_eq!(
        git_output(&world.clone_dir(), &["rev-parse", "HEAD"])?,
        head
    );
    let refs = git_output(&world.clone_dir(), &["for-each-ref", "--format=%(refname)"])?;
    assert!(
        refs.contains("refs/codeskimr/work/7/claude/example"),
        "{refs}"
    );
    assert!(!refs.contains("refs/heads/claude"), "{refs}");
    Ok(())
}

#[test]
fn a_branch_that_the_remote_lacks_is_wrk_302_and_a_hostile_name_too() -> TestResult {
    let world = world()?;
    for name in ["gone", "a:b", "*", "-f"] {
        assert_eq!(
            world.fetch(name, WIDE),
            Err(ErrorCode::WorkBranchNotOnRemote),
            "{name}"
        );
    }
    Ok(())
}

#[test]
fn a_limit_is_wrk_301_and_nothing_is_kept() -> TestResult {
    let world = world()?;
    let tight = BaseFetchLimits {
        seconds: 60,
        bytes: 0,
    };
    assert_eq!(
        world.fetch("claude/example", tight),
        Err(ErrorCode::WorkFetchOverLimit)
    );
    let refs = git_output(&world.clone_dir(), &["for-each-ref", "--format=%(refname)"])?;
    assert!(!refs.contains("codeskimr/work"), "{refs}");
    Ok(())
}
