//! The four read commands of the editor over REST in the running app (ADR 0261, decisions 2 and 3):
//! an editor key opens them, the installation token opens them, no credential and a revoked key give
//! `API-401`, and an editor key opens no other command.

use std::sync::Arc;
use std::sync::atomic::AtomicUsize;
use std::sync::mpsc::channel;

use codeskimr_application::events::EventBus;
use serde_json::{Value, json};
use tokio::sync::oneshot;

use crate::confirm_window_http_tests::{JSON, call, counting_window, switched_on};
use crate::editors_http_tests::{body_of, page, refs, the_page_pairs_an_editor};
use crate::mcp::http_service;
use crate::mcp_http_tests::token_store;
use crate::running::RunningScans;
use crate::serve::{Parts, editor_wiring, serve_for_test, test_ui};
use crate::ui_commands::command_api_over;

const SOURCE: &str = "namespace Demo;\n\npublic class Calculator\n{\n    public int Add(int a, int b) { return a + b; }\n}\n";
const COMMANDS: [(&str, &str); 4] = [
    ("POST", "/api/v1/commands/editor.projects"),
    ("POST", "/api/v1/commands/editor.file_overview"),
    ("POST", "/api/v1/commands/editor.symbol_at"),
    ("POST", "/api/v1/commands/editor.file_findings"),
];

/// The body of each of the four calls, in the order of `COMMANDS`, for project `project`.
fn bodies(project: u64) -> [String; 4] {
    let file = json!({ "project": project, "path": "Calculator.cs" });
    let place = json!({ "project": project, "path": "Calculator.cs", "line": 4, "column": 30 });
    [
        "null".to_owned(),
        file.to_string(),
        place.to_string(),
        file.to_string(),
    ]
}

fn status_and_code(answer: &str, status: u16) -> (u16, bool) {
    (status, answer.contains("API-401"))
}

/// Without a credential, with a wrong key and with the right shape of a key that no editor has,
/// every command answers `API-401`.
fn no_credential_is_refused(url: &str, project: u64) {
    let wrong = format!("Authorization: Bearer cske_{}", "0".repeat(64));
    for (request, body) in COMMANDS.iter().zip(bodies(project)) {
        let (status, answer) = call(url, *request, &[JSON], &body);
        assert_eq!(status_and_code(&answer, status), (401, true), "{request:?}");
        let (status, answer) = call(url, *request, &[JSON, wrong.as_str()], &body);
        assert_eq!(status_and_code(&answer, status), (401, true), "{request:?}");
    }
}

/// The answers of the four commands with `credential`, asserting that each is a success.
fn answers(url: &str, credential: &str, project: u64) -> Vec<Value> {
    let bearer = format!("Authorization: Bearer {credential}");
    COMMANDS
        .iter()
        .zip(bodies(project))
        .map(|(request, body)| {
            let (status, answer) = call(url, *request, &[JSON, bearer.as_str()], &body);
            assert_eq!(status, 200, "{request:?}: {answer}");
            body_of(&answer)
        })
        .collect()
}

fn the_key_and_the_token_get_the_same_answers(url: &str, token: &str, key: &str, project: u64) {
    let with_key = answers(url, key, project);
    let with_token = answers(url, token, project);
    assert_eq!(with_key, with_token);
    let listed = with_key[0]["projects"].as_array().unwrap();
    assert!(listed.iter().any(|row| row["id"] == project));
    assert!(with_key[1]["symbols"].as_array().unwrap().len() > 1);
    assert_eq!(with_key[2]["symbol"]["name"], "Add");
    assert_eq!(with_key[3]["findings"], json!([]));
    for answer in &with_key {
        assert_eq!(answer["schema"], 1);
        assert!(answer.get("stale").is_some() && answer.get("preliminary").is_some());
    }
}

/// The error answers are coded and carry no more than the code.
fn bad_calls_give_coded_errors(url: &str, key: &str, project: u64) {
    let bearer = format!("Authorization: Bearer {key}");
    let ask = |path: &str| {
        let body = json!({ "project": project, "path": path }).to_string();
        call(url, COMMANDS[1], &[JSON, bearer.as_str()], &body)
    };
    let (status, answer) = ask("../secret");
    assert_eq!(
        (status, answer.contains("EDT-101")),
        (400, true),
        "{answer}"
    );
    let (status, answer) = ask("Missing.cs");
    assert_eq!(
        (status, answer.contains("EDT-203")),
        (404, true),
        "{answer}"
    );
}

fn the_key_opens_no_other_command(url: &str, key: &str, project: u64) {
    let bearer = format!("Authorization: Bearer {key}");
    for id in [
        "projects.list",
        "usages.query",
        "explorer.symbol",
        "tests.untested",
    ] {
        let request = ("POST", format!("/api/v1/commands/{id}"));
        let body = json!({ "project": project }).to_string();
        let (status, answer) = call(
            url,
            (request.0, &request.1),
            &[JSON, bearer.as_str()],
            &body,
        );
        assert_eq!(
            (status, answer.contains("API-201")),
            (404, true),
            "{id}: {answer}"
        );
    }
}

fn a_revoked_key_stops_with_the_next_request(url: &str, token: &str, key: &str, project: u64) {
    let headers = page(url, token);
    let list = ("POST", "/api/v1/commands/editors.list");
    let (_, listed) = call(url, list, &refs(&headers), "null");
    let id = body_of(&listed)["editors"][0]["id"].as_u64().unwrap();
    let revoke = ("POST", "/api/v1/commands/editors.revoke");
    let (status, _) = call(
        url,
        revoke,
        &refs(&headers),
        &json!({ "id": id }).to_string(),
    );
    assert_eq!(status, 200);
    let bearer = format!("Authorization: Bearer {key}");
    for (request, body) in COMMANDS.iter().zip(bodies(project)) {
        let (status, answer) = call(url, *request, &[JSON, bearer.as_str()], &body);
        assert_eq!(status_and_code(&answer, status), (401, true), "{request:?}");
    }
}

/// Registers and scans a folder with one file below `data`; the id of the project.
fn scan_demo(api: &Arc<codeskimr_server::CommandApi>, data: &std::path::Path) -> u64 {
    let folder = data.join("work");
    std::fs::create_dir_all(&folder).unwrap();
    std::fs::write(folder.join("Calculator.cs"), SOURCE).unwrap();
    let runtime = tokio::runtime::Builder::new_current_thread()
        .build()
        .unwrap();
    let added = runtime
        .block_on(api.run(
            crate::principal::resolve(),
            "projects.add",
            json!({ "source": folder.to_string_lossy() }),
        ))
        .unwrap();
    added["project"].as_u64().unwrap()
}

/// The parts of the real server over a catalog that holds one scanned project; its id.
fn server_parts(data: &std::path::Path) -> (Parts, u64) {
    let (locations, global, config, catalog) = switched_on(data);
    let events = EventBus::new();
    let secrets = crate::memory_keystore::secrets();
    let make = || {
        command_api_over(
            &catalog,
            &config,
            (&global, &locations),
            (events.clone(), Arc::clone(&secrets)),
            (
                (None, RunningScans::default()),
                counting_window(&Arc::new(AtomicUsize::new(0))),
            ),
        )
        .unwrap()
    };
    let scanning = Arc::new(make().0);
    let (api, desk, pairing) = make();
    let project = scan_demo(&scanning, data);
    let parts = Parts {
        ui: test_ui(),
        api,
        confirmation: Some(desk),
        editors: Some(editor_wiring(&catalog, pairing)),
        mcp: Some(http_service(&config, &locations, (events.clone(), &secrets)).unwrap()),
        events,
        token_lock: None,
        purge: None,
        jobs: None,
    };
    (parts, project)
}

#[test]
fn the_editor_commands_follow_the_rules_of_the_adr_over_rest() {
    let data = tempfile::tempdir().unwrap();
    let (parts, project) = server_parts(data.path());
    let (store, token) = token_store();
    let (found, url) = channel::<String>();
    let (stop, stopped) = oneshot::channel::<()>();
    let client = std::thread::spawn(move || {
        let url = url.recv().unwrap();
        no_credential_is_refused(&url, project);
        let key = the_page_pairs_an_editor(&url, &token);
        the_key_and_the_token_get_the_same_answers(&url, &token, &key, project);
        bad_calls_give_coded_errors(&url, &key, project);
        the_key_opens_no_other_command(&url, &key, project);
        a_revoked_key_stops_with_the_next_request(&url, &token, &key, project);
        stop.send(()).unwrap();
    });
    serve_for_test(&store, parts, &found, stopped).unwrap();
    client.join().unwrap();
}
