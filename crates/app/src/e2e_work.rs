//! The remote and the timer of the end-to-end tests of the area "Work in progress" (ADR 0315).
//!
//! It exists only in the test build: the program clones over https and ssh and refuses a remote on
//! the local disk (`PRJ-101`). The test server of `e2e.rs` switches it on with the variable
//! `CODESKIMR_E2E_WORK`. It runs the real timer over a Git folder that the tests fill through the
//! lines `remote_branch <name>` and `remote_commit <name>` on standard input.

use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::Arc;

use codeskimr_application::events::EventBus;
use codeskimr_cli::GlobalOptions;
use codeskimr_storage::SqliteStore;
use tempfile::TempDir;

use crate::locations::Locations;
use crate::running::RunningScans;
use crate::serve::{Parts, serving_parts};

/// The variable that switches the area and its remote on in the test server.
pub(crate) const WORK_VARIABLE: &str = "CODESKIMR_E2E_WORK";
/// The line of the test server that names the address of the remote.
pub(crate) const REMOTE_LINE: &str = "E2E_REMOTE_URL=";
/// The line that says a command on the remote is done.
pub(crate) const REMOTE_DONE_LINE: &str = "E2E_REMOTE=done";
/// Seconds between two polls; the least the setting allows.
const POLL_SECONDS: &str = "15";
/// The folder of the remote: the name of the project that is added from it.
pub(crate) const REMOTE_NAME: &str = "shopremote";
const MAIN_BRANCH: &str = "main";
const AUTHOR_NAME: &str = "Example Author";
const AUTHOR_MAIL: &str = "author@example.org";
const BASE_FILE: &str = "orders.py";
const BASE_SOURCE: &str =
    "def total(items):\n    return sum(items)\n\n\ndef show(items):\n    return total(items)\n";
const WORK_FILE: &str = "discount.py";
const TASK_FOLDER: &str = ".codeskimr";
const TASK_FILE: &str = "task.md";
const TASK_TEXT: &str = "Add a discount to the total of an order.\n";

const GIT_INIT: &str = "init";
const GIT_ADD: [&str; 2] = ["add", "--all"];
const GIT_PROGRAM: &str = "git";
const GIT_CHECKOUT: &str = "checkout";
const GIT_QUIET: &str = "--quiet";
const GIT_NEW_BRANCH: &str = "-b";
const GIT_COMMIT: &str = "commit";
const GIT_MESSAGE: &str = "-m";
const GIT_CONFIG: &str = "-c";
const USER_NAME_KEY: &str = "user.name";
const USER_MAIL_KEY: &str = "user.email";
const COMMIT_BASE: &str = "Add orders";
const COMMIT_BRANCH: &str = "Add a discount";
const COMMIT_MORE: &str = "Round the discount";
const BRANCH_SOURCE: &str = "def discount(total):\n    return total - 1\n";
const MORE_SOURCE: &str = "\n\ndef rounded(total):\n    return round(discount(total))\n";
const SETTING_WORK: &str = "work.enabled";
const SETTING_POLL: &str = "work.poll_seconds";
const SETTING_ON: &str = "true";

/// A Git folder that plays the remote of a project: a `main` branch and the branches of agents.
pub(crate) struct TestRemote {
    /// Holds the folder of the remote, so that its name (the project name) is the same every time.
    _parent: TempDir,
    dir: PathBuf,
}

impl TestRemote {
    /// A remote with one commit on `main`.
    pub(crate) fn create() -> Self {
        let parent = tempfile::tempdir().unwrap();
        let dir = parent.path().join(REMOTE_NAME);
        std::fs::create_dir(&dir).unwrap();
        git(&dir, &[GIT_INIT, GIT_QUIET, GIT_NEW_BRANCH, MAIN_BRANCH]);
        std::fs::write(dir.join(BASE_FILE), BASE_SOURCE).unwrap();
        commit(&dir, COMMIT_BASE);
        Self {
            _parent: parent,
            dir,
        }
    }

    /// The address that a project is added with.
    pub(crate) fn url(&self) -> String {
        format!(
            "{}{}",
            crate::consts::LOCAL_REMOTE_PREFIX,
            self.dir.display()
        )
    }

    /// A new branch off `main` with a task file and one changed function.
    pub(crate) fn branch(&self, name: &str) {
        let path = self.dir.as_path();
        git(
            path,
            &[GIT_CHECKOUT, GIT_QUIET, GIT_NEW_BRANCH, name, MAIN_BRANCH],
        );
        std::fs::create_dir_all(path.join(TASK_FOLDER)).unwrap();
        std::fs::write(path.join(TASK_FOLDER).join(TASK_FILE), TASK_TEXT).unwrap();
        std::fs::write(path.join(WORK_FILE), BRANCH_SOURCE).unwrap();
        commit(path, COMMIT_BRANCH);
        checkout(path, MAIN_BRANCH);
    }

    /// One more commit on the branch `name`.
    pub(crate) fn add_commit(&self, name: &str) {
        let path = self.dir.as_path();
        checkout(path, name);
        let mut text = std::fs::read_to_string(path.join(WORK_FILE)).unwrap();
        text.push_str(MORE_SOURCE);
        std::fs::write(path.join(WORK_FILE), text).unwrap();
        commit(path, COMMIT_MORE);
        checkout(path, MAIN_BRANCH);
    }
}

fn checkout(dir: &Path, branch: &str) {
    git(dir, &[GIT_CHECKOUT, GIT_QUIET, branch]);
}

fn commit(dir: &Path, message: &str) {
    git(dir, &GIT_ADD);
    git(dir, &[GIT_COMMIT, GIT_QUIET, GIT_MESSAGE, message]);
}

fn git(dir: &Path, args: &[&str]) {
    let name = format!("{USER_NAME_KEY}={AUTHOR_NAME}");
    let mail = format!("{USER_MAIL_KEY}={AUTHOR_MAIL}");
    let status = Command::new(GIT_PROGRAM)
        .current_dir(dir)
        .args([GIT_CONFIG, &name, GIT_CONFIG, &mail])
        .args(args)
        .status()
        .unwrap();
    assert!(status.success());
}

/// The server parts of the running program over one catalog, with the area switched on and a
/// short poll interval; a remote on the local disk counts as a Git address from here on.
pub(crate) fn work_parts(
    options: &GlobalOptions,
    locations: &Locations,
    events: EventBus,
) -> (Parts, Arc<SqliteStore>) {
    crate::source_arg::e2e_local::allow();
    let mut options = options.clone();
    options
        .overrides
        .push((SETTING_WORK.to_owned(), SETTING_ON.to_owned()));
    options
        .overrides
        .push((SETTING_POLL.to_owned(), POLL_SECONDS.to_owned()));
    let config = crate::config_files::load(locations, &options, None).unwrap();
    let catalog = crate::wiring::open_store(locations, &config).unwrap();
    let secrets = crate::memory_keystore::secrets();
    let parts = serving_parts(
        &catalog,
        &config,
        (&options, locations),
        (events, &secrets),
        RunningScans::default(),
    )
    .unwrap();
    (parts, catalog)
}
