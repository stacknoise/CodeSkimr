//! The screen that sets up the AI explanation (ADR 0187): the choices, the key and who may change them.

use codeskimr_application::config::{AiProvider, Config};
use codeskimr_application::ports::{
    AiAnswer, AiOutput, AnswerLanguage, AnswerToKeep, CredentialStore, DetailLevel,
    EXPLAIN_ANSWERS_MAX_PER_PROJECT,
};
use codeskimr_codes::{Coded, ErrorCode};
use codeskimr_domain::{
    CredentialId, FolderPath, Project, ProjectId, ProjectName, ProjectSource, Timestamp,
};
use codeskimr_storage::SqliteStore;
use secrecy::SecretString;
use serde_json::{Value, json};
use std::num::NonZeroU32;

use super::explain_ai_cache::AiCache;
use super::explain_ai_settings::{AiChoice, AiSettingsFile, AiSetup};
use super::tests::Fixture;
use crate::principal;

const KEY: &str = "sk-ant-CANARY7f3a91c2d85e4b06a1f9";

const PROJECT: ProjectId = ProjectId::new(1);

/// The setup over a database of `dir` that holds one project.
fn setup(dir: &std::path::Path) -> AiSetup {
    let base = Config::defaults().unwrap().explain.ai;
    let store = std::sync::Arc::new(SqliteStore::open(&dir.join("db"), NonZeroU32::MIN).unwrap());
    store
        .save_project(&Project {
            id: PROJECT,
            name: ProjectName::new("app").unwrap(),
            source: ProjectSource::Folder(FolderPath::new(dir.to_str().unwrap()).unwrap()),
            layers: Vec::new(),
        })
        .unwrap();
    AiSetup {
        file: AiSettingsFile::in_dir(dir, base),
        secrets: crate::memory_keystore::secrets(),
        cache: std::sync::Arc::new(AiCache::new(store, dir)),
    }
}

/// Keeps `answer` under `key` in the project.
fn keep(setup: &AiSetup, key: &str, answer: &AiAnswer, now: i64) {
    setup.cache.put(&AnswerToKeep {
        answer,
        now: Timestamp(now),
        language: AnswerLanguage::De,
        level: DetailLevel::Precise,
        output: AiOutput::Pseudocode,
        text_digest: "d",
        path: "p",
        qualified_name: "q",
        key,
        project: PROJECT,
    });
}

fn choice(provider: AiProvider) -> AiChoice {
    AiChoice {
        enabled: true,
        provider,
        anthropic_model: "claude-sonnet-5-5".to_owned(),
        local_endpoint: "http://127.0.0.1:11434".to_owned(),
        local_model: "llama3.2".to_owned(),
        timeout_seconds: Some(300),
        max_output_tokens: Some(8000),
    }
}

fn key(text: &str) -> SecretString {
    SecretString::from(text.to_owned())
}

#[test]
fn nothing_is_set_up_at_first() {
    let dir = tempfile::tempdir().unwrap();
    let status = setup(dir.path()).status().unwrap();
    assert!(!status.ready);
    assert!(!status.key_stored);
    assert!(!status.choice.enabled);
}

/// Every file below `dir`, the files of the project databases included.
fn files_below(dir: &std::path::Path) -> Vec<std::path::PathBuf> {
    let mut found = Vec::new();
    for entry in std::fs::read_dir(dir).unwrap() {
        let path = entry.unwrap().path();
        if path.is_dir() {
            found.extend(files_below(&path));
        } else {
            found.push(path);
        }
    }
    found
}

#[test]
fn anthropic_is_ready_only_with_a_stored_key_and_the_key_never_comes_back() {
    let dir = tempfile::tempdir().unwrap();
    let setup = setup(dir.path());
    let who = principal::browser_client();
    let saved = setup.save(who, &choice(AiProvider::Anthropic)).unwrap();
    assert!(!saved.ready, "no key yet");
    let stored = setup.set_key(who, &key(KEY)).unwrap();
    assert!(stored.ready && stored.key_stored);
    let text = serde_json::to_string(&stored).unwrap();
    assert!(!text.contains(KEY), "the status holds the key");
    for path in files_below(dir.path()) {
        let file = std::fs::read(path).unwrap();
        assert!(
            !file.windows(KEY.len()).any(|part| part == KEY.as_bytes()),
            "a file of the data folder holds the key"
        );
    }
    let id = CredentialId::new(codeskimr_explain_ai::ANTHROPIC_CREDENTIAL).unwrap();
    assert!(
        setup.secrets.exists(&id).unwrap(),
        "the keystore holds the key"
    );
    let removed = setup.delete_key(who).unwrap();
    assert!(!removed.ready && !removed.key_stored);
}

#[test]
fn a_local_model_needs_no_key() {
    let dir = tempfile::tempdir().unwrap();
    let status = setup(dir.path())
        .save(principal::browser_client(), &choice(AiProvider::Local))
        .unwrap();
    assert!(status.ready);
}

#[test]
fn an_address_outside_the_machine_is_refused_and_nothing_is_stored() {
    let dir = tempfile::tempdir().unwrap();
    let setup = setup(dir.path());
    let mut bad = choice(AiProvider::Local);
    bad.local_endpoint = "http://203.0.113.9:11434".to_owned();
    let error = setup.save(principal::browser_client(), &bad).unwrap_err();
    assert_eq!(error.code(), ErrorCode::RequestInvalid);
    assert!(!setup.status().unwrap().choice.enabled);
}

#[test]
fn an_empty_or_odd_key_is_refused() {
    let dir = tempfile::tempdir().unwrap();
    let setup = setup(dir.path());
    for bad in ["", "   ", "line\nbreak"] {
        let error = setup
            .set_key(principal::browser_client(), &key(bad))
            .unwrap_err();
        assert_eq!(error.code(), ErrorCode::RequestInvalid);
    }
    assert!(!setup.status().unwrap().key_stored);
}

#[test]
fn a_damaged_file_counts_as_none() {
    let dir = tempfile::tempdir().unwrap();
    std::fs::write(dir.path().join("explain-ai.json"), "{ not json").unwrap();
    assert!(!setup(dir.path()).status().unwrap().choice.enabled);
}

#[test]
fn only_the_browser_may_change_the_setup() {
    let dir = tempfile::tempdir().unwrap();
    let setup = setup(dir.path());
    for who in [
        principal::remote_client(),
        principal::reader(),
        principal::nobody(),
    ] {
        let error = setup.save(who, &choice(AiProvider::Local)).unwrap_err();
        assert_eq!(error.code(), ErrorCode::PermissionDenied);
        let error = setup.set_key(who, &key(KEY)).unwrap_err();
        assert_eq!(error.code(), ErrorCode::PermissionDenied);
        let error = setup.delete_key(who).unwrap_err();
        assert_eq!(error.code(), ErrorCode::PermissionDenied);
        let error = setup.clear_cache(who).unwrap_err();
        assert_eq!(error.code(), ErrorCode::PermissionDenied);
    }
    assert!(!setup.status().unwrap().key_stored);
}

#[test]
fn over_rest_without_the_proof_of_the_ui_nobody_changes_it() {
    let fixture = Fixture::new();
    let calls: [(&str, Value); 4] = [
        (
            "explain_ai.save",
            serde_json::to_value(choice(AiProvider::Local)).unwrap(),
        ),
        ("explain_ai.key_set", json!({ "key": KEY })),
        ("explain_ai.key_delete", Value::Null),
        ("explain_ai.cache_clear", Value::Null),
    ];
    for (id, input) in calls {
        let result = fixture.call_as(principal::browser_client(), id, input);
        assert_eq!(result.unwrap_err(), "API-402", "{id}");
    }
    let status = fixture
        .call_as(
            principal::browser_client(),
            "explain_ai.status",
            Value::Null,
        )
        .unwrap();
    assert_eq!(status["ready"], json!(false));
}

#[test]
fn the_status_is_for_the_holder_of_the_right_only() {
    let fixture = Fixture::new();
    for who in [
        principal::remote_client(),
        principal::reader(),
        principal::nobody(),
    ] {
        let result = fixture.call_as(who, "explain_ai.status", Value::Null);
        assert_eq!(result.unwrap_err(), "AUTH-401", "{who:?}");
    }
}

#[test]
fn the_kept_answers_are_counted_and_can_be_forgotten() {
    let dir = tempfile::tempdir().unwrap();
    let setup = setup(dir.path());
    let answer = AiAnswer {
        text: "It adds.".to_owned(),
        model: "m".to_owned(),
        cut_off: false,
    };
    keep(&setup, "k", &answer, 1);
    assert_eq!(setup.status().unwrap().cached_answers, 1);
    let cleared = setup.clear_cache(principal::browser_client()).unwrap();
    assert_eq!(cleared.cached_answers, 0);
}

#[test]
fn a_refused_key_does_not_appear_in_the_error() {
    let dir = tempfile::tempdir().unwrap();
    let setup = setup(dir.path());
    let odd = format!("{KEY}\n");
    let error = setup
        .set_key(principal::browser_client(), &key(&odd))
        .unwrap_err();
    assert!(
        !format!("{error:?} {error}").contains(KEY),
        "the error holds the key"
    );
}

#[test]
fn the_address_of_the_local_model_counts_only_while_it_is_chosen() {
    let dir = tempfile::tempdir().unwrap();
    let setup = setup(dir.path());
    let mut other = choice(AiProvider::Anthropic);
    other.local_endpoint = "http://203.0.113.9:11434".to_owned();
    assert!(setup.save(principal::browser_client(), &other).is_ok());
    other.provider = AiProvider::Local;
    let error = setup.save(principal::browser_client(), &other).unwrap_err();
    assert_eq!(error.code(), ErrorCode::RequestInvalid);
}

#[test]
fn the_oldest_answers_make_room_and_the_newest_is_kept() {
    let dir = tempfile::tempdir().unwrap();
    let setup = setup(dir.path());
    let answer = AiAnswer {
        text: "text".to_owned(),
        model: "m".to_owned(),
        cut_off: false,
    };
    let total = i64::from(EXPLAIN_ANSWERS_MAX_PER_PROJECT) + 1;
    for number in 0..total {
        keep(&setup, &format!("key-{number}"), &answer, number);
    }
    let newest = format!("key-{}", total - 1);
    assert!(setup.cache.get(PROJECT, &newest).is_some());
    assert!(setup.cache.get(PROJECT, "key-0").is_none());
}

#[test]
fn the_file_of_the_old_storage_is_deleted_at_the_start_and_forgetting_deletes_it_too() {
    let dir = tempfile::tempdir().unwrap();
    let old = dir.path().join("explain-ai-cache.json");
    std::fs::write(&old, "{\"entries\":[]}").unwrap();
    let setup = setup(dir.path());
    assert!(!old.exists(), "removed at the first start");
    std::fs::write(&old, "{}").unwrap();
    setup.clear_cache(principal::browser_client()).unwrap();
    assert!(!old.exists(), "forgetting removes it if it is still there");
}

#[test]
fn the_wait_is_saved_counts_at_once_and_stays_within_its_limits() {
    let dir = tempfile::tempdir().unwrap();
    let setup = setup(dir.path());
    let who = principal::browser_client();
    let saved = setup.save(who, &choice(AiProvider::Local)).unwrap();
    assert_eq!(saved.choice.timeout_seconds, Some(300));
    assert_eq!(setup.file.current().timeout_seconds, 300);
    for seconds in [0, 4, 3601] {
        let mut odd = choice(AiProvider::Local);
        odd.timeout_seconds = Some(seconds);
        let error = setup.save(who, &odd).unwrap_err();
        assert_eq!(error.code(), ErrorCode::RequestInvalid, "{seconds}");
    }
    assert_eq!(setup.file.current().timeout_seconds, 300);
}

#[test]
fn a_file_of_an_older_version_without_the_wait_keeps_the_one_of_the_configuration() {
    let dir = tempfile::tempdir().unwrap();
    let setup = setup(dir.path());
    let old = r#"{"enabled":true,"provider":"local","anthropic_model":"m","local_endpoint":"http://127.0.0.1:11434","local_model":"l"}"#;
    std::fs::write(dir.path().join("explain-ai.json"), old).unwrap();
    let current = setup.file.current();
    assert!(current.enabled);
    assert_eq!(
        current.timeout_seconds,
        Config::defaults().unwrap().explain.ai.timeout_seconds
    );
}

#[test]
fn the_token_limit_is_saved_counts_at_once_and_stays_within_its_limits() {
    let dir = tempfile::tempdir().unwrap();
    let setup = setup(dir.path());
    let who = principal::browser_client();
    setup.save(who, &choice(AiProvider::Local)).unwrap();
    assert_eq!(setup.file.current().max_output_tokens, 8000);
    for tokens in [0, 255, 32001] {
        let mut odd = choice(AiProvider::Local);
        odd.max_output_tokens = Some(tokens);
        let error = setup.save(who, &odd).unwrap_err();
        assert_eq!(error.code(), ErrorCode::RequestInvalid, "{tokens}");
    }
    assert_eq!(setup.file.current().max_output_tokens, 8000);
}
