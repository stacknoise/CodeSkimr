use codeskimr_application::cancel::CancelToken;
use codeskimr_domain::{FolderPath, LanguageId};
use serde_json::json;

use super::*;
use crate::consts::{BROWSE_MAX_RUNNING, BROWSE_REQUEST_MAX_CHARS};
use crate::sources::MainSources;
use codeskimr_application::ports::BrowsedLanguage;
use codeskimr_codes::Coded;

/// Answers with the folders it was given and never touches the disk.
struct Told(Vec<BrowsedFolder>);

impl FolderBrowser for Told {
    fn browse(&self, _: &FolderPath, _: &CancelToken) -> Result<Vec<BrowsedFolder>, CodedError> {
        Ok(self.0.clone())
    }
}

/// Answers for a Git address with the folders it was given and remembers what it was asked.
struct ToldGit(Vec<BrowsedFolder>, std::sync::Mutex<Vec<ProjectSource>>);

impl GitBrowser for ToldGit {
    fn browse(
        &self,
        source: &ProjectSource,
        _: &CancelToken,
    ) -> Result<Vec<BrowsedFolder>, CodedError> {
        self.1.lock().unwrap().push(source.clone());
        Ok(self.0.clone())
    }
}

/// Tells a Git source with a stored login for every main project.
struct MainWithLogin;

impl MainSources for MainWithLogin {
    fn source_of(&self, _: codeskimr_domain::ProjectId) -> Result<ProjectSource, CodedError> {
        Typed.source(
            "https://example.com/team/shop.git",
            Some("dev"),
            Some("work"),
        )
    }
}

/// Takes a text starting with `http` for a Git address and every other text for a folder.
struct Typed;

impl BrowseSource for Typed {
    fn source(
        &self,
        text: &str,
        branch: Option<&str>,
        credential: Option<&str>,
    ) -> Result<ProjectSource, CodedError> {
        if text.starts_with("http") {
            return Ok(ProjectSource::Git {
                url: codeskimr_domain::GitUrl::new(text).unwrap(),
                branch: codeskimr_domain::BranchName::new(branch.unwrap_or("main")).unwrap(),
                credential: credential
                    .map(|name| codeskimr_domain::CredentialId::new(name).unwrap()),
            });
        }
        Ok(ProjectSource::Folder(
            codeskimr_domain::FolderPath::new(text.to_owned()).unwrap(),
        ))
    }
}

fn folder(path: &str, markers: &[&str]) -> BrowsedFolder {
    BrowsedFolder {
        path: path.to_owned(),
        files: 2,
        lines: 30,
        languages: vec![BrowsedLanguage {
            language: LanguageId::new("rust").unwrap(),
            files: 2,
        }],
        markers: markers.iter().map(|name| (*name).to_owned()).collect(),
    }
}

fn command() -> BrowseProject {
    command_with(Arc::new(ToldGit(Vec::new(), std::sync::Mutex::default())))
}

fn command_with(git: Arc<dyn GitBrowser>) -> BrowseProject {
    let found = vec![
        folder("", &[]),
        folder("src", &[]),
        folder("src/backend", &["Shop.csproj"]),
        folder("src/backend/api", &[]),
        folder("src/web", &[]),
    ];
    BrowseProject {
        browser: Arc::new(Told(found)),
        git,
        source: Arc::new(Typed),
        mains: Arc::new(MainWithLogin),
        max_entries: 64,
        jobs: Arc::new(BrowseJobs::default()),
    }
}

fn ask(input: serde_json::Value) -> Result<serde_json::Value, CodedError> {
    let input: BrowseInput = serde_json::from_value(input).unwrap();
    let out = command().answer(&input)?;
    Ok(serde_json::to_value(out).unwrap())
}

fn blocked(answer: &serde_json::Value, path: &str) -> serde_json::Value {
    let list = answer["folders"].as_array().unwrap();
    list.iter().find(|f| f["path"] == path).unwrap()["blocked"].clone()
}

#[test]
fn each_folder_carries_its_counts_and_a_suggestion_when_it_has_a_marker() {
    let answer = ask(json!({ "source": "/work/shop" })).unwrap();
    assert_eq!(answer["supported"], true);
    assert_eq!(answer["root"], "/work/shop");
    let list = answer["folders"].as_array().unwrap();
    let backend = list.iter().find(|f| f["path"] == "src/backend").unwrap();
    assert_eq!(backend["files"], 2);
    assert_eq!(backend["lines"], 30);
    assert_eq!(backend["languages"][0]["language"], "rust");
    assert_eq!(backend["markers"], json!(["Shop.csproj"]));
    assert_eq!(backend["suggested"], true);
    assert_eq!(list[1]["suggested"], false);
}

#[test]
fn nothing_is_blocked_for_a_new_main_project() {
    let answer = ask(json!({ "source": "/work/shop" })).unwrap();
    assert!(
        answer["folders"]
            .as_array()
            .unwrap()
            .iter()
            .all(|f| f["blocked"].is_null())
    );
}

#[test]
fn a_taken_folder_blocks_the_folders_above_and_below_it() {
    let answer = ask(json!({ "source": "/work/shop", "taken": ["src/backend"] })).unwrap();
    assert_eq!(
        blocked(&answer, "src/backend"),
        json!({ "reason": "same", "by": "src/backend" })
    );
    assert_eq!(
        blocked(&answer, "src/backend/api"),
        json!({ "reason": "inside", "by": "src/backend" })
    );
    assert_eq!(
        blocked(&answer, "src"),
        json!({ "reason": "contains", "by": "src/backend" })
    );
    assert!(blocked(&answer, "src/web").is_null());
    assert!(blocked(&answer, "").is_null());
}

#[test]
fn a_taken_path_that_leaves_the_source_is_refused() {
    assert!(ask(json!({ "source": "/work/shop", "taken": ["../elsewhere"] })).is_err());
}

#[test]
fn a_git_address_is_browsed_through_the_probe_with_its_branch_and_credential() {
    let git = Arc::new(ToldGit(
        vec![folder("", &[]), folder("web", &["package.json"])],
        std::sync::Mutex::default(),
    ));
    let input: BrowseInput = serde_json::from_value(json!({
        "source": "https://example.com/team/shop.git",
        "branch": "dev",
        "credential": "work",
        "taken": ["web"],
    }))
    .unwrap();
    let answer = command_with(git.clone()).answer(&input).unwrap();
    assert!(answer.supported);
    assert_eq!(
        answer.root.as_deref(),
        Some("https://example.com/team/shop.git")
    );
    assert_eq!(answer.folders.len(), 2);
    assert_eq!(
        answer.folders[1].blocked.as_ref().map(|b| b.reason),
        Some("same")
    );
    let asked = git.1.lock().unwrap();
    let [
        ProjectSource::Git {
            branch, credential, ..
        },
    ] = asked.as_slice()
    else {
        panic!("one probe expected");
    };
    assert_eq!(branch.as_str(), "dev");
    assert_eq!(
        credential
            .as_ref()
            .map(codeskimr_domain::CredentialId::as_str),
        Some("work")
    );
}

#[test]
fn the_browse_needs_the_right_to_register_projects_and_is_no_read_only_command() {
    // It sends a stored login to the address that was typed, exactly like `projects.add`.
    assert_eq!(
        BrowseProject::DESCRIPTOR.permission,
        codeskimr_domain::Permission::RegisterProject
    );
    const { assert!(!BrowseProject::DESCRIPTOR.read_only) };
}

#[test]
fn a_main_project_is_browsed_again_with_its_own_source_and_login() {
    let git = Arc::new(ToldGit(vec![folder("", &[])], std::sync::Mutex::default()));
    let input: BrowseInput = serde_json::from_value(json!({
        "source": "ignored",
        "project": 4,
        "credential": "other",
    }))
    .unwrap();
    command_with(git.clone()).answer(&input).unwrap();
    let asked = git.1.lock().unwrap();
    let [ProjectSource::Git { credential, .. }] = asked.as_slice() else {
        panic!("one probe expected");
    };
    assert_eq!(
        credential
            .as_ref()
            .map(codeskimr_domain::CredentialId::as_str),
        Some("work")
    );
}

/// Stops the browse of its own list while it walks, as `projects.browse_cancel` does from outside,
/// and answers with the folders it was given.
struct StoppedWhileWalking(Arc<BrowseJobs>);

impl FolderBrowser for StoppedWhileWalking {
    fn browse(
        &self,
        _: &FolderPath,
        cancel: &CancelToken,
    ) -> Result<Vec<BrowsedFolder>, CodedError> {
        assert!(self.0.cancel("dialog-1"));
        assert!(cancel.is_cancelled());
        Ok(vec![folder("", &[])])
    }
}

fn browse_input(request: Option<&str>) -> BrowseInput {
    serde_json::from_value(json!({ "source": "/work/shop", "request": request })).unwrap()
}

#[test]
fn a_browse_that_is_stopped_from_outside_ends_with_the_cancel_code_and_leaves_the_list() {
    let jobs = Arc::new(BrowseJobs::default());
    let command = BrowseProject {
        browser: Arc::new(StoppedWhileWalking(Arc::clone(&jobs))),
        jobs: Arc::clone(&jobs),
        ..command()
    };
    let error = command.answer(&browse_input(Some("dialog-1"))).unwrap_err();
    assert_eq!(error.code(), ErrorCode::JobCancelled);
    assert_eq!(jobs.state().running.len(), 0);
}

#[test]
fn a_browse_without_a_usable_request_name_cannot_be_stopped() {
    let jobs = BrowseJobs::default();
    let long = "x".repeat(BROWSE_REQUEST_MAX_CHARS + 1);
    for name in [None, Some(""), Some(long.as_str())] {
        let (_token, running) = jobs.start(name);
        assert_eq!(jobs.state().running.len(), 0);
        drop(running);
    }
    let (_first, _running) = jobs.start(Some("a"));
    let (second, _other) = jobs.start(Some("a"));
    // A name that runs already is not taken over: the second call is not reached by the name.
    assert!(jobs.cancel("a"));
    assert!(!second.is_cancelled());
    assert!(!jobs.cancel("unknown"));
}

#[test]
fn a_stop_that_comes_before_its_browse_stops_the_browse_as_soon_as_it_arrives() {
    let jobs = BrowseJobs::default();
    // The dialog closed while the request was still on its way.
    assert!(!jobs.cancel("early"));
    let (token, running) = jobs.start(Some("early"));
    assert!(token.is_cancelled());
    drop(running);
    // The stop is used up: the same name later starts a browse that runs.
    let (again, _running) = jobs.start(Some("early"));
    assert!(!again.is_cancelled());
}

#[test]
fn the_stops_that_wait_for_a_browse_are_kept_only_up_to_the_limit() {
    let jobs = BrowseJobs::default();
    for number in 0..=BROWSE_MAX_RUNNING {
        assert!(!jobs.cancel(&format!("early-{number}")));
    }
    // The oldest stop was dropped for the newest one.
    let (oldest, _first) = jobs.start(Some("early-0"));
    assert!(!oldest.is_cancelled());
    let last = format!("early-{BROWSE_MAX_RUNNING}");
    let (newest, _last) = jobs.start(Some(&last));
    assert!(newest.is_cancelled());
}

#[test]
fn a_browse_past_the_limit_of_running_ones_cannot_be_stopped_by_its_name() {
    let jobs = BrowseJobs::default();
    let names: Vec<String> = (0..BROWSE_MAX_RUNNING)
        .map(|number| format!("run-{number}"))
        .collect();
    let held: Vec<_> = names.iter().map(|name| jobs.start(Some(name))).collect();
    assert_eq!(jobs.state().running.len(), BROWSE_MAX_RUNNING);
    let (extra, _running) = jobs.start(Some("one-too-many"));
    assert_eq!(jobs.state().running.len(), BROWSE_MAX_RUNNING);
    assert!(!jobs.cancel("one-too-many"));
    assert!(!extra.is_cancelled());
    drop(held);
    assert_eq!(jobs.state().running.len(), 0);
}

#[test]
fn a_browse_with_a_too_long_name_runs_to_its_end() {
    let long = "x".repeat(BROWSE_REQUEST_MAX_CHARS + 1);
    let answer = command().answer(&browse_input(Some(&long)));
    assert!(answer.is_ok());
}

#[test]
fn stopping_a_browse_needs_the_right_to_register_projects() {
    assert_eq!(
        CancelBrowse::DESCRIPTOR.permission,
        codeskimr_domain::Permission::RegisterProject
    );
}
