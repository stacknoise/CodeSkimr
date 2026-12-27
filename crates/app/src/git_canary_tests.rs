//! The canary suite S-02 for the Git history (ADR 0263, point 12 j): a real repository whose
//! commit holds a canary address, a canary name and a canary token, read by the reader of the
//! app and stored in a real database. The bytes of the database file and its log are searched.
//!
//! REST carries stored Git data since the package 3 and has its canary case in
//! `security_git_tests`; MCP, the console and the exports show none (`git_console_canary_tests`,
//! `git_export_canary_tests` and the scan of `tests/git_data_guard.rs`).

use std::fs;
use std::num::NonZeroU32;
use std::path::Path;
use std::process::Command;

use codeskimr_application::ports::GitHistoryStore;
use codeskimr_domain::{
    AuthorDisplay, FolderPath, GitHistorySettings, Project, ProjectId, ProjectName, ProjectSource,
};
use codeskimr_storage::ProjectDb;

use crate::git_history_reader::read_all;

pub(crate) const ADDRESS: &str = "gwen.canary@mail.example";
pub(crate) const NAME: &str = "Gwen Canary-Person";
pub(crate) const TOKEN: &str = "ghp_CANARYbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb";
/// The ticket number the subject names.
pub(crate) const TICKET: &str = "7";
/// What stays of the subject: the control that the commit was stored at all.
pub(crate) const KEPT: &str = "fix the parser";
const PROJECT: ProjectId = ProjectId::new(1);

pub(crate) fn git(dir: &Path, args: &[&str]) {
    let status = Command::new("git")
        .current_dir(dir)
        .env("GIT_AUTHOR_NAME", NAME)
        .env("GIT_AUTHOR_EMAIL", ADDRESS)
        .env("GIT_COMMITTER_NAME", NAME)
        .env("GIT_COMMITTER_EMAIL", ADDRESS)
        .args(args)
        .status()
        .unwrap();
    assert!(status.success());
}

/// Turns `dir`, which holds files already, into a repository with one commit that carries the
/// canaries.
pub(crate) fn commit_canaries(dir: &Path) {
    git(dir, &["init", "-q", "-b", "main"]);
    git(dir, &["add", "-A"]);
    git(
        dir,
        &[
            "commit",
            "-q",
            "-m",
            &format!("{KEPT} #{TICKET} with {TOKEN}"),
        ],
    );
}

/// What no channel but the screens of the Git history may show: the canaries and the subject.
pub(crate) const HIDDEN: [&str; 4] = [ADDRESS, NAME, "ghp_CANARY", KEPT];

/// The settings of a project that keeps names, with or without names in the exports.
pub(crate) fn names_kept(names_in_exports: bool) -> GitHistorySettings {
    GitHistorySettings {
        enabled: true,
        display: AuthorDisplay::Name,
        names_in_exports,
        ..GitHistorySettings::default()
    }
}

/// A repository with one commit that carries the canaries.
fn repository() -> tempfile::TempDir {
    repository_of(&format!("{TOKEN}.txt"))
}

/// The same, with the one file under the name `file`.
pub(crate) fn repository_of(file: &str) -> tempfile::TempDir {
    repository_with(file, "x")
}

/// The same, with the one file under the name `file` holding `content`.
pub(crate) fn repository_with(file: &str, content: &str) -> tempfile::TempDir {
    let dir = tempfile::tempdir().unwrap();
    git(dir.path(), &["init", "-q", "-b", "main"]);
    fs::write(dir.path().join(file), content).unwrap();
    git(dir.path(), &["add", file]);
    git(
        dir.path(),
        &[
            "commit",
            "-q",
            "-m",
            &format!("{KEPT} #{TICKET} with {TOKEN}"),
        ],
    );
    dir
}

fn store(db: &Path, folder: &Path) -> ProjectDb {
    let store = ProjectDb::open(db, NonZeroU32::new(3).unwrap()).unwrap();
    let project = Project {
        id: PROJECT,
        name: ProjectName::new("canary").unwrap(),
        source: ProjectSource::Folder(FolderPath::new(folder.to_str().unwrap()).unwrap()),
        layers: Vec::new(),
    };
    store.save_project(&project).unwrap();
    store
}

fn show(store: &ProjectDb, display: AuthorDisplay) {
    let settings = GitHistorySettings {
        enabled: true,
        display,
        ..GitHistorySettings::default()
    };
    store.store_git_settings(PROJECT, &settings).unwrap();
}

/// A repository with the canaries, a database in a folder of its own and the commits of the
/// repository read and stored under `display`.
fn imported(display: AuthorDisplay) -> (tempfile::TempDir, std::path::PathBuf, ProjectDb) {
    let (repo, data, db, store) = imported_with_repo(display);
    drop(repo);
    (data, db, store)
}

/// The same, with the repository kept for a second reading.
fn imported_with_repo(
    display: AuthorDisplay,
) -> (
    tempfile::TempDir,
    tempfile::TempDir,
    std::path::PathBuf,
    ProjectDb,
) {
    let repo = repository();
    let data = tempfile::tempdir().unwrap();
    let db = data.path().join("project.db");
    let store = store(&db, repo.path());
    show(&store, display);
    store
        .import_git_commits(PROJECT, &read_all(repo.path()))
        .unwrap();
    (repo, data, db, store)
}

/// The bytes of the database file and of its log, as text.
fn stored_bytes(db: &Path) -> String {
    let log = format!("{}-wal", db.display());
    [fs::read(db), fs::read(log)]
        .into_iter()
        .flatten()
        .map(|bytes| String::from_utf8_lossy(&bytes).into_owned())
        .collect()
}

#[test]
fn the_address_the_token_and_without_the_setting_the_name_are_in_no_byte_of_the_database() {
    let (_data, db, _store) = imported(AuthorDisplay::Pseudonym);
    let bytes = stored_bytes(&db);
    assert!(bytes.contains(KEPT), "the commit is stored");
    for canary in [ADDRESS, NAME, "ghp_CANARY"] {
        assert!(!bytes.contains(canary), "{canary} is in the database");
    }
}

#[test]
fn a_name_is_kept_only_while_the_display_keeps_names_and_is_erased_when_it_changes() {
    let (_data, db, store) = imported(AuthorDisplay::Name);
    let kept = stored_bytes(&db);
    assert!(kept.contains(NAME), "the name is kept for the display Name");
    for canary in [ADDRESS, "ghp_CANARY"] {
        assert!(!kept.contains(canary), "{canary} is in the database");
    }
    show(&store, AuthorDisplay::Pseudonym);
    assert!(
        !stored_bytes(&db).contains(NAME),
        "the name outlives the change of the display"
    );
}

#[test]
fn a_new_reading_under_the_display_name_takes_the_erased_name_from_the_repository_again() {
    let (repo, data, db, store) = imported_with_repo(AuthorDisplay::Name);
    show(&store, AuthorDisplay::Pseudonym);
    assert!(!stored_bytes(&db).contains(NAME));
    show(&store, AuthorDisplay::Name);
    store
        .import_git_commits(PROJECT, &read_all(repo.path()))
        .unwrap();
    assert!(stored_bytes(&db).contains(NAME));
    drop(data);
}
