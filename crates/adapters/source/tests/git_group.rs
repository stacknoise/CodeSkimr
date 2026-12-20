//! Git sources with sub projects (ADR 0256): the probe clone and the sparse shared clone.
#![allow(missing_docs)]

mod common;

use std::path::Path;

use std::sync::Arc;

use codeskimr_application::cancel::CancelToken;
use codeskimr_application::ports::{FetchedSource, SourceHold, SourceProvider, SubPlacement};
use codeskimr_codes::{Coded, ErrorCode};
use codeskimr_domain::{BranchName, GitUrl, ProjectSource, RelativePath};
use codeskimr_source::{
    DiscoveryConfig, GitCache, GitProbe, SourceFetcher, SparseSet, WalkBrowser,
};
use common::{TestResult, TestStore, git, languages, origin_with, write};

fn origin(dir: &Path) -> TestResult<GitUrl> {
    origin_with(
        dir,
        &[
            ("src/backend/a.rs", "fn a() {}\nfn b() {}\n"),
            ("src/backend/Cargo.toml", "[package]\n"),
            ("src/web/run.py", "print(1)\n"),
            ("target/skip.rs", "fn skip() {}\n"),
            ("docs/readme.md", "text\n"),
        ],
    )
}

/// An origin, the folder of a cache and the cache of it.
fn shared_clone() -> TestResult<(tempfile::TempDir, tempfile::TempDir, GitUrl, GitCache)> {
    let remote = tempfile::tempdir()?;
    let cache = tempfile::tempdir()?;
    let url = origin(remote.path())?;
    let git_cache = GitCache::new(cache.path().to_path_buf());
    Ok((remote, cache, url, git_cache))
}

fn probe(cache: &Path) -> TestResult<GitProbe> {
    probe_with_limit(cache, u64::MAX)
}

fn probe_with_limit(cache: &Path, max_total_bytes: u64) -> TestResult<GitProbe> {
    let browser = WalkBrowser::new(
        DiscoveryConfig {
            excluded_folders: vec!["target".to_owned()],
            max_total_bytes,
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
    let (_remote, _cache, url, git_cache) = shared_clone()?;
    let set = |folders: &[&str]| -> TestResult<SparseSet> {
        let folders: Result<Vec<_>, _> = folders.iter().map(|f| RelativePath::new(*f)).collect();
        Ok(SparseSet::new(&folders?))
    };
    let cancel = CancelToken::new();
    let mut first = git_cache.fetch_sparse(
        (&url, &main_branch()?),
        (None, &cancel),
        Some(&set(&["src/backend"])?),
    )?;
    // The scan of the first fetch is over: the clone may be swapped again.
    first.hold = SourceHold::default();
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

/// The folders of the origin and the cache (kept alive), the source and its fetcher.
type SharedSource = (
    Box<[tempfile::TempDir; 2]>,
    ProjectSource,
    SourceFetcher<TestStore>,
);

/// A Git source with the fetcher of a cache, the origin and the cache folder kept alive.
fn shared_source() -> TestResult<(
    Box<[tempfile::TempDir; 2]>,
    ProjectSource,
    SourceFetcher<TestStore>,
)> {
    let remote = tempfile::tempdir()?;
    let cache = tempfile::tempdir()?;
    let source = ProjectSource::Git {
        url: origin(remote.path())?,
        branch: main_branch()?,
        credential: None,
    };
    let fetcher = SourceFetcher::new(
        GitCache::new(cache.path().to_path_buf()),
        Arc::new(TestStore::default()),
    );
    Ok((Box::new([remote, cache]), source, fetcher))
}

/// The two folders of the sub projects of the shared clone.
const SUB_FOLDERS: [&str; 2] = ["src/backend", "src/web"];

/// The source, its fetcher, and the fetch of the folder `src/backend`, whose scan is still going.
fn with_backend_fetched() -> TestResult<(SharedSource, FetchedSource)> {
    let (dirs, source, fetcher) = shared_source()?;
    let backend = fetcher.fetch_placed(
        &source,
        &placed("src/backend", &SUB_FOLDERS)?,
        &CancelToken::new(),
    )?;
    Ok(((dirs, source, fetcher), backend))
}

#[test]
fn a_sub_project_scans_its_folder_in_the_shared_clone_and_a_bad_path_is_refused() -> TestResult {
    let ((_dirs, source, fetcher), mut backend) = with_backend_fetched()?;
    let both = SUB_FOLDERS;
    let cancel = CancelToken::new();
    backend.hold = SourceHold::default();
    let mut web = fetcher.fetch_placed(&source, &placed("src/web", &both)?, &cancel)?;
    assert!(Path::new(backend.root.as_str()).join("a.rs").is_file());
    assert!(Path::new(web.root.as_str()).join("run.py").is_file());
    assert_eq!(backend.commit, web.commit);
    web.hold = SourceHold::default();
    let error = fetcher
        .fetch_placed(&source, &placed("docs", &both)?, &cancel)
        .unwrap_err();
    assert_eq!(error.code(), ErrorCode::SubPathInvalid);
    Ok(())
}

#[test]
fn a_probe_over_the_size_limit_is_refused_by_the_size_of_the_files() -> TestResult {
    let remote = tempfile::tempdir()?;
    let cache = tempfile::tempdir()?;
    let url = origin(remote.path())?;
    // The code of the commit is 21 bytes of Rust, 10 of Python and 10 of Cargo.toml.
    let error = probe_with_limit(cache.path(), 20)?
        .browse(&url, &main_branch()?, None, &CancelToken::new())
        .unwrap_err();
    assert_eq!(error.code(), ErrorCode::SourceTooLarge);
    // Files that have no known language count against a multiple of the limit.
    write(remote.path(), "assets/blob.bin", &"x".repeat(400))?;
    git(remote.path(), &["add", "."])?;
    git(remote.path(), &["commit", "-q", "-m", "two"])?;
    let error = probe_with_limit(cache.path(), 50)?
        .browse(&url, &main_branch()?, None, &CancelToken::new())
        .unwrap_err();
    assert_eq!(error.code(), ErrorCode::SourceTooLarge);
    assert_eq!(leftovers(cache.path()), 0);
    Ok(())
}

#[cfg(unix)]
#[test]
fn the_folder_of_the_probe_clones_belongs_to_the_owner_alone() -> TestResult {
    use std::os::unix::fs::PermissionsExt;
    let remote = tempfile::tempdir()?;
    let cache = tempfile::tempdir()?;
    let url = origin(remote.path())?;
    probe(cache.path())?.browse(&url, &main_branch()?, None, &CancelToken::new())?;
    let mode = std::fs::metadata(cache.path().join(".probes"))?
        .permissions()
        .mode();
    assert_eq!(mode & 0o777, 0o700);
    Ok(())
}

/// How long a fetch that must wait is given before the test says that it waits.
const STILL_WAITING: std::time::Duration = std::time::Duration::from_millis(500);

/// The longest the test waits for a fetch that has to end.
const MUST_END: std::time::Duration = std::time::Duration::from_secs(30);

#[test]
fn a_fetch_waits_for_the_scan_that_reads_the_clone_and_a_cancel_ends_every_wait() -> TestResult {
    let (_remote, _cache, url, git_cache) = shared_clone()?;
    let branch = main_branch()?;
    let fetch =
        |cancel: &CancelToken| git_cache.fetch_sparse((&url, &branch), (None, cancel), None);
    let mut scan = fetch(&CancelToken::new())?;
    let (second_cancel, third_cancel) = (CancelToken::new(), CancelToken::new());
    let (ended, outcome) = std::sync::mpsc::channel();
    std::thread::scope(|scope| -> TestResult {
        let second = scope.spawn(|| {
            let result = fetch(&second_cancel).is_err();
            let _ = ended.send(());
            result
        });
        // The second fetch waits for the scan; the third waits for the turn of the second.
        assert!(outcome.recv_timeout(STILL_WAITING).is_err());
        let third = scope.spawn(|| fetch(&third_cancel).is_err());
        assert!(outcome.recv_timeout(STILL_WAITING).is_err());
        third_cancel.cancel();
        assert!(third.join().map_err(|_| "third fetch panicked")?);
        second_cancel.cancel();
        outcome.recv_timeout(MUST_END)?;
        assert!(second.join().map_err(|_| "second fetch panicked")?);
        Ok(())
    })?;
    scan.hold = SourceHold::default();
    assert!(fetch(&CancelToken::new()).is_ok());
    Ok(())
}

#[test]
fn two_sub_projects_of_one_clone_are_scanned_one_after_the_other() -> TestResult {
    let ((_dirs, source, fetcher), mut backend) = with_backend_fetched()?;
    let both = SUB_FOLDERS;
    let cancel = CancelToken::new();
    let wanted = placed("src/web", &both)?;
    let (ended, outcome) = std::sync::mpsc::channel();
    std::thread::scope(|scope| -> TestResult {
        let web = scope.spawn(|| {
            let result = fetcher.fetch_placed(&source, &wanted, &cancel);
            let _ = ended.send(());
            result
        });
        assert!(outcome.recv_timeout(STILL_WAITING).is_err());
        backend.hold = SourceHold::default();
        outcome.recv_timeout(MUST_END)?;
        let web = web.join().map_err(|_| "web fetch panicked")??;
        assert!(Path::new(web.root.as_str()).join("run.py").is_file());
        Ok(())
    })
}
