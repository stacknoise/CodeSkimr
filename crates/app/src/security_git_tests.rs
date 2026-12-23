//! The canary suite S-02 for the stored Git history over REST (ADR 0263, point 12 j, issue
//! #1995): a real repository whose commit holds a canary address, a canary name and a canary
//! token is read by the reader of the app, stored in the database of a running server and asked
//! for over REST with the display "Name". The screen alone sees names: no answer carries the
//! name, the address or the token, and neither the address nor the token is in a file of the data
//! folder.

use std::path::Path;

use codeskimr_application::ports::GitHistoryStore;
use codeskimr_domain::{AuthorDisplay, GitHistorySettings, ProjectId};
use serde_json::{Value, json};

use crate::git_canary_tests::{ADDRESS, KEPT, NAME, TOKEN, repository_of};
use crate::git_history_reader::read_all;
use crate::security_tests::{
    Folders, assert_answers_clean, command, contains, files, folders, run,
};

const FILE: &str = "a.txt";
/// The part of the token that identifies the canary after the masking.
const TOKEN_HEAD: &str = "ghp_CANARY";

/// Stores the commits of `repo` in the database of the running server, under the display Name.
fn seed(database: &Path, repo: &Path) {
    let store = codeskimr_storage::SqliteStore::open(database, std::num::NonZeroU32::MIN).unwrap();
    let project = ProjectId::new(1);
    let settings = GitHistorySettings {
        enabled: true,
        display: AuthorDisplay::Name,
        ..GitHistorySettings::default()
    };
    store.store_git_settings(project, &settings).unwrap();
    store.import_git_commits(project, &read_all(repo)).unwrap();
}

/// The traffic: the project is added, the history is stored under it and every command that
/// shows Git data is called with the token, without it and with a wrong one.
fn traffic(
    repo: std::path::PathBuf,
    database: std::path::PathBuf,
) -> impl FnOnce(&str, &str) -> Vec<String> + Send + 'static {
    move |url, token| {
        let source = repo.display().to_string();
        let mut answers = vec![command(
            url,
            Some(token),
            "projects.add",
            &json!({ "source": source }),
        )];
        seed(&database, &repo);
        let file = json!({ "project": 1, "path": FILE });
        let symbols = json!({
            "project": 1,
            "path": FILE,
            "symbols": [{ "id": 1, "first_line": 1, "last_line": 1 }],
        });
        let calls: [(&str, &Value); 4] = [
            ("git_history.get", &json!({ "project": 1 })),
            ("git_history.file", &file),
            ("git_history.tickets", &json!({ "project": 1 })),
            ("git_history.symbols", &symbols),
        ];
        for (id, input) in calls {
            answers.push(command(url, Some(token), id, input));
            answers.push(command(url, None, id, input));
            answers.push(command(url, Some("csk_wrong"), id, input));
        }
        answers
    }
}

#[test]
fn stored_git_data_reaches_rest_without_the_name_the_address_and_the_token() {
    let repo = repository_of(FILE);
    let folders: Folders = folders();
    let database = crate::mcp_http_tests::locations(&folders.data.path().join("state")).database();
    let outcome = run(&folders, traffic(repo.path().to_path_buf(), database));

    let found = |text: &str| outcome.answers.iter().any(|answer| answer.contains(text));
    // The controls: the commit is served, with a pseudonym where the name would be. Reading
    // needs no token over REST, so the calls without one and with a wrong one are answered too.
    assert!(found(KEPT), "the commit is not served");
    assert!(found("P-"), "no pseudonym in the answers");
    assert_answers_clean(&outcome.answers, &[NAME, ADDRESS, TOKEN, TOKEN_HEAD]);
    for (path, bytes) in files(folders.data.path()) {
        for secret in [ADDRESS, TOKEN_HEAD] {
            assert!(!contains(&bytes, secret), "{secret} in {}", path.display());
        }
    }
}
