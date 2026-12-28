//! Tests of the scan of the base of a comparison (ADR 0305): the base is scanned from the history
//! of the clone, stored apart, and the work folder is gone afterwards (tests only).

use std::fs;
use std::path::Path;
use std::process::Command;
use std::sync::Arc;

use codeskimr_application::compare::{BaseKind, BaseRequest};
use codeskimr_application::error::CodedError;
use codeskimr_application::events::EventBus;
use codeskimr_application::ports::CodeIndex;
use codeskimr_cli::{BaseArg, GlobalOptions, ScanArgs};
use codeskimr_codes::{Coded, ErrorCode};
use codeskimr_domain::{ScanMode, ScanOrigin};

use serde_json::{Value, json};

use super::base::request_of;
use super::{Session, open, prepare};
use crate::base_work_dir::{base_dir, sweep_leftovers};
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
        open(spec, &GlobalOptions::default(), &self.locations, &secrets()).unwrap()
    }

    fn base(&self, session: &Session, kind: BaseKind, name: &str) -> Result<u32, CodedError> {
        let request = BaseRequest::parse(kind, name).unwrap();
        session
            .scan_base(&self.locations, &request, ScanOrigin::Terminal)
            .map(|summary| summary.symbols)
    }

    fn leftovers(&self) -> usize {
        fs::read_dir(base_dir(&self.locations)).map_or(0, Iterator::count)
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
    assert_eq!(world.leftovers(), 0, "the work folder is deleted");
}

#[test]
fn a_source_without_history_has_no_base_and_leaves_no_folder() {
    let world = World::new(false);
    let session = world.session();
    let error = world.base(&session, BaseKind::Tag, "v1").unwrap_err();
    assert_eq!(error.code(), ErrorCode::BaseWorkFailed);
    assert_eq!(world.leftovers(), 0);
}

#[test]
fn a_name_that_fits_no_commit_is_not_found_and_leaves_no_folder() {
    let world = World::new(true);
    let session = world.session();
    let error = world.base(&session, BaseKind::Tag, "v9").unwrap_err();
    assert_eq!(error.code(), ErrorCode::BaseNotFound);
    assert_eq!(world.leftovers(), 0);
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
    assert!(!base.join("free.lock").exists());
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
