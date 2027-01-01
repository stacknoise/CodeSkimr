//! Tests of the scan of the base of a comparison (ADR 0305): the base is scanned from the history
//! of the clone, stored apart, and the work folder is gone afterwards (tests only).

use std::fs;
use std::path::Path;
use std::process::Command;
use std::sync::Arc;

use codeskimr_application::cancel::CancelToken;
use codeskimr_application::compare::{BaseKind, BaseRequest};
use codeskimr_application::error::CodedError;
use codeskimr_application::events::EventBus;
use codeskimr_application::ports::CodeIndex;
use codeskimr_application::ports::{ProjectGroups, SubProjectRequest};
use codeskimr_cli::{BaseArg, GlobalOptions, ScanArgs};
use codeskimr_codes::{Coded, ErrorCode};
use codeskimr_domain::{
    FolderPath, ProjectName, ProjectSource, RelativePath, ScanMode, ScanOrigin,
};

use serde_json::{Value, json};

use super::base::request_of;
use super::{Session, open, prepare};
use crate::base_work_dir::{BaseWorkDir, base_dir, sweep_leftovers};
use crate::config_files;
use crate::locations::Locations;
use crate::mcp_http_tests::locations;
use crate::memory_keystore::secrets;
use crate::tool_check_tests::ask;
use crate::ui_commands::command_api;
use crate::wiring::open_store;

fn git(dir: &Path, args: &[&str]) {
    let done = Command::new("git")
        .current_dir(dir)
        .args([
            "-c",
            "user.name=Ada Lovelace",
            "-c",
            "user.email=ada@example.com",
        ])
        .args(args)
        .status()
        .unwrap();
    assert!(done.success(), "git {args:?}");
}

fn commit(dir: &Path, text: &str) {
    fs::write(dir.join("lib.rs"), text).unwrap();
    git(dir, &["add", "."]);
    git(dir, &["commit", "-q", "-m", "change"]);
}

struct World {
    root: tempfile::TempDir,
    locations: Locations,
}

impl World {
    fn new(with_history: bool) -> Self {
        let root = tempfile::tempdir().unwrap();
        let project = root.path().join("app");
        fs::create_dir_all(&project).unwrap();
        if with_history {
            git(&project, &["init", "-q", "-b", "main"]);
            commit(&project, "pub fn one() {}\n");
            git(&project, &["tag", "v1"]);
            commit(
                &project,
                "pub fn one() {}\npub fn two() {}\npub fn three() {}\n",
            );
        } else {
            fs::write(project.join("lib.rs"), "pub fn one() {}\n").unwrap();
        }
        let locations = locations(&root.path().join("data"));
        Self { root, locations }
    }

    fn session(&self) -> Session {
        self.session_with(&GlobalOptions::default())
    }

    fn session_with(&self, global: &GlobalOptions) -> Session {
        let args = ScanArgs {
            base: None,
            source: self.root.path().join("app").to_string_lossy().into_owned(),
            branch: None,
            credential: None,
            json: false,
            watch: false,
            name: None,
        };
        let spec = prepare(&args).unwrap();
        open(spec, global, &self.locations, &secrets()).unwrap()
    }

    fn base(&self, session: &Session, kind: BaseKind, name: &str) -> Result<u32, CodedError> {
        let request = BaseRequest::parse(kind, name).unwrap();
        session
            .scan_base(&self.locations, &request, ScanOrigin::Terminal)
            .map(|summary| summary.symbols)
    }

    /// How many work folders are left; lock files stay on purpose.
    fn leftover_folders(&self) -> usize {
        fs::read_dir(base_dir(&self.locations)).map_or(0, |entries| {
            entries
                .flatten()
                .filter(|entry| entry.path().is_dir())
                .count()
        })
    }
}

#[test]
fn a_base_scan_reads_the_old_state_and_leaves_the_history_alone() {
    let world = World::new(true);
    let session = world.session();
    let now = session.scan_quick(ScanMode::Full).unwrap().symbols;
    let symbols = world.base(&session, BaseKind::Tag, "v1").unwrap();
    assert_eq!(
        now - symbols,
        2,
        "the tree of the tag has two functions less"
    );
    let config = config_files::load(&world.locations, &GlobalOptions::default(), None).unwrap();
    let store = open_store(&world.locations, &config).unwrap();
    let scans = store.scan_history(session.project.id).unwrap();
    let marks: Vec<bool> = scans.iter().map(|scan| scan.base_scan).collect();
    assert_eq!(marks.iter().filter(|mark| **mark).count(), 1);
    assert_eq!(marks.len(), 2);
    assert_eq!(world.leftover_folders(), 0, "the work folder is deleted");
}

impl World {
    /// Scans the tag `name` with `session` and expects the failure `code` and no work folder.
    fn assert_fails(&self, session: &Session, name: &str, code: ErrorCode) {
        let error = self.base(session, BaseKind::Tag, name).unwrap_err();
        assert_eq!(error.code(), code);
        assert_eq!(self.leftover_folders(), 0);
    }
}

#[test]
fn a_source_without_history_has_no_base_and_leaves_no_folder() {
    let world = World::new(false);
    world.assert_fails(&world.session(), "v1", ErrorCode::BaseWorkFailed);
}

#[test]
fn a_name_that_fits_no_commit_is_not_found_and_leaves_no_folder() {
    let world = World::new(true);
    world.assert_fails(&world.session(), "v9", ErrorCode::BaseNotFound);
}

#[test]
fn a_leftover_folder_is_deleted_unless_its_lock_is_held() {
    let world = World::new(false);
    let base = base_dir(&world.locations);
    for name in ["free", "busy"] {
        fs::create_dir_all(base.join(name)).unwrap();
        fs::write(base.join(name).join("file.txt"), "x").unwrap();
        fs::write(base.join(format!("{name}.lock")), "").unwrap();
    }
    let held = fs::File::options()
        .read(true)
        .write(true)
        .open(base.join("busy.lock"))
        .unwrap();
    fs4::FileExt::try_lock(&held).unwrap();
    sweep_leftovers(&world.locations);
    assert!(!base.join("free").exists());
    assert!(base.join("busy").join("file.txt").exists());
    fs4::FileExt::unlock(&held).unwrap();
}

/// What the screens of the history show, as the commands answer it.
fn screens(api: &Arc<codeskimr_server::CommandApi>, project: u64) -> Vec<Value> {
    let mut answers: Vec<Value> = ["explorer.outline", "stats.overview", "stats.hotspots"]
        .iter()
        .map(|id| ask(api, id, json!({ "project": project })))
        .collect();
    let mut listed = ask(api, "projects.list", Value::Null);
    // The file of the project grows by the rows of the base; that is meant.
    for project in listed.as_array_mut().unwrap() {
        project["database"]["size_bytes"] = Value::Null;
    }
    answers.push(listed);
    answers
}

#[test]
fn a_real_base_scan_changes_nothing_the_history_screens_show() {
    let world = World::new(true);
    let session = world.session();
    session.scan_quick(ScanMode::Full).unwrap();
    let project = session.project.id.get();
    let api = Arc::new(
        command_api(
            &GlobalOptions::default(),
            &world.locations,
            EventBus::new(),
            secrets(),
        )
        .unwrap(),
    );
    let screens_before = screens(&api, project);
    world.base(&session, BaseKind::Tag, "v1").unwrap();
    assert_eq!(screens(&api, project), screens_before);
}

#[test]
fn a_hostile_name_or_a_state_that_is_no_commit_is_refused_before_anything_is_read() {
    for base in [
        BaseArg::Tag("../outside".to_owned()),
        BaseArg::Branch("--upload-pack=run".to_owned()),
        BaseArg::Commit("main".to_owned()),
        BaseArg::Snapshot(4),
        BaseArg::Release("v1".to_owned()),
    ] {
        let error = request_of(&base).unwrap_err();
        assert_eq!(error.code(), ErrorCode::RequestInvalid, "{base:?}");
    }
}

#[test]
fn the_errors_of_a_base_scan_name_no_path_of_the_machine() {
    let world = World::new(true);
    let session = world.session();
    let root = world.root.path().to_string_lossy().into_owned();
    for name in ["v9", "deadbeef"] {
        let kind = if name == "v9" {
            BaseKind::Tag
        } else {
            BaseKind::Commit
        };
        let error = world.base(&session, kind, name).unwrap_err();
        assert!(!format!("{error:?} {error}").contains(&root));
    }
    let bare = World::new(false);
    let error = bare.base(&bare.session(), BaseKind::Tag, "v1").unwrap_err();
    assert!(
        !format!("{error:?} {error}").contains(&bare.root.path().to_string_lossy().into_owned())
    );
}

#[test]
fn a_tree_over_a_limit_fails_with_a_code_and_leaves_no_folder() {
    let world = World::new(true);
    let global = GlobalOptions {
        overrides: vec![("compare.base_scan_max_bytes".to_owned(), "1".to_owned())],
        ..GlobalOptions::default()
    };
    world.assert_fails(
        &world.session_with(&global),
        "v1",
        ErrorCode::BaseWorkFailed,
    );
}

#[test]
fn a_project_file_in_the_base_commit_changes_nothing_about_the_scan() {
    let world = World::new(true);
    let session = world.session();
    let project = world.root.path().join("app");
    fs::create_dir_all(project.join("src")).unwrap();
    fs::write(project.join("src/other.rs"), "pub fn other() {}\n").unwrap();
    // Foreign file of the base commit: it would hide the folder `src` if it counted.
    fs::write(
        project.join(".codeskimr.toml"),
        "[scan]\nexcluded_folders = [\"src\"]\n",
    )
    .unwrap();
    git(&project, &["add", "-f", "."]);
    git(&project, &["commit", "-q", "-m", "more"]);
    git(&project, &["tag", "v2"]);
    let request = BaseRequest::parse(BaseKind::Tag, "v2").unwrap();
    let summary = session
        .scan_base(&world.locations, &request, ScanOrigin::Terminal)
        .unwrap();
    assert_eq!(
        summary.files, 2,
        "src/other.rs is scanned although the file excludes it"
    );
}

/// A configuration that allows one base scan per hour.
fn one_start_per_hour() -> GlobalOptions {
    GlobalOptions {
        overrides: vec![("compare.base_scan_per_hour".to_owned(), "1".to_owned())],
        ..GlobalOptions::default()
    }
}

#[test]
fn the_start_over_the_hourly_limit_is_refused_and_leaves_no_folder() {
    let world = World::new(true);
    let session = world.session_with(&one_start_per_hour());
    world.base(&session, BaseKind::Tag, "v1").unwrap();
    world.assert_fails(&session, "v1", ErrorCode::BaseScanRateLimited);
}

#[test]
fn a_start_that_fails_on_a_running_scan_of_the_same_state_uses_up_no_start() {
    let world = World::new(true);
    let session = world.session_with(&one_start_per_hour());
    let commit = codeskimr_domain::CommitHash::new(
        codeskimr_source::resolve_base_commit(
            &world.root.path().join("app"),
            &BaseRequest::parse(BaseKind::Tag, "v1").unwrap(),
        )
        .unwrap()
        .as_str(),
    )
    .unwrap();
    let running = BaseWorkDir::claim(&world.locations, session.project.id, &commit).unwrap();
    world.assert_fails(&session, "v1", ErrorCode::SnapshotInProgress);
    drop(running);
    world.base(&session, BaseKind::Tag, "v1").unwrap();
}

#[test]
fn a_fetch_for_a_missing_name_is_counted_before_it_and_only_once() {
    let world = World::new(true);
    let session = world.session_with(&one_start_per_hour());
    let calls = std::cell::Cell::new(0_u32);
    let fetch = |_: &BaseRequest| {
        calls.set(calls.get() + 1);
        Ok(())
    };
    let request = BaseRequest::parse(BaseKind::Tag, "v9").unwrap();
    let first = session.write_base(&world.locations, &request, &fetch);
    assert_eq!(first.err().map(|e| e.code()), Some(ErrorCode::BaseNotFound));
    assert_eq!(calls.get(), 1, "the missing name is fetched once");
    let second = session.write_base(&world.locations, &request, &fetch);
    assert_eq!(
        second.err().map(|e| e.code()),
        Some(ErrorCode::BaseScanRateLimited)
    );
    assert_eq!(
        calls.get(),
        1,
        "a start over the limit does not touch the network"
    );
}

#[test]
fn the_stop_token_is_handed_out_first_and_stops_the_whole_base_scan() {
    let world = World::new(true);
    let session = world.session();
    let request = BaseRequest::parse(BaseKind::Tag, "v1").unwrap();
    // The caller raises the token as soon as it gets it, before the fetch or the tree.
    let error = session
        .scan_base_in_browser(
            &world.locations,
            &request,
            (&|token| token.cancel(), &CancelToken::new()),
        )
        .unwrap_err();
    assert_eq!(error.code(), ErrorCode::ScanCancelled);
    assert_eq!(world.leftover_folders(), 0, "the work folder is deleted");
}

#[test]
fn a_stop_token_of_the_caller_ends_the_scan_without_the_button() {
    let world = World::new(true);
    let session = world.session();
    let request = BaseRequest::parse(BaseKind::Tag, "v1").unwrap();
    let stop = CancelToken::new();
    stop.cancel();
    let error = session
        .scan_base_in_browser(&world.locations, &request, (&|_| {}, &stop))
        .unwrap_err();
    assert_eq!(error.code(), ErrorCode::ScanCancelled);
    assert_eq!(world.leftover_folders(), 0, "the work folder is deleted");
}

/// A repository with a folder `web` that holds a sub project, a tag on the first commit and one
/// more function in `web` after it; the main project and the sub project are registered.
fn repository_with_a_sub_project(root: &Path, locations: &Locations) -> std::path::PathBuf {
    let repo = root.join("app");
    let web = repo.join("web");
    fs::create_dir_all(&web).unwrap();
    git(&repo, &["init", "-q", "-b", "main"]);
    fs::write(repo.join("main.rs"), "pub fn outside() {}\n").unwrap();
    fs::write(web.join("lib.rs"), "pub fn one() {}\n").unwrap();
    git(&repo, &["add", "."]);
    git(&repo, &["commit", "-q", "-m", "first"]);
    git(&repo, &["tag", "v1"]);
    fs::write(web.join("lib.rs"), "pub fn one() {}\npub fn two() {}\n").unwrap();
    git(&repo, &["commit", "-q", "-am", "second"]);
    let config = config_files::load(locations, &GlobalOptions::default(), None).unwrap();
    let store = open_store(locations, &config).unwrap();
    let folder = |path: &Path| {
        ProjectSource::Folder(FolderPath::new(path.to_string_lossy().into_owned()).unwrap())
    };
    let sub = SubProjectRequest {
        name: ProjectName::new("web").unwrap(),
        path: RelativePath::new("web").unwrap(),
        source: folder(&web),
    };
    let name = ProjectName::new("main").unwrap();
    store.add_group(name, folder(&repo), &[sub]).unwrap();
    web
}

#[test]
fn a_sub_project_of_a_folder_project_has_a_base_from_the_repository_above() {
    let root = tempfile::tempdir().unwrap();
    let locations = locations(&root.path().join("data"));
    let web = repository_with_a_sub_project(root.path(), &locations);
    let args = ScanArgs {
        base: None,
        source: web.to_string_lossy().into_owned(),
        branch: None,
        credential: None,
        json: false,
        watch: false,
        name: None,
    };
    let spec = prepare(&args).unwrap();
    let session = open(spec, &GlobalOptions::default(), &locations, &secrets()).unwrap();
    let now = session.scan_quick(ScanMode::Full).unwrap().symbols;
    let request = BaseRequest::parse(BaseKind::Tag, "v1").unwrap();
    let scan = session.scan_base(&locations, &request, ScanOrigin::Terminal);
    assert_eq!(
        now - scan.unwrap().symbols,
        1,
        "the folder of the sub project only"
    );
}

/// A configuration that keeps one base snapshot and allows one base scan per hour.
fn one_kept_one_start() -> GlobalOptions {
    let mut global = one_start_per_hour();
    global
        .overrides
        .push(("compare.base_snapshots_kept".to_owned(), "1".to_owned()));
    global
}

impl World {
    /// How many scans of the project the history marks as base scans.
    fn base_scans(&self, session: &Session) -> usize {
        let config = config_files::load(&self.locations, &GlobalOptions::default(), None).unwrap();
        let store = open_store(&self.locations, &config).unwrap();
        let scans = store.scan_history(session.project.id).unwrap();
        scans.iter().filter(|scan| scan.base_scan).count()
    }
}

#[test]
fn a_scan_of_a_work_state_hides_no_base_of_the_user_and_uses_up_none_of_their_starts() {
    let world = World::new(true);
    let session = world.session_with(&one_kept_one_start());
    session.scan_quick(ScanMode::Full).unwrap();
    world.base(&session, BaseKind::Tag, "v1").unwrap();
    let work = world.session_with(&one_kept_one_start()).for_work_states();
    world.base(&work, BaseKind::Branch, "main").unwrap();
    assert_eq!(world.base_scans(&session), 2, "the base of the user stays");
    world.assert_fails(&session, "v1", ErrorCode::BaseScanRateLimited);
}
