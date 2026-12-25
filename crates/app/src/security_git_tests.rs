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

use crate::git_canary_tests::{ADDRESS, KEPT, NAME, TICKET, TOKEN, repository_of};
use crate::git_history_reader::read_all;
use crate::security_tests::{
    Folders, assert_answers_clean, command, contains, files, folders, run,
};

const FILE: &str = "a.txt";
/// The time of the stored reading of the knowledge distribution.
const KNOWLEDGE_TIME: i64 = 1_000_000;
/// The part of the token that identifies the canary after the masking.
const TOKEN_HEAD: &str = "ghp_CANARY";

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
        let source = repo.display().to_string();
        let mut answers = vec![command(
            url,
            Some(token),
            "projects.add",
            &json!({ "source": source }),
        )];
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
    "\"scanned\":true",
    "\"state\":\"ready\"",
    "\"commit_limit\"",
    "\"truncated\"",
    "\"nobody\"",
];

/// Runs the traffic and checks that every call was answered with its marker, in all three
/// variants (token, no token, wrong token). The first answer is the one of `projects.add`.
fn answers(names_in_exports: bool) -> (Folders, crate::security_tests::Run) {
    let repo = repository_of(FILE);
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
