//! The editor keys in the running app, end to end over TCP with the real catalog (ADR 0261): the
//! commands of the list need the proof of the UI, an editor key opens none of them, the pairing
//! route hands out a key once, and the catalog holds its digest and never the key.

use std::sync::Arc;
use std::sync::atomic::AtomicUsize;
use std::sync::mpsc::channel;

use codeskimr_application::events::EventBus;
use codeskimr_codes::{Coded, ErrorCode};
use serde_json::{Value, json};
use tokio::sync::oneshot;

use crate::confirm_window_http_tests::{JSON, call, counting_window, switched_on};
use crate::consts::URL_SCHEME;
use crate::mcp::http_service;
use crate::mcp_http_tests::{post, rpc, token_store};
use crate::running::RunningScans;
use crate::serve::{Parts, editor_wiring, serve_for_test, test_ui};
use crate::ui_commands::command_api_over;

const START: (&str, &str) = ("POST", "/api/v1/commands/editors.pairing_start");
const LIST: (&str, &str) = ("POST", "/api/v1/commands/editors.list");
const REVOKE: (&str, &str) = ("POST", "/api/v1/commands/editors.revoke");
const PAIR: (&str, &str) = ("POST", "/api/v1/editors/pair");
const PROJECTS: (&str, &str) = ("POST", "/api/v1/commands/projects.list");

pub(crate) fn body_of(answer: &str) -> Value {
    serde_json::from_str(answer.split_once("\r\n\r\n").unwrap().1).unwrap()
}

/// The headers of a request of the page: its own origin, same-origin, and the token.
pub(crate) fn page(url: &str, token: &str) -> [String; 4] {
    let address = url.trim_start_matches(URL_SCHEME);
    [
        JSON.to_owned(),
        format!("Authorization: Bearer {token}"),
        format!("Origin: http://{address}"),
        "Sec-Fetch-Site: same-origin".to_owned(),
    ]
}

pub(crate) fn refs(headers: &[String]) -> Vec<&str> {
    headers.iter().map(String::as_str).collect()
}

/// What an agent that holds the installation token, a console or a script can send: no proof.
fn the_commands_need_the_proof_of_the_ui(url: &str, token: &str) {
    let bearer = format!("Authorization: Bearer {token}");
    for request in [START, LIST, REVOKE] {
        let (status, answer) = call(url, request, &[JSON, bearer.as_str()], "null");
        assert_eq!(
            (status, answer.contains("API-402")),
            (403, true),
            "{request:?}: {answer}"
        );
        let (status, answer) = call(url, request, &[JSON], "null");
        assert_eq!(
            (status, answer.contains("API-402")),
            (403, true),
            "{request:?}: {answer}"
        );
    }
    // A foreign origin with everything else right: no proof either.
    let evil = [
        JSON,
        bearer.as_str(),
        "Origin: http://evil.example",
        "Sec-Fetch-Site: same-origin",
    ];
    assert_eq!(call(url, START, &evil, "null").0, 403);
}

pub(crate) fn the_page_pairs_an_editor(url: &str, token: &str) -> String {
    let headers = page(url, token);
    let (status, answer) = call(url, START, &refs(&headers), "null");
    assert_eq!(status, 200, "{answer}");
    let started = body_of(&answer);
    let code = started["code"].as_str().unwrap().to_owned();
    assert_eq!(
        (code.len(), started["expires_in_seconds"].as_i64()),
        (8, Some(120))
    );
    // The editor sends no origin and no proof, and the route needs no token.
    let request = json!({ "code": code, "name": "work laptop", "kind": "vscode" }).to_string();
    let (status, answer) = call(url, PAIR, &[JSON], &request);
    assert_eq!(status, 200, "{answer}");
    let paired = body_of(&answer);
    let key = paired["key"].as_str().unwrap().to_owned();
    assert!(key.starts_with("cske_") && key.len() == 69, "{key}");
    let (_, again) = call(url, PAIR, &[JSON], &request);
    assert!(again.contains("EDT-401"), "{again}");
    // The list shows the editor and no key.
    let (status, listed) = call(url, LIST, &refs(&headers), "null");
    assert_eq!(status, 200, "{listed}");
    assert!(
        !listed.contains(&key[5..]) && listed.contains("work laptop"),
        "{listed}"
    );
    let editors = &body_of(&listed)["editors"];
    assert_eq!(editors.as_array().unwrap().len(), 1);
    assert_eq!(editors[0]["kind"], "vscode");
    key
}

fn the_key_opens_nothing_of_the_registry(url: &str, key: &str) {
    let bearer = format!("Authorization: Bearer {key}");
    // The key is right: every command answers as an unknown one, the ones of the editors too.
    for request in [
        PROJECTS,
        LIST,
        START,
        REVOKE,
        ("POST", "/api/v1/commands/nope"),
    ] {
        let (status, answer) = call(url, request, &[JSON, bearer.as_str()], "null");
        assert_eq!(
            (status, answer.contains("API-201")),
            (404, true),
            "{request:?}: {answer}"
        );
    }
    for request in [
        ("GET", "/api/v1/commands"),
        ("POST", "/mcp"),
        ("GET", "/api/v1/events"),
    ] {
        let (status, answer) = call(url, request, &[JSON, bearer.as_str()], "{}");
        assert_eq!(
            (status, answer.contains("API-401")),
            (401, true),
            "{request:?}: {answer}"
        );
    }
}

fn the_page_disconnects_it(url: &str, token: &str, key: &str) {
    let headers = page(url, token);
    let (_, listed) = call(url, LIST, &refs(&headers), "null");
    let id = body_of(&listed)["editors"][0]["id"].as_u64().unwrap();
    let (status, answer) = call(
        url,
        REVOKE,
        &refs(&headers),
        &json!({ "id": id }).to_string(),
    );
    assert_eq!(status, 200, "{answer}");
    assert_eq!(body_of(&answer)["editors"], json!([]));
    let (status, answer) = call(
        url,
        REVOKE,
        &refs(&headers),
        &json!({ "id": id }).to_string(),
    );
    assert_eq!(
        (status, answer.contains("EDT-202")),
        (404, true),
        "{answer}"
    );
    // Next request: the key is wrong now, on any command.
    let bearer = format!("Authorization: Bearer {key}");
    let (status, answer) = call(url, PROJECTS, &[JSON, bearer.as_str()], "null");
    assert_eq!(
        (status, answer.contains("API-401")),
        (401, true),
        "{answer}"
    );
}

fn mcp_has_no_tool(url: &str, token: &str) {
    let (_, listed) = post(url, Some(token), &rpc(1, "tools/list", &json!({})));
    let names: Vec<&str> = listed["result"]["tools"]
        .as_array()
        .unwrap()
        .iter()
        .filter_map(|tool| tool["name"].as_str())
        .collect();
    assert!(
        !names.is_empty() && names.iter().all(|name| !name.contains("editor")),
        "{names:?}"
    );
    for tool in ["editors.pairing_start", "editors.list", "editors.revoke"] {
        let call = json!({ "name": tool, "arguments": { "id": 1 } });
        let (_, answer) = post(url, Some(token), &rpc(2, "tools/call", &call));
        assert!(
            answer.get("error").is_some() || answer["result"]["isError"] == true,
            "{answer}"
        );
    }
}

/// The parts of the real server over a catalog with project 1: UI, REST, MCP and the editor keys.
fn server_parts(data: &std::path::Path) -> Parts {
    let (locations, global, config, catalog) = switched_on(data);
    let events = EventBus::new();
    let secrets = crate::memory_keystore::secrets();
    let (api, desk, pairing) = command_api_over(
        &catalog,
        &config,
        (&global, &locations),
        (events.clone(), Arc::clone(&secrets)),
        (
            (None, RunningScans::default()),
            counting_window(&Arc::new(AtomicUsize::new(0))),
        ),
    )
    .unwrap();
    Parts {
        ui: test_ui(),
        api,
        confirmation: Some(desk),
        editors: Some(editor_wiring(&catalog, pairing)),
        mcp: Some(http_service(&config, &locations, (events.clone(), &secrets)).unwrap()),
        events,
        token_lock: None,
        purge: None,
        jobs: None,
    }
}

#[test]
fn the_editor_keys_follow_the_rules_of_the_adr_in_the_running_app() {
    let data = tempfile::tempdir().unwrap();
    let parts = server_parts(data.path());
    let (store, token) = token_store();
    let (found, url) = channel::<String>();
    let (stop, stopped) = oneshot::channel::<()>();
    let client = std::thread::spawn(move || {
        let url = url.recv().unwrap();
        the_commands_need_the_proof_of_the_ui(&url, &token);
        let key = the_page_pairs_an_editor(&url, &token);
        the_key_opens_nothing_of_the_registry(&url, &key);
        mcp_has_no_tool(&url, &token);
        the_page_disconnects_it(&url, &token, &key);
        stop.send(()).unwrap();
        (key, token)
    });
    serve_for_test(&store, parts, &found, stopped).unwrap();
    let (key, token) = client.join().unwrap();
    no_file_of_the_data_folder_holds_a_secret(data.path(), &[&key, &key[5..], &token]);
}

/// Every file below `folder`, the catalog and its write-ahead log among them.
fn files(folder: &std::path::Path, found: &mut Vec<std::path::PathBuf>) {
    for entry in std::fs::read_dir(folder).unwrap().flatten() {
        let path = entry.path();
        if path.is_dir() {
            files(&path, found);
        } else {
            found.push(path);
        }
    }
}

/// The canary suite S-02: the catalog holds the digest of the key, never the key (nor the token).
fn no_file_of_the_data_folder_holds_a_secret(folder: &std::path::Path, secrets: &[&str]) {
    let mut found = Vec::new();
    files(folder, &mut found);
    let mut catalog_seen = false;
    for path in found {
        let bytes = std::fs::read(&path).unwrap();
        catalog_seen |= path.ends_with("catalog.db") || path.ends_with("catalog.db-wal");
        for secret in secrets {
            let leaked = bytes
                .windows(secret.len())
                .any(|window| window == secret.as_bytes());
            assert!(!leaked, "a secret is in {}", path.display());
        }
    }
    assert!(catalog_seen, "the scan saw no catalog");
}

#[test]
fn the_commands_of_the_editors_do_not_run_without_the_proof_for_any_caller() {
    let data = tempfile::tempdir().unwrap();
    let (locations, global, config, catalog) = switched_on(data.path());
    let (api, _desk, _pairing) = command_api_over(
        &catalog,
        &config,
        (&global, &locations),
        (EventBus::new(), crate::memory_keystore::secrets()),
        (
            (None, RunningScans::default()),
            counting_window(&Arc::default()),
        ),
    )
    .unwrap();
    let api = Arc::new(api);
    let runtime = tokio::runtime::Builder::new_current_thread()
        .build()
        .unwrap();
    for caller in [
        crate::principal::resolve(),
        crate::principal::browser_client(),
        crate::principal::remote_client(),
    ] {
        for id in ["editors.pairing_start", "editors.list", "editors.revoke"] {
            let result = runtime.block_on(api.run(caller, id, json!({ "id": 1 })));
            assert_eq!(
                result.unwrap_err().code(),
                ErrorCode::HostOrOriginRejected,
                "{id}"
            );
        }
    }
}
