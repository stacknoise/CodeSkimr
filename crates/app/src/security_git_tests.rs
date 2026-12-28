//! The canary suite S-02 for the stored Git history over REST (ADR 0263, point 12 j, issue
//! #1995): a real repository whose commit holds a canary address, a canary name and a canary
//! token is read by the reader of the app, stored in the database of a running server and asked
//! for over REST with the display "Name". The screen alone sees names: no answer carries the
//! name, the address or the token, and neither the address nor the token is in a file of the data
//! folder.

use std::path::Path;

use codeskimr_application::ports::GitHistoryStore;
use codeskimr_domain::{
    AuthorDisplay, CommitHash, GitBlameAuthor, GitHistorySettings, KnowledgeHolderRead,
    KnowledgeModuleRead, KnowledgeRead, ProjectId,
};
use serde_json::{Value, json};

use crate::git_canary_tests::{
    ADDRESS, KEPT, NAME, TICKET, TOKEN, git, repository_of, repository_with,
};
use crate::git_history_reader::read_all;
use crate::security_tests::{
    Folders, assert_answers_clean, command, contains, files, folders, run,
};

const FILE: &str = "a.cs";
/// The code of the file: one class with one method, so the scan finds symbols in it.
const CODE: &str = "public class Canary\n{\n    public void Run() {}\n}\n";
/// A symbol the ticket's commit changed; the answer of `git_history.ticket_symbols` names it only
/// if the symbol was really found, so it is a stronger control than a flag that says "scanned".
const SYMBOL_MARKER: &str = "Canary.Run";
/// The log file of the program in its data folder.
const LOG_FILE: &str = "codeskimr.log";
/// The time of the stored reading of the knowledge distribution.
const KNOWLEDGE_TIME: i64 = 1_000_000;
/// The part of the token that identifies the canary after the masking.
const TOKEN_HEAD: &str = "ghp_CANARY";

/// The call that adds the repository as project 1 and scans it.
fn add_project(url: &str, token: &str, repo: &Path) -> String {
    let source = repo.display().to_string();
    command(
        url,
        Some(token),
        "projects.add",
        &json!({ "source": source }),
    )
}

/// Stores the commits of `repo` in the database of the running server, under the display Name.
fn seed(database: &Path, repo: &Path, names_in_exports: bool) {
    let store = codeskimr_storage::SqliteStore::open(database, std::num::NonZeroU32::MIN).unwrap();
    let project = ProjectId::new(1);
    let settings = GitHistorySettings {
        enabled: true,
        display: AuthorDisplay::Name,
        names_in_exports,
        ..GitHistorySettings::default()
    };
    store.store_git_settings(project, &settings).unwrap();
    store.import_git_commits(project, &read_all(repo)).unwrap();
    store
        .store_git_knowledge(project, &knowledge(), KNOWLEDGE_TIME)
        .unwrap();
}

/// A module of enough lines whose main person is the canary person.
fn knowledge() -> KnowledgeRead {
    let holder = KnowledgeHolderRead {
        author: GitBlameAuthor {
            email: ADDRESS.to_owned(),
            name: NAME.to_owned(),
        },
        lines: 800,
    };
    KnowledgeRead {
        head: CommitHash::new("a".repeat(40)).unwrap(),
        depth_months: None,
        partial: false,
        files_left_out: 0,
        modules: vec![KnowledgeModuleRead {
            name: "Canary.Module".to_owned(),
            lines: 1000,
            files: 1,
            files_left_out: 0,
            holders: vec![holder],
        }],
    }
}

/// The traffic: the project is added, the history is stored under it and every command that
/// shows Git data is called with the token, without it and with a wrong one.
fn traffic(
    repo: std::path::PathBuf,
    database: std::path::PathBuf,
    names_in_exports: bool,
) -> impl FnOnce(&str, &str) -> Vec<String> + Send + 'static {
    move |url, token| {
        let mut answers = vec![add_project(url, token, &repo)];
        seed(&database, &repo, names_in_exports);
        let file = json!({ "project": 1, "path": FILE });
        let symbols = json!({
            "project": 1,
            "path": FILE,
            "symbols": [{ "id": 1, "first_line": 1, "last_line": 1 }],
        });
        let ticket = json!({ "project": 1, "ticket": format!("#{TICKET}") });
        let calls: [(&str, &Value); 10] = [
            ("git_history.get", &json!({ "project": 1 })),
            ("git_history.file", &file),
            ("git_history.tickets", &json!({ "project": 1 })),
            ("git_history.ticket", &ticket),
            ("git_history.symbols", &symbols),
            ("git_history.ticket_symbols", &ticket),
            ("git_history.blame", &symbols),
            ("git_history.hotspots", &json!({ "project": 1 })),
            ("git_history.coupling", &json!({ "project": 1 })),
            ("git_history.knowledge", &json!({ "project": 1 })),
        ];
        for (id, input) in calls {
            answers.push(command(url, Some(token), id, input));
            answers.push(command(url, None, id, input));
            answers.push(command(url, Some("csk_wrong"), id, input));
        }
        answers
    }
}

/// The position of the call of the knowledge distribution in the calls.
const KNOWLEDGE_CALL: usize = 9;

/// What each of the ten calls must show, so that every variant of a call is a real control.
const MARKERS: [&str; 10] = [
    "\"enabled\":true",
    KEPT,
    KEPT,
    KEPT,
    "\"months\"",
    SYMBOL_MARKER,
    "\"state\":\"ready\"",
    "\"commit_limit\"",
    "\"truncated\"",
    "\"nobody\"",
];

/// Runs the traffic and checks that every call was answered with its marker, in all three
/// variants (token, no token, wrong token). The first answer is the one of `projects.add`.
fn answers(names_in_exports: bool) -> (Folders, crate::security_tests::Run) {
    let repo = repository_with(FILE, CODE);
    let folders = folders();
    let database = crate::mcp_http_tests::locations(&folders.data.path().join("state")).database();
    let outcome = run(
        &folders,
        traffic(repo.path().to_path_buf(), database, names_in_exports),
    );
    assert_eq!(
        outcome.answers.len(),
        1 + MARKERS.len() * 3,
        "a control would fall away"
    );
    for (n, chunk) in outcome.answers[1..].chunks(3).enumerate() {
        for answer in chunk {
            assert!(
                answer.starts_with("HTTP/1.1 200"),
                "call {n} was not answered"
            );
            assert!(answer.contains(MARKERS[n]), "call {n} lacks its marker");
        }
    }
    (folders, outcome)
}

#[test]
fn stored_git_data_reaches_rest_without_the_name_the_address_and_the_token() {
    let (folders, outcome) = answers(false);
    // The controls: the author is a pseudonym where the name would be.
    assert!(outcome.answers.iter().any(|answer| answer.contains("P-")));
    assert_answers_clean(&outcome.answers, &[NAME, ADDRESS, TOKEN, TOKEN_HEAD]);
    for (path, bytes) in files(folders.data.path()) {
        for (kind, secret) in [ADDRESS, TOKEN_HEAD].into_iter().enumerate() {
            assert!(
                !contains(&bytes, secret),
                "secret {kind} in {}",
                path.display()
            );
        }
    }
}

#[test]
fn no_file_of_the_data_folder_but_the_database_holds_the_name_and_the_log_exists() {
    let (folders, _outcome) = answers(false);
    let mut log_seen = false;
    for (path, bytes) in files(folders.data.path()) {
        let name = path.file_name().unwrap().to_string_lossy().into_owned();
        if !name.contains(".db") {
            log_seen |= name == LOG_FILE;
            assert!(!contains(&bytes, NAME), "the name is in {}", path.display());
        }
    }
    assert!(log_seen, "the log was not looked at");
}

#[test]
fn the_canary_would_see_the_name_if_it_were_sent_so_the_clean_run_means_something() {
    let (_folders, outcome) = answers(true);
    // With the switch "names in exports" the name leaves the program, the address never does.
    assert!(outcome.answers.iter().any(|answer| answer.contains(NAME)));
    assert_answers_clean(&outcome.answers, &[ADDRESS, TOKEN, TOKEN_HEAD]);
}

#[test]
fn the_knowledge_distribution_shows_no_name_outside_the_screen_even_with_names_in_exports() {
    let (_folders, outcome) = answers(true);
    let first = 1 + KNOWLEDGE_CALL * 3;
    for answer in &outcome.answers[first..first + 3] {
        assert!(answer.contains("\"M-"), "the module key is there");
        assert!(!answer.contains(NAME), "a name left the program");
    }
}

/// Fails if a file of the data folder holds the token.
fn assert_no_token_in_files(folders: &Folders) {
    for (path, bytes) in files(folders.data.path()) {
        assert!(!contains(&bytes, TOKEN_HEAD), "token in {}", path.display());
    }
}

/// The traffic for a repository whose one file carries the token in its name.
fn path_traffic(
    repo: std::path::PathBuf,
    database: std::path::PathBuf,
) -> impl FnOnce(&str, &str) -> Vec<String> + Send + 'static {
    move |url, token| {
        let mut answers = vec![add_project(url, token, &repo)];
        seed(&database, &repo, true);
        let ticket = json!({ "project": 1, "ticket": format!("#{TICKET}") });
        for (id, input) in [
            ("git_history.hotspots", json!({ "project": 1 })),
            ("git_history.ticket", ticket),
        ] {
            answers.push(command(url, Some(token), id, &input));
        }
        answers
    }
}

#[test]
fn a_token_in_the_path_of_a_commit_reaches_no_answer_and_no_file() {
    let repo = repository_of(&format!("{TOKEN}.txt"));
    let folders = folders();
    let database = crate::mcp_http_tests::locations(&folders.data.path().join("state")).database();
    let outcome = run(&folders, path_traffic(repo.path().to_path_buf(), database));
    let last = outcome.answers.last().unwrap();
    assert!(
        last.contains("\"path\":\"[redacted]\""),
        "the path is shown, masked: {last}"
    );
    assert_answers_clean(&outcome.answers, &[TOKEN, TOKEN_HEAD]);
    assert_no_token_in_files(&folders);
}

/// The traffic for a repository whose branch and tag carry the token: the project is scanned and
/// the snapshots and the scans are listed.
fn refs_traffic(
    repo: std::path::PathBuf,
) -> impl FnOnce(&str, &str) -> Vec<String> + Send + 'static {
    move |url, token| {
        let mut answers = vec![add_project(url, token, &repo)];
        for id in ["snapshots.list", "scans.list"] {
            answers.push(command(url, Some(token), id, &json!({ "project": 1 })));
        }
        answers
    }
}

/// The names are stored with the snapshot (they are not only passed on), so the data folder has
/// them and the search of its files is a real control, not only a watchman.
#[test]
fn a_token_in_the_branch_or_the_tag_of_a_scan_reaches_no_answer_and_no_file() {
    let repo = repository_of("a.cs");
    let named = format!("fix-{TOKEN}");
    git(repo.path(), &["checkout", "-q", "-b", &named]);
    git(repo.path(), &["tag", &format!("v1-{TOKEN}")]);
    let folders = folders();
    let outcome = run(&folders, refs_traffic(repo.path().to_path_buf()));
    assert_answers_clean(&outcome.answers, &[TOKEN, TOKEN_HEAD]);
    assert_no_token_in_files(&folders);
}
