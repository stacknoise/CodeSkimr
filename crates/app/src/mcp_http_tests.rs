//! The MCP route of the running app, end to end over TCP (WP-48).

use std::io::{Read, Write};
use std::net::TcpStream;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::mpsc::channel;

use codeskimr_application::events::EventBus;
use codeskimr_cli::GlobalOptions;
use codeskimr_secrets::KeystoreCredentials;
use codeskimr_storage::SqliteStore;
use serde_json::{Value, json};
use tokio::sync::oneshot;

use crate::consts::URL_SCHEME;
use crate::locations::Locations;
use crate::mcp::http_service;
use crate::memory_keystore::Memory;
use crate::running::RunningScans;
use crate::serve::{bare_parts, serve_for_test, serving_parts, test_ui};
use crate::wiring::open_store;
use crate::{config_files, installation_token};

const ACCEPT: &str = "application/json, text/event-stream";
const LANGUAGES_PATH: &str = "../../languages";

pub(crate) fn locations(data: &Path) -> Locations {
    Locations {
        data_dir: data.to_path_buf(),
        languages_dir: PathBuf::from(env!("CARGO_MANIFEST_DIR")).join(LANGUAGES_PATH),
        user_config: None,
        bases: Vec::new(),
        program_dir: None,
    }
}

/// One request with an optional bearer token and JSON body; the status and the whole answer
/// (headers and body) as text.
pub(crate) fn send(
    url: &str,
    (method, path): (&str, &str),
    token: Option<&str>,
    body: Option<&Value>,
) -> (u16, String) {
    let address = url.trim_start_matches(URL_SCHEME);
    let text = body.map(Value::to_string).unwrap_or_default();
    let auth = token.map_or_else(String::new, |t| format!("Authorization: Bearer {t}\r\n"));
    let request = format!(
        "{method} {path} HTTP/1.1\r\nHost: {address}\r\n{auth}Accept: {ACCEPT}\r\n\
         Content-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{text}",
        text.len()
    );
    let mut stream = TcpStream::connect(address).unwrap();
    stream.write_all(request.as_bytes()).unwrap();
    let mut answer = String::new();
    stream.read_to_string(&mut answer).unwrap();
    let status = answer.split_whitespace().nth(1).unwrap().parse().unwrap();
    (status, answer)
}

/// One POST to `/mcp` with an optional token; the status and the JSON body of the answer.
pub(crate) fn post(url: &str, token: Option<&str>, body: &Value) -> (u16, Value) {
    post_at(url, "/mcp", token, body)
}

/// Like [`post`], to another path such as `/mcp/<project>`.
pub(crate) fn post_at(url: &str, path: &str, token: Option<&str>, body: &Value) -> (u16, Value) {
    let (status, answer) = send(url, ("POST", path), token, Some(body));
    let payload = answer.split_once("\r\n\r\n").unwrap().1;
    let json = payload
        .lines()
        .map(|line| line.trim_start_matches("data:").trim())
        .find_map(|line| serde_json::from_str(line).ok())
        .unwrap_or(Value::Null);
    (status, json)
}

pub(crate) fn rpc(id: u64, method: &str, params: &Value) -> Value {
    json!({"jsonrpc": "2.0", "id": id, "method": method, "params": params})
}

fn client(url: &str, token: &str) {
    let hello = rpc(
        1,
        "initialize",
        &json!({"protocolVersion": "2025-03-26", "capabilities": {},
                "clientInfo": {"name": "test", "version": "0"}}),
    );
    let (status, answer) = post(url, Some(token), &hello);
    assert_eq!(status, 200, "{answer}");
    assert_eq!(answer["result"]["serverInfo"]["name"], "codeskimr");
    let (status, answer) = post(url, Some(token), &rpc(2, "tools/list", &json!({})));
    assert_eq!(status, 200, "{answer}");
    let names: Vec<&str> = answer["result"]["tools"]
        .as_array()
        .unwrap()
        .iter()
        .map(|tool| tool["name"].as_str().unwrap())
        .collect();
    assert!(names.contains(&"search_symbols") && names.contains(&"rescan"));
    // No default project in the app: a call that names none is refused, one that names an
    // unknown project says so.
    let call = |id, arguments: &Value| {
        let params = json!({"name": "get_architecture", "arguments": arguments});
        post(url, Some(token), &rpc(id, "tools/call", &params)).1["result"].clone()
    };
    let unscoped = call(3, &json!({}));
    assert_eq!(unscoped["isError"], true);
    assert_eq!(unscoped["structuredContent"]["code"], "MCP-101");
    assert_eq!(unscoped["structuredContent"]["params"]["detail"], "project");
    let unknown = call(4, &json!({"project": 99}));
    assert_eq!(unknown["structuredContent"]["code"], "MCP-201");
    // The same call without the token, or with another one, never reaches the tools.
    for wrong in [None, Some("csk_wrong")] {
        let (status, answer) = post(url, wrong, &rpc(5, "tools/list", &json!({})));
        assert_eq!(status, 401);
        assert_eq!(answer["code"], "API-401");
    }
}

/// A keystore with a fresh installation token, and that token.
pub(crate) fn token_store() -> (KeystoreCredentials<Memory>, String) {
    let store = KeystoreCredentials::new(Memory::default());
    installation_token::load_or_create(&store).unwrap();
    let token = installation_token::stored_token(&store);
    (store, token)
}

/// Serves the MCP route of an app over `locations`, once `prepare` has seen the store, and runs
/// `client` against it with the address and the token.
fn serve_mcp(
    prepare: impl FnOnce(&Arc<SqliteStore>),
    client: impl FnOnce(&str, &str) + Send + 'static,
) {
    let data = tempfile::tempdir().unwrap();
    let locations = locations(data.path());
    let config = config_files::load(&locations, &GlobalOptions::default(), None).unwrap();
    prepare(&open_store(&locations, &config).unwrap());
    let (store, token) = token_store();
    let mut parts = bare_parts(test_ui());
    parts.mcp = Some(
        http_service(
            &config,
            &locations,
            (parts.events.clone(), &crate::memory_keystore::secrets()),
        )
        .unwrap(),
    );
    let (stop, stopped) = oneshot::channel::<()>();
    let (found, url) = channel::<String>();
    let requests = std::thread::spawn(move || {
        let url = url.recv().unwrap();
        client(&url, &token);
        stop.send(()).unwrap();
    });
    serve_for_test(&store, parts, &found, stopped).unwrap();
    requests.join().unwrap();
}

#[test]
fn the_running_app_answers_mcp_at_slash_mcp_with_the_token_only() {
    serve_mcp(|_| {}, client);
}

/// The UI and the MCP service of the running app are built together over one store, so one
/// usages index (#358): both keep a handle of the store that `run` opened for them.
#[test]
fn the_ui_and_the_mcp_service_share_one_store() {
    let data = tempfile::tempdir().unwrap();
    let locations = locations(data.path());
    let global = GlobalOptions::default();
    let config = config_files::load(&locations, &global, None).unwrap();
    let catalog = open_store(&locations, &config).unwrap();
    assert_eq!(Arc::strong_count(&catalog), 1);
    let parts = serving_parts(
        &catalog,
        &config,
        (&global, &locations),
        (EventBus::new(), &crate::memory_keystore::secrets()),
        RunningScans::default(),
    )
    .unwrap();
    // One handle for the commands and one for the MCP service, none for a store of its own.
    assert!(Arc::strong_count(&catalog) >= 3);
    drop(parts);
}

const PROJECT_ADDRESS: &str = "/mcp/99";
const OTHER_PROJECT: u64 = 5;
const OPEN_PROJECT: u64 = 7;
const PROJECT_ADDRESS_OPEN: &str = "/mcp/7";
const WRITING_TOOLS: [&str; 3] = [
    "edit_architecture",
    "write_instruction",
    "sync_explanations",
];

/// Resources are bound too: another project's resource is as unknown as a made-up one, and a
/// plain `/mcp` still reads any project (here: the unregistered one answers `MCP-201`).
fn resources_are_bound(url: &str, token: &str) {
    let read = |path: &str, uri: &str| {
        let params = json!({"uri": uri});
        post_at(url, path, Some(token), &rpc(6, "resources/read", &params)).1["error"].clone()
    };
    let own = read(PROJECT_ADDRESS, "codeskimr://99/errors");
    let other = read(PROJECT_ADDRESS, "codeskimr://5/errors");
    let unscoped = read("/mcp", "codeskimr://5/errors");
    assert_ne!(own, other, "{own} {other}");
    assert_eq!(other["data"]["code"], "API-201", "{other}");
    assert_ne!(unscoped, other);
}

fn project_address_client(url: &str, token: &str) {
    let at = |path: &str, id, method: &str, params: &Value| {
        post_at(url, path, Some(token), &rpc(id, method, params))
    };
    let call = |path: &str, arguments: &Value| {
        let params = json!({"name": "get_architecture", "arguments": arguments});
        at(path, 1, "tools/call", &params).1["result"].clone()
    };
    // The address fixes the project: a call that names none gets the project of the address (an
    // unknown one is `MCP-201`, not `MCP-101` as on `/mcp`).
    let bound = call(PROJECT_ADDRESS, &json!({}));
    assert_eq!(bound["structuredContent"]["code"], "MCP-201");
    // Another project in the argument is refused, and no tool runs.
    let other = call(PROJECT_ADDRESS, &json!({"project": OTHER_PROJECT}));
    assert_eq!(other["isError"], true);
    assert_eq!(other["structuredContent"]["code"], "MCP-101");
    // The same project is fine.
    let same = call(PROJECT_ADDRESS, &json!({"project": 99}));
    assert_eq!(same["structuredContent"]["code"], "MCP-201");
    // The address without a project offers no writing tool and refuses one as unknown.
    let (_, listed) = at("/mcp", 2, "tools/list", &json!({}));
    let names: Vec<&str> = listed["result"]["tools"]
        .as_array()
        .unwrap()
        .iter()
        .map(|tool| tool["name"].as_str().unwrap())
        .collect();
    for writing in WRITING_TOOLS {
        assert!(!names.contains(&writing), "{writing} is offered on /mcp");
        let params = json!({"name": writing, "arguments": {"project": 99}});
        let refused = at("/mcp", 3, "tools/call", &params).1["result"].clone();
        assert_eq!(refused["isError"], true, "{writing}");
    }
    resources_are_bound(url, token);
    // An address whose last part is no id is an unknown path.
    let (status, _) = at("/mcp/abc", 4, "tools/list", &json!({}));
    assert_eq!(status, 404);
    // The token is checked on the address of a project too.
    let (status, _) = post_at(
        url,
        PROJECT_ADDRESS,
        None,
        &rpc(5, "tools/list", &json!({})),
    );
    assert_eq!(status, 401);
}

#[test]
fn the_address_of_a_project_fixes_the_project_of_the_call() {
    serve_mcp(|_| {}, project_address_client);
}

fn tool_names(url: &str, token: &str, path: &str) -> Vec<String> {
    let (_, listed) = post_at(url, path, Some(token), &rpc(1, "tools/list", &json!({})));
    listed["result"]["tools"]
        .as_array()
        .unwrap()
        .iter()
        .map(|tool| tool["name"].as_str().unwrap().to_owned())
        .collect()
}

/// A project that switched a writing tool on (and let agents write) gets it on its own address
/// only; `/mcp` and the address of another project do not offer it.
#[test]
fn a_writing_tool_is_offered_on_the_address_of_the_project_that_switched_it_on() {
    use codeskimr_application::ports::{AgentExplanationSettings, McpToolSettings};
    use codeskimr_domain::{ExplainAgentWrite, ProjectId};
    let open = |store: &Arc<SqliteStore>| {
        let project = ProjectId::new(OPEN_PROJECT);
        store
            .set_explain_agent_write(project, ExplainAgentWrite::On)
            .unwrap();
        store
            .set_project_switch(project, "sync_explanations", true)
            .unwrap();
    };
    serve_mcp(open, |url, token| {
        let own = tool_names(url, token, PROJECT_ADDRESS_OPEN);
        assert!(own.iter().any(|name| name == "sync_explanations"));
        assert!(own.iter().all(|name| name != "edit_architecture"));
        assert!(own.iter().any(|name| name == "search_symbols"));
        for path in ["/mcp", "/mcp/8"] {
            let names = tool_names(url, token, path);
            assert!(
                names.iter().all(|name| name != "sync_explanations"),
                "{path}"
            );
        }
    });
}
