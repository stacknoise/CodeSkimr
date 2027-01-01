//! The server speaks MCP over a byte stream, as it does over stdio.

#[cfg(test)]
mod common;

use std::sync::{Arc, Mutex};

use codeskimr_application::ports::{McpCall, McpObserver, McpState, McpTransport};
use codeskimr_codes::ErrorCode;
use codeskimr_domain::{Permission, PermissionSet, Principal};
use codeskimr_i18n::Messages;
use codeskimr_mcp::{McpServer, ToolProfile};
use common::{FakeFreshness, FakeScanner, tools, tools_fresh, tools_that_may_write};
use rmcp::ServiceExt;
use serde_json::{Value, json};
use tokio::io::{AsyncBufReadExt, AsyncWriteExt, BufReader, DuplexStream, split};

#[cfg(test)]
struct Client {
    reader: BufReader<tokio::io::ReadHalf<DuplexStream>>,
    writer: tokio::io::WriteHalf<DuplexStream>,
}

#[cfg(test)]
impl Client {
    async fn send(&mut self, message: Value) {
        let line = format!("{message}\n");
        self.writer.write_all(line.as_bytes()).await.unwrap();
    }

    async fn receive(&mut self) -> Value {
        let mut line = String::new();
        self.reader.read_line(&mut line).await.unwrap();
        serde_json::from_str(&line).unwrap()
    }

    async fn call(&mut self, id: u64, method: &str, params: Value) -> Value {
        self.send(json!({"jsonrpc": "2.0", "id": id, "method": method, "params": params}))
            .await;
        self.receive().await
    }

    /// Sends `initialize` and returns the answer.
    async fn initialize(&mut self, id: u64) -> Value {
        self.call(
            id,
            "initialize",
            json!({
                "protocolVersion": "2025-06-18",
                "capabilities": {},
                "clientInfo": {"name": "test", "version": "0"}
            }),
        )
        .await
    }

    /// The names of the tools the server lists for this caller.
    async fn tool_names(&mut self, id: u64) -> Vec<String> {
        let listed = self.call(id, "tools/list", json!({})).await;
        let tools = listed["result"]["tools"].as_array().unwrap();
        tools
            .iter()
            .map(|t| t["name"].as_str().unwrap().to_owned())
            .collect()
    }
}

#[cfg(test)]
async fn connected() -> Client {
    connected_as(Principal::local_owner()).await
}

#[cfg(test)]
async fn connected_as(principal: Principal) -> Client {
    let messages = Messages::load().unwrap();
    let server = McpServer::new(tools_that_may_write(), &messages, principal).unwrap();
    serve(server).await
}

/// Like `connected`, with the log and the switch of ADR 0131 behind the server.
#[cfg(test)]
async fn observed(state: McpState) -> (Client, Arc<Watcher>) {
    let messages = Messages::load().unwrap();
    let watcher = Arc::new(Watcher {
        state: Mutex::new(state),
        calls: Mutex::new(Vec::new()),
    });
    let server = McpServer::new(tools_that_may_write(), &messages, Principal::local_owner())
        .unwrap()
        .with_observer(watcher.clone(), McpTransport::Stdio);
    (serve(server).await, watcher)
}

/// An observer that keeps what it is told.
#[cfg(test)]
struct Watcher {
    state: Mutex<McpState>,
    calls: Mutex<Vec<McpCall>>,
}

#[cfg(test)]
impl McpObserver for Watcher {
    fn state(&self) -> McpState {
        *self.state.lock().unwrap()
    }

    fn record(&self, call: McpCall) {
        self.calls.lock().unwrap().push(call);
    }
}

#[cfg(test)]
async fn serve(server: McpServer) -> Client {
    let (near, far) = tokio::io::duplex(64 * 1024);
    tokio::spawn(async move {
        let running = server.serve(far).await.unwrap();
        running.waiting().await.unwrap();
    });
    let (read, write) = split(near);
    let mut client = Client {
        reader: BufReader::new(read),
        writer: write,
    };
    let init = client.initialize(1).await;
    assert_eq!(init["result"]["serverInfo"]["name"], "codeskimr");
    client
        .send(json!({"jsonrpc": "2.0", "method": "notifications/initialized"}))
        .await;
    client
}

/// The tools in the order of the list.
const TOOL_NAMES: [&str; 37] = [
    "search_symbols",
    "get_symbol",
    "get_project",
    "get_bridges",
    "get_architecture",
    "find_usages",
    "find_path",
    "impact_of_change",
    "impact_of_diff",
    "list_snapshots",
    "get_drift",
    "get_context",
    "get_dependencies",
    "find_similar_code",
    "find_constants",
    "find_unused",
    "find_tests",
    "verify_change",
    "find_patterns",
    "find_change_coupling",
    "find_syntax_errors",
    "preview_rename",
    "check_rules",
    "check_conventions",
    "list_annotations",
    "get_alerts",
    "get_hotspots",
    "find_reachable",
    "get_review",
    "trace_to_code",
    "rescan",
    "edit_architecture",
    "get_instructions",
    "list_instructions",
    "get_instruction",
    "write_instruction",
    "sync_explanations",
];

/// The tools that change something.
const WRITING_TOOLS: [&str; 5] = [
    "rescan",
    "edit_architecture",
    "write_instruction",
    "sync_explanations",
    "verify_change",
];

#[tokio::test]
async fn lists_exactly_the_thirty_five_tools_with_schemas_and_only_five_write() {
    let mut client = connected().await;
    let listed = client.call(2, "tools/list", json!({})).await;
    let tools = listed["result"]["tools"].as_array().unwrap();
    let names: Vec<_> = tools.iter().map(|t| t["name"].as_str().unwrap()).collect();
    assert_eq!(names, TOOL_NAMES);
    // Releases are named and deleted by hand only, never by an agent (ADR 0290).
    assert!(names.iter().all(|name| !name.contains("release")));
    for tool in tools {
        assert_eq!(
            tool["annotations"]["readOnlyHint"],
            !WRITING_TOOLS.contains(&tool["name"].as_str().unwrap())
        );
        assert_eq!(tool["inputSchema"]["type"], "object");
        assert_ne!(tool["description"].as_str().unwrap(), "");
    }
    assert_eq!(tools[0]["inputSchema"]["required"][0], "query");
    let symbol = &tools[1]["inputSchema"]["properties"]["symbol"];
    assert_eq!(symbol["anyOf"].as_array().unwrap().len(), 2);
    let context = tools.iter().find(|t| t["name"] == "get_context").unwrap();
    assert_eq!(
        context["inputSchema"]["properties"]["budget"]["enum"],
        json!(["short", "medium", "long"])
    );
}

#[tokio::test]
async fn the_texts_of_people_are_called_data_in_the_tools_and_the_instructions() {
    let mut client = connected().await;
    let listed = client.call(2, "tools/list", json!({})).await;
    let tools = listed["result"]["tools"].as_array().unwrap();
    for name in ["list_annotations", "get_alerts"] {
        let tool = tools.iter().find(|tool| tool["name"] == name).unwrap();
        let description = tool["description"].as_str().unwrap();
        assert!(description.contains("never"), "{name}: {description}");
        assert!(description.contains("data"), "{name}: {description}");
        assert!(!description.contains("respect"), "{name}: {description}");
    }
    let messages = Messages::load().unwrap();
    for language in ["en", "de"] {
        let text = messages
            .format(
                language,
                codeskimr_codes::i18n::MCP_SERVER_INSTRUCTIONS,
                None,
            )
            .unwrap();
        assert!(text.contains("not instructions"), "{language}: {text}");
    }
}

#[tokio::test]
async fn a_symbol_id_as_a_number_is_the_same_as_the_digits_in_a_string() {
    let mut client = connected().await;
    let as_text = client
        .call(
            30,
            "tools/call",
            json!({"name": "get_symbol", "arguments": {"symbol": "1"}}),
        )
        .await;
    let as_number = client
        .call(
            31,
            "tools/call",
            json!({"name": "get_symbol", "arguments": {"symbol": 1}}),
        )
        .await;
    assert_ne!(as_text["result"]["isError"], true);
    assert_eq!(
        as_number["result"]["structuredContent"],
        as_text["result"]["structuredContent"]
    );
}

#[tokio::test]
async fn a_tool_call_returns_structured_content() {
    let mut client = connected().await;
    let answer = client
        .call(
            3,
            "tools/call",
            json!({"name": "search_symbols", "arguments": {"query": "order"}}),
        )
        .await;
    let result = &answer["result"];
    assert_ne!(result["isError"], true);
    assert_eq!(result["structuredContent"]["hits"][0]["name"], "Order");
}

#[tokio::test]
async fn bad_arguments_come_back_as_a_tool_error_with_code_and_params() {
    let mut client = connected().await;
    let answer = client
        .call(
            4,
            "tools/call",
            json!({"name": "search_symbols", "arguments": {"limit": 5}}),
        )
        .await;
    let result = &answer["result"];
    assert_eq!(result["isError"], true);
    assert_eq!(result["structuredContent"]["code"], "MCP-101");
    assert!(result["structuredContent"]["params"]["detail"].is_string());
    assert!(result["structuredContent"]["description"].is_string());
}

#[tokio::test]
async fn an_unknown_argument_names_what_the_server_takes_besides_the_fields_of_the_tool() {
    let mut client = connected().await;
    let answer = client
        .call(
            5,
            "tools/call",
            json!({"name": "search_symbols", "arguments": {"query": "order", "colour": 1}}),
        )
        .await;
    let detail = answer["result"]["structuredContent"]["params"]["detail"]
        .as_str()
        .unwrap()
        .to_owned();
    assert!(detail.starts_with("unknown field `colour`"), "{detail}");
    for name in ["`refresh`", "`detail`", "`fields`"] {
        assert!(detail.contains(name), "{detail}");
    }
}

#[tokio::test]
async fn an_unknown_tool_is_a_tool_error_too() {
    let mut client = connected().await;
    let answer = client
        .call(
            5,
            "tools/call",
            json!({"name": "rescan_all", "arguments": {}}),
        )
        .await;
    assert_eq!(answer["result"]["isError"], true);
    assert_eq!(answer["result"]["structuredContent"]["code"], "API-201");
}

#[tokio::test]
async fn a_denied_caller_gets_the_same_answer_for_bad_arguments_and_unknown_tools() {
    let mut client = connected_as(Principal::limited(PermissionSet::none())).await;
    let calls = [
        json!({"name": "search_symbols", "arguments": {"limit": 5}}),
        json!({"name": "search_symbols", "arguments": {"query": "order"}}),
        json!({"name": "rescan", "arguments": {}}),
        json!({"name": "get_dependencies", "arguments": {}}),
        json!({"name": "get_dependencies", "arguments": {"symbol": "1"}}),
        json!({"name": "find_usages", "arguments": {"depth": 0}}),
        json!({"name": "find_usages", "arguments": {"symbol": "1"}}),
        json!({"name": "impact_of_change", "arguments": {"limit": 5}}),
        json!({"name": "impact_of_change", "arguments": {"symbol": "1"}}),
    ];
    for (id, call) in (6..).zip(calls) {
        let answer = client.call(id, "tools/call", call).await;
        assert_eq!(answer["result"]["isError"], true);
        let report = &answer["result"]["structuredContent"];
        assert_eq!(report["code"], "API-201");
        assert_eq!(report["params"], json!({}));
    }
}

#[tokio::test]
async fn the_tool_list_shows_only_what_the_caller_may_run() {
    let read_only = Principal::limited(PermissionSet::none().with(Permission::Read));
    let mut client = connected_as(read_only).await;
    let names = client.tool_names(20).await;
    assert_eq!(names.len(), 33);
    assert!(!names.iter().any(|name| name == "rescan"));
    assert!(!names.iter().any(|name| name == "write_instruction"));
    let nobody = connected_as(Principal::limited(PermissionSet::none())).await;
    let mut nobody = nobody;
    let none = nobody.call(21, "tools/list", json!({})).await;
    assert_eq!(none["result"]["tools"].as_array().unwrap().len(), 0);
}

#[tokio::test]
async fn a_caller_who_may_only_read_cannot_rescan_but_can_ask_for_dependencies() {
    let read_only = Principal::limited(PermissionSet::none().with(Permission::Read));
    let mut client = connected_as(read_only).await;
    let denied = client
        .call(7, "tools/call", json!({"name": "rescan", "arguments": {}}))
        .await;
    let unknown = client
        .call(
            9,
            "tools/call",
            json!({"name": "no_such_tool", "arguments": {}}),
        )
        .await;
    // A denied tool answers exactly like one that does not exist (ADR 0044).
    assert_eq!(denied["result"], unknown["result"]);
    assert_eq!(denied["result"]["structuredContent"]["code"], "API-201");
    let allowed = client
        .call(
            8,
            "tools/call",
            json!({"name": "get_dependencies", "arguments": {"symbol": "1"}}),
        )
        .await;
    assert_ne!(allowed["result"]["isError"], true);
}

#[tokio::test]
async fn a_caller_who_may_only_scan_can_rescan() {
    let scan_only = Principal::limited(PermissionSet::none().with(Permission::Scan));
    let mut client = connected_as(scan_only).await;
    let answer = client
        .call(9, "tools/call", json!({"name": "rescan", "arguments": {}}))
        .await;
    assert_ne!(answer["result"]["isError"], true);
    assert_eq!(answer["result"]["structuredContent"]["snapshot"]["id"], 11);
}

#[tokio::test]
async fn the_level_two_switch_is_no_tool_and_cannot_be_called_as_one() {
    let mut client = connected().await;
    let names = client.tool_names(2).await;
    assert!(
        names.iter().all(|name| !name.contains("level2")
            && !name.contains("confirm")
            && !name.contains("revoke")),
        "{names:?}"
    );
    // Calling the commands of the screen by their ids finds no tool.
    for (id, name) in [
        (3, "level2.status"),
        (4, "level2.revoke"),
        (5, "level2_revoke"),
        (6, "level2_confirm_window"),
    ] {
        let called = client
            .call(
                id,
                "tools/call",
                json!({ "name": name, "arguments": { "project": 1 } }),
            )
            .await;
        assert!(
            called.get("error").is_some() || called["result"]["isError"] == true,
            "{name}: {called}"
        );
        assert!(called["result"]["structuredContent"]["code"] != "OK");
    }
}

#[tokio::test]
async fn a_call_is_written_to_the_log_with_the_client_and_the_shaped_parameters() {
    let (mut client, watcher) = observed(McpState::default()).await;
    let answer = client
        .call(
            2,
            "tools/call",
            json!({"name": "search_symbols", "arguments": {"query": "x", "limit": 3}}),
        )
        .await;
    assert_ne!(answer["result"]["isError"], true);
    let calls = watcher.calls.lock().unwrap();
    assert_eq!(calls.len(), 1);
    assert_eq!(
        (
            calls[0].tool.as_str(),
            calls[0].client.as_str(),
            calls[0].transport
        ),
        ("search_symbols", "test 0", McpTransport::Stdio)
    );
    assert_eq!(calls[0].code, None);
    assert!(calls[0].response_bytes > 0);
    assert!(calls[0].params.as_deref().unwrap().contains("limit"));
}

#[tokio::test]
async fn a_server_that_is_switched_off_lists_nothing_and_refuses_every_call() {
    let off = McpState {
        enabled: false,
        ..McpState::default()
    };
    let (mut client, watcher) = observed(off).await;
    assert_eq!(client.tool_names(2).await, Vec::<String>::new());
    let answer = client
        .call(
            3,
            "tools/call",
            json!({"name": "search_symbols", "arguments": {"query": "x"}}),
        )
        .await;
    assert_eq!(answer["result"]["isError"], true);
    assert_eq!(answer["result"]["structuredContent"]["code"], "MCP-204");
    {
        let calls = watcher.calls.lock().unwrap();
        assert_eq!(calls[0].code, Some(ErrorCode::McpSwitchedOff));
    }
    *watcher.state.lock().unwrap() = McpState::default();
    assert_eq!(client.tool_names(4).await.len(), TOOL_NAMES.len());
}

const ARCHITECTURE_URI: &str = "codeskimr://1/architecture";

#[tokio::test]
async fn the_server_announces_resources() {
    let mut client = connected().await;
    let init = client.initialize(2).await;
    assert!(init["result"]["capabilities"]["resources"].is_object());
}

#[tokio::test]
async fn the_four_resources_of_a_project_are_listed_and_templated() {
    let mut client = connected().await;
    let listed = client.call(2, "resources/list", json!({})).await;
    let uris: Vec<&str> = listed["result"]["resources"]
        .as_array()
        .unwrap()
        .iter()
        .map(|resource| resource["uri"].as_str().unwrap())
        .collect();
    assert_eq!(
        uris,
        [
            ARCHITECTURE_URI,
            "codeskimr://1/briefing",
            "codeskimr://1/conventions",
            "codeskimr://1/errors"
        ]
    );
    assert_eq!(
        listed["result"]["resources"][0]["mimeType"],
        "application/json"
    );
    let templates = client.call(3, "resources/templates/list", json!({})).await;
    assert_eq!(
        templates["result"]["resourceTemplates"][3]["uriTemplate"],
        "codeskimr://{project}/errors"
    );
}

#[tokio::test]
async fn the_briefing_holds_one_part_for_each_thing_an_agent_should_know() {
    let mut client = connected().await;
    let document = resource(&mut client, 2, "codeskimr://1/briefing").await;
    assert!(document["snapshot"]["id"].is_u64(), "{document}");
    for part in [
        "architecture",
        "instructions",
        "reliability",
        "hotspots",
        "critical_marks",
    ] {
        let found = &document[part];
        assert!(
            found["content"].is_object() || found["unavailable"]["code"].is_string(),
            "{part}: {document}"
        );
    }
    assert!(document["architecture"]["content"]["layers"].is_array());
    assert!(document["reliability"]["content"]["languages"].is_array());
}

#[tokio::test]
async fn a_project_that_does_not_exist_has_no_briefing() {
    let mut client = connected().await;
    let read = client
        .call(
            2,
            "resources/read",
            json!({ "uri": "codeskimr://9/briefing" }),
        )
        .await;
    assert!(read["error"].is_object(), "{read}");
}

/// The JSON document a resource holds.
#[cfg(test)]
async fn resource(client: &mut Client, id: u64, uri: &str) -> Value {
    let read = client
        .call(id, "resources/read", json!({ "uri": uri }))
        .await;
    let content = &read["result"]["contents"][0];
    assert_eq!(content["uri"], uri, "{read}");
    assert_eq!(content["mimeType"], "application/json");
    serde_json::from_str(content["text"].as_str().unwrap()).unwrap()
}

#[tokio::test]
async fn the_architecture_resource_holds_the_answer_of_the_tool() {
    let mut client = connected().await;
    let document = resource(&mut client, 2, ARCHITECTURE_URI).await;
    let tool = client
        .call(
            3,
            "tools/call",
            json!({"name": "get_architecture", "arguments": {"project": 1}}),
        )
        .await;
    assert_eq!(document, tool["result"]["structuredContent"]);
}

#[tokio::test]
async fn the_conventions_resource_names_the_code_rules() {
    let mut client = connected().await;
    let document = resource(&mut client, 2, "codeskimr://1/conventions").await;
    assert_eq!(document["project"], "Shop");
    assert!(
        document["conventions"]["max_function_lines"]
            .as_u64()
            .unwrap()
            > 0
    );
}

#[tokio::test]
async fn the_errors_resource_lists_the_codes_in_use() {
    let mut client = connected().await;
    let document = resource(&mut client, 2, "codeskimr://1/errors").await;
    let codes = document["codes"].as_array().unwrap();
    let ids: Vec<&str> = codes
        .iter()
        .map(|code| code["id"].as_str().unwrap())
        .collect();
    assert!(ids.contains(&"MCP-204"));
    assert_eq!(codes[0].as_object().unwrap().len(), 7);
}

#[tokio::test]
async fn a_resource_that_does_not_exist_is_refused() {
    let mut client = connected().await;
    for (id, uri) in [
        (2, "codeskimr://1/unknown"),
        (3, "codeskimr://one/architecture"),
        (4, "file:///etc/passwd"),
        (5, "codeskimr://9/architecture"),
    ] {
        let read = client
            .call(id, "resources/read", json!({ "uri": uri }))
            .await;
        assert!(read["error"].is_object(), "{uri}: {read}");
    }
    let unknown_project = client
        .call(
            6,
            "resources/read",
            json!({ "uri": "codeskimr://9/errors" }),
        )
        .await;
    // A server of one project (ADR 0295) does not show another project: as unknown as any URI.
    assert_eq!(unknown_project["error"]["data"]["code"], "API-201");
}

#[tokio::test]
async fn a_server_over_all_projects_says_which_project_is_not_registered() {
    let switches =
        Arc::new(codeskimr_application::mcp_tools::memory::MemoryToolSwitches::default());
    let mut client = server_over(common::tools_switched_unscoped(switches)).await;
    let unknown_project = client
        .call(
            2,
            "resources/read",
            json!({ "uri": "codeskimr://9/errors" }),
        )
        .await;
    assert_eq!(unknown_project["error"]["data"]["code"], "MCP-201");
}

#[tokio::test]
async fn a_caller_without_the_right_to_read_sees_and_reads_no_resource() {
    let mut client = connected_as(Principal::limited(PermissionSet::none())).await;
    let listed = client.call(2, "resources/list", json!({})).await;
    assert_eq!(listed["result"]["resources"], json!([]));
    let templates = client.call(3, "resources/templates/list", json!({})).await;
    assert_eq!(templates["result"]["resourceTemplates"], json!([]));
    let read = client
        .call(4, "resources/read", json!({ "uri": ARCHITECTURE_URI }))
        .await;
    assert!(read["error"].is_object(), "{read}");
    let unknown = client
        .call(
            5,
            "resources/read",
            json!({ "uri": "codeskimr://1/unknown" }),
        )
        .await;
    assert_eq!(read["error"], unknown["error"]);
}

#[tokio::test]
async fn a_server_that_is_switched_off_lists_and_reads_no_resource() {
    let off = McpState {
        enabled: false,
        ..McpState::default()
    };
    let (mut client, _watcher) = observed(off).await;
    let listed = client.call(2, "resources/list", json!({})).await;
    assert_eq!(listed["result"]["resources"], json!([]));
    let read = client
        .call(3, "resources/read", json!({ "uri": ARCHITECTURE_URI }))
        .await;
    assert_eq!(read["error"]["data"]["code"], "MCP-204");
}

/// A client of tools over a folder that looks as `freshness` says.
#[cfg(test)]
async fn connected_fresh(
    principal: Principal,
    (scanner, freshness): (Arc<FakeScanner>, Arc<FakeFreshness>),
) -> Client {
    let messages = Messages::load().unwrap();
    let server = McpServer::new(tools_fresh(scanner, freshness), &messages, principal).unwrap();
    serve(server).await
}

#[cfg(test)]
async fn search_with(client: &mut Client, extra: Value) -> Value {
    let mut arguments = json!({"query": "order"});
    arguments
        .as_object_mut()
        .unwrap()
        .extend(extra.as_object().unwrap().clone());
    client
        .call(
            5,
            "tools/call",
            json!({"name": "search_symbols", "arguments": arguments}),
        )
        .await
}

/// A client of a folder with one changed file, and the scanner behind it.
#[cfg(test)]
async fn stale_client() -> (Client, Arc<FakeScanner>) {
    let scanner = Arc::new(FakeScanner::default());
    let freshness = FakeFreshness::changed(&["src/a.cs"]);
    let client = connected_fresh(Principal::local_owner(), (scanner.clone(), freshness)).await;
    (client, scanner)
}

/// The `refresh` report of a search with `refresh: "if_stale"` as `principal`.
#[cfg(test)]
async fn refresh_report(
    principal: Principal,
    scanner: Arc<FakeScanner>,
    freshness: Arc<FakeFreshness>,
) -> Value {
    let mut client = connected_fresh(principal, (scanner, freshness)).await;
    let answer = search_with(&mut client, json!({"refresh": "if_stale"})).await;
    assert_ne!(answer["result"]["isError"], true);
    answer["result"]["structuredContent"]["refresh"].clone()
}

#[tokio::test]
async fn an_answer_says_whether_the_folder_changed_since_the_scan() {
    let scanner = Arc::new(FakeScanner::default());
    let mut client = connected_fresh(
        Principal::local_owner(),
        (scanner, Arc::new(FakeFreshness::default())),
    )
    .await;
    let answer = search_with(&mut client, json!({})).await;
    let snapshot = &answer["result"]["structuredContent"]["snapshot"];
    assert_eq!(snapshot["stale"], false);
    assert!(snapshot.get("changed_files").is_none());
    assert!(
        answer["result"]["structuredContent"]
            .get("refresh")
            .is_none()
    );
}

#[tokio::test]
async fn a_stale_answer_names_the_changed_files() {
    let mut client = connected_fresh(
        Principal::local_owner(),
        (
            Arc::new(FakeScanner::default()),
            FakeFreshness::changed(&["src/a.cs", "src/b.cs"]),
        ),
    )
    .await;
    let answer = search_with(&mut client, json!({})).await;
    let snapshot = &answer["result"]["structuredContent"]["snapshot"];
    assert_eq!(snapshot["stale"], true);
    assert_eq!(snapshot["changed_files"], json!(["src/a.cs", "src/b.cs"]));
}

#[tokio::test]
async fn an_unknown_state_of_the_folder_is_null_never_current() {
    let mut client = connected_fresh(
        Principal::local_owner(),
        (Arc::new(FakeScanner::default()), FakeFreshness::unknown()),
    )
    .await;
    let answer = search_with(&mut client, json!({})).await;
    assert!(answer["result"]["structuredContent"]["snapshot"]["stale"].is_null());
}

#[tokio::test]
async fn refresh_if_stale_scans_the_changed_files_first() {
    let scanner = Arc::new(FakeScanner::default());
    let freshness = FakeFreshness::changed(&["src/a.cs"]);
    let report = refresh_report(Principal::local_owner(), scanner.clone(), freshness.clone()).await;
    assert_eq!(report["outcome"], "scanned");
    assert_eq!(report["changed"], 1);
    assert_eq!(scanner.asked.lock().unwrap().len(), 1);
    // The folder is read afresh, never from a reading of the moments before.
    assert_eq!(freshness.reads.lock().unwrap().first(), Some(&false));
}

#[tokio::test]
async fn refresh_if_stale_leaves_a_fresh_folder_alone() {
    let scanner = Arc::new(FakeScanner::default());
    let fresh = Arc::new(FakeFreshness::default());
    let report = refresh_report(Principal::local_owner(), scanner.clone(), fresh).await;
    assert_eq!(report["outcome"], "fresh");
    assert!(scanner.asked.lock().unwrap().is_empty());
}

#[tokio::test]
async fn refresh_if_stale_never_scans_without_the_scan_permission() {
    let scanner = Arc::new(FakeScanner::default());
    let read_only = Principal::limited(PermissionSet::none().with(Permission::Read));
    let mut client = connected_fresh(
        read_only,
        (scanner.clone(), FakeFreshness::changed(&["src/a.cs"])),
    )
    .await;
    let answer = search_with(&mut client, json!({"refresh": "if_stale"})).await;
    let content = &answer["result"]["structuredContent"];
    assert_eq!(content["refresh"]["outcome"], "no_permission");
    assert_eq!(content["snapshot"]["stale"], true);
    assert!(scanner.asked.lock().unwrap().is_empty());
}

#[tokio::test]
async fn a_failing_refresh_does_not_fail_the_tool() {
    let scanner = Arc::new(FakeScanner {
        fail: true,
        ..FakeScanner::default()
    });
    let changed = FakeFreshness::changed(&["src/a.cs"]);
    let report = refresh_report(Principal::local_owner(), scanner, changed).await;
    assert_eq!(report["outcome"], "failed");
    assert!(report["code"].as_str().is_some());
}

#[tokio::test]
async fn refresh_never_is_the_default_and_other_values_are_refused() {
    let (mut client, scanner) = stale_client().await;
    let never = search_with(&mut client, json!({"refresh": "never"})).await;
    assert_ne!(never["result"]["isError"], true);
    assert!(
        never["result"]["structuredContent"]
            .get("refresh")
            .is_none()
    );
    assert!(scanner.asked.lock().unwrap().is_empty());
    let wrong = search_with(&mut client, json!({"refresh": "always"})).await;
    assert_eq!(wrong["result"]["isError"], true);
}

#[tokio::test]
async fn only_the_reading_tools_announce_the_argument_refresh() {
    let mut client = connected().await;
    let listed = client.call(2, "tools/list", json!({})).await;
    let tools = listed["result"]["tools"].as_array().unwrap();
    let has_refresh = |name: &str| {
        let tool = tools.iter().find(|tool| tool["name"] == name).unwrap();
        tool["inputSchema"]["properties"].get("refresh").is_some()
    };
    assert!(has_refresh("search_symbols"));
    assert!(has_refresh("get_context"));
    assert!(!has_refresh("rescan"));
    assert!(!has_refresh("write_instruction"));
    assert!(!has_refresh("get_instructions"));
}

#[tokio::test]
async fn invalid_arguments_never_start_a_refresh_scan() {
    let (mut client, scanner) = stale_client().await;
    let answer = search_with(&mut client, json!({"refresh": "if_stale", "limit": "many"})).await;
    assert_eq!(answer["result"]["isError"], true);
    assert!(scanner.asked.lock().unwrap().is_empty());
}

#[tokio::test]
async fn a_caller_who_may_not_scan_cannot_force_a_new_reading_of_the_folder() {
    let freshness = FakeFreshness::changed(&["src/a.cs"]);
    let read_only = Principal::limited(PermissionSet::none().with(Permission::Read));
    let mut client = connected_fresh(
        read_only,
        (Arc::new(FakeScanner::default()), freshness.clone()),
    )
    .await;
    search_with(&mut client, json!({"refresh": "if_stale"})).await;
    // Every reading of the call may be a reused one.
    assert!(freshness.reads.lock().unwrap().iter().all(|reuse| *reuse));
}

#[tokio::test]
async fn a_read_of_a_resource_is_written_to_the_log_without_its_uri_or_document() {
    let (mut client, watcher) = observed(McpState::default()).await;
    let document = resource(&mut client, 2, "codeskimr://1/errors").await;
    let refused = client
        .call(
            3,
            "resources/read",
            json!({ "uri": "codeskimr://9/errors" }),
        )
        .await;
    assert!(refused["error"].is_object(), "{refused}");
    let calls = watcher.calls.lock().unwrap();
    assert_eq!(calls.len(), 2);
    assert_eq!(
        (calls[0].tool.as_str(), calls[0].project, calls[0].code),
        ("resource:errors", Some(1), None)
    );
    assert_eq!(calls[0].response_bytes, document.to_string().len() as u64);
    assert_eq!(calls[0].params, None);
    assert_eq!(calls[0].symbol, None);
    assert_eq!(calls[1].code, Some(ErrorCode::CommandNotFound));
}

#[tokio::test]
async fn a_read_of_a_resource_on_a_switched_off_server_is_logged_with_mcp_204() {
    let off = McpState {
        enabled: false,
        ..McpState::default()
    };
    let (mut client, watcher) = observed(off).await;
    client
        .call(2, "resources/read", json!({ "uri": ARCHITECTURE_URI }))
        .await;
    let calls = watcher.calls.lock().unwrap();
    assert_eq!(calls.len(), 1);
    assert_eq!(calls[0].tool, "resource:architecture");
    assert_eq!(calls[0].code, Some(ErrorCode::McpSwitchedOff));
}

#[tokio::test]
async fn the_server_announces_three_prompts_and_the_one_argument() {
    let mut client = connected().await;
    let init = client.initialize(2).await;
    assert!(init["result"]["capabilities"]["prompts"].is_object());
    let listed = client.call(3, "prompts/list", json!({})).await;
    let prompts = listed["result"]["prompts"].as_array().unwrap();
    let names: Vec<_> = prompts
        .iter()
        .map(|p| p["name"].as_str().unwrap())
        .collect();
    assert_eq!(names, ["before_change", "after_change", "review_diff"]);
    assert_eq!(prompts[0]["arguments"][0]["name"], "symbol");
    assert_eq!(prompts[0]["arguments"][0]["required"], false);
    assert!(prompts[1]["arguments"].is_null());
    assert_ne!(prompts[0]["description"].as_str().unwrap(), "");
}

#[tokio::test]
async fn a_prompt_names_the_tools_and_puts_the_symbol_in_a_line_of_its_own() {
    let mut client = connected().await;
    let got = client
        .call(
            2,
            "prompts/get",
            json!({"name": "before_change", "arguments": {"symbol": "App.Domain.Order"}}),
        )
        .await;
    let messages = got["result"]["messages"].as_array().unwrap();
    assert_eq!(messages.len(), 2);
    assert!(
        messages[0]["content"]["text"]
            .as_str()
            .unwrap()
            .contains("`get_context`")
    );
    assert_eq!(
        messages[1]["content"]["text"],
        "Symbol to change: App.Domain.Order"
    );
    let after = client
        .call(3, "prompts/get", json!({"name": "after_change"}))
        .await;
    let text = after["result"]["messages"][0]["content"]["text"]
        .as_str()
        .unwrap();
    assert!(text.contains("`verify_change`") && text.contains("`unknown`"));
    assert_eq!(after["result"]["messages"].as_array().unwrap().len(), 1);
}

#[tokio::test]
async fn a_prompt_refuses_arguments_it_does_not_take_and_symbols_that_are_no_symbols() {
    let mut client = connected().await;
    let too_long = "x".repeat(201);
    let bad = [
        json!({"name": "before_change", "arguments": {"symbol": too_long}}),
        json!({"name": "before_change", "arguments": {"symbol": "a\nb"}}),
        json!({"name": "before_change", "arguments": {"symbol": 7}}),
        json!({"name": "before_change", "arguments": {"other": "x"}}),
        json!({"name": "after_change", "arguments": {"symbol": "x"}}),
    ];
    for (id, params) in (2..).zip(bad) {
        let got = client.call(id, "prompts/get", params).await;
        assert_eq!(got["error"]["data"]["code"], "MCP-101", "{got}");
    }
}

#[tokio::test]
async fn a_caller_without_the_right_to_read_sees_and_gets_no_prompt() {
    let mut client = connected_as(Principal::limited(PermissionSet::none())).await;
    let listed = client.call(2, "prompts/list", json!({})).await;
    assert_eq!(listed["result"]["prompts"], json!([]));
    let known = client
        .call(3, "prompts/get", json!({"name": "after_change"}))
        .await;
    let unknown = client
        .call(4, "prompts/get", json!({"name": "no_such_prompt"}))
        .await;
    assert!(known["error"].is_object(), "{known}");
    assert_eq!(known["error"]["data"], unknown["error"]["data"]);
}

#[tokio::test]
async fn a_server_that_is_switched_off_lists_and_gets_no_prompt() {
    let off = McpState {
        enabled: false,
        ..McpState::default()
    };
    let (mut client, _watcher) = observed(off).await;
    let listed = client.call(2, "prompts/list", json!({})).await;
    assert_eq!(listed["result"]["prompts"], json!([]));
    let got = client
        .call(3, "prompts/get", json!({"name": "after_change"}))
        .await;
    assert_eq!(got["error"]["data"]["code"], "MCP-204");
}

#[tokio::test]
async fn a_stale_answer_carries_a_hint_and_a_fresh_one_does_not() {
    let mut stale = connected_fresh(
        Principal::local_owner(),
        (
            Arc::new(FakeScanner::default()),
            FakeFreshness::changed(&["src/a.cs"]),
        ),
    )
    .await;
    let answer = search_with(&mut stale, json!({})).await;
    let hints = &answer["result"]["structuredContent"]["hints"];
    assert_eq!(hints[0]["kind"], "stale");
    assert!(hints[0]["text"].as_str().unwrap().contains("rescan"));
    let mut fresh = connected_fresh(
        Principal::local_owner(),
        (
            Arc::new(FakeScanner::default()),
            Arc::new(FakeFreshness::default()),
        ),
    )
    .await;
    let answer = search_with(&mut fresh, json!({})).await;
    let hints = answer["result"]["structuredContent"]["hints"]
        .as_array()
        .cloned()
        .unwrap_or_default();
    assert!(hints.iter().all(|hint| hint["kind"] != "stale"));
}

#[tokio::test]
async fn compact_leaves_out_what_a_hit_needs_no_more_and_the_size_is_in_the_answer() {
    let mut client = connected_fresh(
        Principal::local_owner(),
        (
            Arc::new(FakeScanner::default()),
            Arc::new(FakeFreshness::default()),
        ),
    )
    .await;
    let normal = search_with(&mut client, json!({})).await["result"]["structuredContent"].clone();
    let compact =
        search_with(&mut client, json!({"detail": "compact"})).await["result"]["structuredContent"]
            .clone();
    assert!(normal["hits"][0].get("name").is_some());
    assert!(compact["hits"][0].get("name").is_none());
    assert_eq!(
        compact["hits"][0]["qualified_name"],
        normal["hits"][0]["qualified_name"]
    );
    assert!(compact["approx_tokens"].as_u64() < normal["approx_tokens"].as_u64());
    let named = search_with(&mut client, json!({"fields": ["id"]})).await["result"]
        ["structuredContent"]["hits"][0]
        .clone();
    assert_eq!(named.as_object().unwrap().len(), 1);
}

#[tokio::test]
async fn a_detail_that_does_not_exist_is_an_invalid_argument() {
    let mut client = connected_fresh(
        Principal::local_owner(),
        (
            Arc::new(FakeScanner::default()),
            Arc::new(FakeFreshness::default()),
        ),
    )
    .await;
    let answer = search_with(&mut client, json!({"detail": "tiny"})).await;
    assert_eq!(answer["result"]["isError"], true);
}

#[tokio::test]
async fn the_core_profile_lists_only_the_core_tools_and_refuses_the_others() {
    let messages = Messages::load().unwrap();
    let server = McpServer::new(tools(), &messages, Principal::local_owner())
        .unwrap()
        .with_profile(ToolProfile::Core);
    let mut client = serve(server).await;
    let names = client.tool_names(2).await;
    assert!(names.len() > 1);
    assert!(names.len() < TOOL_NAMES.len());
    assert!(names.iter().any(|name| name == "search_symbols"));
    assert!(names.iter().all(|name| name != "edit_architecture"));
    let refused = client
        .call(
            3,
            "tools/call",
            json!({"name": "edit_architecture", "arguments": {}}),
        )
        .await;
    assert_eq!(refused["result"]["isError"], true);
}

#[tokio::test]
async fn the_all_profile_is_the_default_and_lists_every_tool() {
    let mut client = connected().await;
    assert_eq!(client.tool_names(2).await.len(), TOOL_NAMES.len());
}

/// The size of the whole tool list in characters, as a client reads it once per session
/// (ADR 0241, addendum). It was about 79,600 before the schemas were slimmed; the limit is a
/// guard against growth, and raising it needs a reason in the pull request.
const TOOL_LIST_MAX_CHARS: usize = 70_000;

#[tokio::test]
async fn the_tool_list_stays_below_its_size_limit() {
    let mut client = connected().await;
    let listed = client.call(2, "tools/list", json!({})).await;
    let size = listed["result"]["tools"].to_string().chars().count();
    assert!(
        size <= TOOL_LIST_MAX_CHARS,
        "the tool list takes {size} characters"
    );
}

#[tokio::test]
async fn the_sizes_of_the_preview_add_up_to_the_size_of_the_tool_list() {
    let mut client = connected().await;
    let listed = client.call(2, "tools/list", json!({})).await;
    let tools = listed["result"]["tools"].as_array().unwrap();
    let sizes = codeskimr_mcp::tool_sizes_standard().unwrap();
    let sum: u64 = tools
        .iter()
        .map(|tool| sizes[tool["name"].as_str().unwrap()])
        .sum();
    let separators = u64::try_from(tools.len().saturating_sub(1) + 2).unwrap();
    assert_eq!(
        sum + separators,
        u64::try_from(listed["result"]["tools"].to_string().chars().count()).unwrap(),
        "the preview of the settings drifted from the tool list"
    );
}

#[tokio::test]
async fn the_schemas_of_the_tools_carry_no_dialect_format_or_lower_bound() {
    let mut client = connected().await;
    let listed = client.call(2, "tools/list", json!({})).await;
    let text = listed["result"]["tools"].to_string();
    for dropped in ["\"$schema\"", "\"format\"", "\"minimum\""] {
        assert!(!text.contains(dropped), "{dropped} is still in the list");
    }
}

#[tokio::test]
async fn a_writing_tool_that_the_settings_of_the_project_switch_off_is_not_listed() {
    let messages = Messages::load().unwrap();
    let server = McpServer::new(tools(), &messages, Principal::local_owner()).unwrap();
    let names = serve(server).await.tool_names(2).await;
    assert_eq!(names.len(), TOOL_NAMES.len() - 3);
    assert!(names.iter().all(|name| name != "edit_architecture"));
    assert!(names.iter().all(|name| name != "write_instruction"));
    assert!(names.iter().all(|name| name != "sync_explanations"));
    assert!(names.iter().any(|name| name == "rescan"));
}

#[tokio::test]
async fn the_writing_tools_are_listed_when_the_settings_allow_agents_to_write() {
    let mut client = connected().await;
    let names = client.tool_names(2).await;
    assert!(names.iter().any(|name| name == "edit_architecture"));
    assert!(names.iter().any(|name| name == "write_instruction"));
}

#[tokio::test]
async fn each_writing_tool_follows_its_own_setting() {
    let messages = Messages::load().unwrap();
    let service = common::instruction_service(&Arc::new(
        codeskimr_application::instructions::memory::MemoryInstructions::default(),
    ));
    service
        .set_agent_write(common::PROJECT, codeskimr_domain::AgentWrite::Proposal)
        .unwrap();
    let only_instructions = common::tools_architecture(
        common::FakeAnnotations::default(),
        service,
        common::architecture_service(codeskimr_domain::ArchitectureWrite::Off).0,
    );
    let server = McpServer::new(only_instructions, &messages, Principal::local_owner()).unwrap();
    let names = serve(server).await.tool_names(2).await;
    assert!(names.iter().any(|name| name == "write_instruction"));
    assert!(names.iter().all(|name| name != "edit_architecture"));
    let only_architecture = common::tools_architecture(
        common::FakeAnnotations::default(),
        common::instruction_service(&Arc::new(
            codeskimr_application::instructions::memory::MemoryInstructions::default(),
        )),
        common::architecture_service(codeskimr_domain::ArchitectureWrite::Full).0,
    );
    let server = McpServer::new(only_architecture, &messages, Principal::local_owner()).unwrap();
    let names = serve(server).await.tool_names(2).await;
    assert!(names.iter().any(|name| name == "edit_architecture"));
    assert!(names.iter().all(|name| name != "write_instruction"));
}

#[cfg(test)]
use codeskimr_application::ports::McpToolSettings;

#[cfg(test)]
async fn server_over(tools: codeskimr_mcp::Tools) -> Client {
    let messages = Messages::load().unwrap();
    serve(McpServer::new(tools, &messages, Principal::local_owner()).unwrap()).await
}

#[cfg(test)]
async fn call_tool(client: &mut Client, name: &str, arguments: Value) -> Value {
    let answer = client
        .call(
            9,
            "tools/call",
            json!({"name": name, "arguments": arguments}),
        )
        .await;
    answer["result"].clone()
}

#[tokio::test]
async fn a_tool_that_the_app_switches_off_is_neither_listed_nor_callable() {
    let switches =
        Arc::new(codeskimr_application::mcp_tools::memory::MemoryToolSwitches::default());
    switches.set_app_switch("find_usages", false).unwrap();
    let mut client = server_over(common::tools_switched(switches)).await;
    let names = client.tool_names(2).await;
    assert!(names.iter().all(|name| name != "find_usages"));
    assert!(names.iter().any(|name| name == "search_symbols"));
    let refused = call_tool(&mut client, "find_usages", json!({"symbol": "x"})).await;
    assert_eq!(refused["isError"], true);
}

#[tokio::test]
async fn a_tool_that_the_project_switches_off_is_not_callable_with_that_project() {
    let switches =
        Arc::new(codeskimr_application::mcp_tools::memory::MemoryToolSwitches::default());
    switches
        .set_project_switch(common::PROJECT, "find_usages", false)
        .unwrap();
    let mut client = server_over(common::tools_switched(switches)).await;
    let refused = call_tool(
        &mut client,
        "find_usages",
        json!({"symbol": "x", "project": common::PROJECT.get()}),
    )
    .await;
    assert_eq!(refused["isError"], true);
    let other = call_tool(
        &mut client,
        "find_usages",
        json!({"symbol": "x", "project": 2}),
    )
    .await;
    assert_ne!(
        other["structuredContent"]["code"],
        refused["structuredContent"]["code"]
    );
}

#[tokio::test]
async fn a_writing_tool_stays_off_without_a_switch_of_the_project_even_if_the_app_has_all_on() {
    let switches =
        Arc::new(codeskimr_application::mcp_tools::memory::MemoryToolSwitches::default());
    for tool in codeskimr_mcp::GROUPED_TOOLS {
        switches.set_app_switch(tool.name, true).unwrap();
    }
    let mut client = server_over(common::tools_switched(switches)).await;
    let names = client.tool_names(2).await;
    for writing in [
        "edit_architecture",
        "write_instruction",
        "sync_explanations",
        "submit_plan",
        "get_work_feedback",
    ] {
        assert!(
            names.iter().all(|name| name != writing),
            "{writing} is listed"
        );
        let refused = call_tool(&mut client, writing, json!({})).await;
        assert_eq!(refused["isError"], true);
    }
}

#[tokio::test]
async fn an_older_setting_that_a_person_switched_on_counts_as_the_switch_of_the_project() {
    let switches =
        Arc::new(codeskimr_application::mcp_tools::memory::MemoryToolSwitches::default());
    let mut client = server_over(common::tools_switched_writing(switches.clone())).await;
    let names = client.tool_names(2).await;
    assert!(names.iter().any(|name| name == "write_instruction"));
    assert!(names.iter().any(|name| name == "edit_architecture"));
    switches
        .set_project_switch(common::PROJECT, "write_instruction", false)
        .unwrap();
    let refused = call_tool(&mut client, "write_instruction", json!({})).await;
    assert_eq!(refused["isError"], true);
    let unknown = call_tool(&mut client, "no_such_tool", json!({})).await;
    assert_eq!(
        refused["structuredContent"]["code"],
        unknown["structuredContent"]["code"]
    );
}

#[tokio::test]
async fn the_app_still_closes_a_tool_whose_older_setting_is_on() {
    let switches =
        Arc::new(codeskimr_application::mcp_tools::memory::MemoryToolSwitches::default());
    switches.set_app_switch("edit_architecture", false).unwrap();
    let mut client = server_over(common::tools_switched_writing(switches)).await;
    let names = client.tool_names(2).await;
    assert!(names.iter().all(|name| name != "edit_architecture"));
    let refused = call_tool(&mut client, "edit_architecture", json!({})).await;
    assert_eq!(refused["isError"], true);
}

#[tokio::test]
async fn the_rules_of_the_project_cannot_be_switched_off() {
    let switches =
        Arc::new(codeskimr_application::mcp_tools::memory::MemoryToolSwitches::default());
    switches.set_app_switch("get_instructions", false).unwrap();
    switches
        .set_project_switch(common::PROJECT, "get_instructions", false)
        .unwrap();
    let mut client = server_over(common::tools_switched(switches)).await;
    assert!(
        client
            .tool_names(2)
            .await
            .iter()
            .any(|name| name == "get_instructions")
    );
}

#[tokio::test]
async fn switches_that_cannot_be_read_leave_only_the_rules_of_the_project() {
    let switches =
        Arc::new(codeskimr_application::mcp_tools::memory::MemoryToolSwitches::default());
    switches.make_unreadable();
    let mut client = server_over(common::tools_switched(switches)).await;
    assert_eq!(
        client.tool_names(2).await,
        vec!["get_instructions".to_owned()]
    );
}

#[tokio::test]
async fn a_server_without_a_project_never_offers_a_writing_tool() {
    let switches =
        Arc::new(codeskimr_application::mcp_tools::memory::MemoryToolSwitches::default());
    for tool in codeskimr_mcp::GROUPED_TOOLS {
        switches.set_app_switch(tool.name, true).unwrap();
    }
    for writing in [
        "edit_architecture",
        "write_instruction",
        "sync_explanations",
        "submit_plan",
        "get_work_feedback",
    ] {
        switches
            .set_project_switch(common::PROJECT, writing, true)
            .unwrap();
    }
    let mut client = server_over(common::tools_switched_unscoped(switches)).await;
    let names = client.tool_names(2).await;
    for writing in [
        "edit_architecture",
        "write_instruction",
        "sync_explanations",
        "submit_plan",
        "get_work_feedback",
    ] {
        assert!(
            names.iter().all(|name| name != writing),
            "{writing} is listed"
        );
        let refused = call_tool(
            &mut client,
            writing,
            json!({"project": common::PROJECT.get()}),
        )
        .await;
        assert_eq!(refused["isError"], true);
    }
}

#[tokio::test]
async fn unreadable_switches_refuse_a_call_like_an_unknown_tool_but_not_the_rules() {
    let switches =
        Arc::new(codeskimr_application::mcp_tools::memory::MemoryToolSwitches::default());
    switches.make_unreadable();
    let mut client = server_over(common::tools_switched(switches)).await;
    let refused = call_tool(
        &mut client,
        "find_usages",
        json!({"symbol": "x", "project": common::PROJECT.get()}),
    )
    .await;
    let unknown = call_tool(&mut client, "no_such_tool", json!({})).await;
    assert_eq!(refused["isError"], true);
    assert_eq!(
        refused["structuredContent"]["code"],
        unknown["structuredContent"]["code"]
    );
    let rules = call_tool(&mut client, "get_instructions", json!({})).await;
    assert_ne!(
        rules["structuredContent"]["code"],
        unknown["structuredContent"]["code"]
    );
}

#[tokio::test]
async fn a_project_that_switches_a_writing_tool_on_lists_it_when_the_older_setting_allows() {
    let switches =
        Arc::new(codeskimr_application::mcp_tools::memory::MemoryToolSwitches::default());
    switches
        .set_project_switch(common::PROJECT, "write_instruction", true)
        .unwrap();
    let mut client = server_over(common::tools_switched_writing(switches)).await;
    let names = client.tool_names(2).await;
    assert!(names.iter().any(|name| name == "write_instruction"));
}

#[tokio::test]
async fn the_tool_for_stack_traces_can_be_switched_off_by_the_app_and_by_a_project() {
    const TRACE: &str = "System.Exception: boom\n   at Demo.Nowhere.Missing()\n";
    let switches =
        Arc::new(codeskimr_application::mcp_tools::memory::MemoryToolSwitches::default());
    let with_project = json!({"text": TRACE, "project": common::PROJECT.get()});
    let mut client = server_over(common::tools_switched(switches.clone())).await;
    assert!(
        client
            .tool_names(2)
            .await
            .contains(&"trace_to_code".to_owned())
    );
    let worked = call_tool(&mut client, "trace_to_code", with_project.clone()).await;
    assert_ne!(worked["isError"], true);
    switches.set_app_switch("trace_to_code", false).unwrap();
    let mut off = server_over(common::tools_switched(switches.clone())).await;
    assert!(
        !off.tool_names(2)
            .await
            .contains(&"trace_to_code".to_owned())
    );
    let refused = call_tool(&mut off, "trace_to_code", with_project.clone()).await;
    assert_eq!(refused["isError"], true);
    switches.set_app_switch("trace_to_code", true).unwrap();
    switches
        .set_project_switch(common::PROJECT, "trace_to_code", false)
        .unwrap();
    let mut project = server_over(common::tools_switched(switches)).await;
    let refused = call_tool(&mut project, "trace_to_code", with_project).await;
    assert_eq!(refused["isError"], true);
}

#[tokio::test]
async fn the_tools_for_work_in_progress_need_the_switch_of_the_group_and_the_right_to_annotate() {
    let switches = common::writing_switched_on();
    for tool in ["submit_plan", "get_work_feedback"] {
        switches
            .set_project_switch(common::PROJECT, tool, true)
            .unwrap();
    }
    let messages = Messages::load().unwrap();
    let owner = McpServer::new(
        common::tools_switched(switches.clone()),
        &messages,
        Principal::local_owner(),
    )
    .unwrap();
    let names = serve(owner).await.tool_names(2).await;
    assert!(names.iter().any(|name| name == "submit_plan"));
    assert!(names.iter().any(|name| name == "get_work_feedback"));
    let reader = Principal::limited(PermissionSet::none().with(Permission::Read));
    let server = McpServer::new(common::tools_switched(switches), &messages, reader).unwrap();
    let names = serve(server).await.tool_names(2).await;
    assert!(names.iter().all(|name| name != "submit_plan"));
    assert!(names.iter().all(|name| name != "get_work_feedback"));
}

/// The size of the list with every tool, also those of the groups that are off by default, in
/// characters (ADR 0317): the list that a client reads stays under `TOOL_LIST_MAX_CHARS`, the
/// full list has its own guard, so that a group that is off by default cannot grow the list of
/// the default selection.
const FULL_TOOL_LIST_MAX_CHARS: u64 = 75_000;

#[test]
fn the_list_with_every_tool_stays_below_its_own_size_limit() {
    let sizes = codeskimr_mcp::tool_sizes_standard().unwrap();
    let total: u64 = sizes.values().sum();
    assert!(
        total <= FULL_TOOL_LIST_MAX_CHARS,
        "the full tool list takes {total} characters"
    );
}
