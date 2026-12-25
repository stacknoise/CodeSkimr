//! The HTTP guard of the running app (blueprint S-04) and the canary check of its event stream
//! (S-02): token per call, `Host` and `Origin`, CORS, response headers and the WebSocket.

use std::io::{ErrorKind, Read, Write};
use std::net::TcpStream;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;

use serde_json::{Value, json};

use crate::consts::URL_SCHEME;
use crate::security_tests::{CREDENTIAL_CANARY, assert_answers_clean, command, folders, run};

const EVENTS: &str = "/api/v1/events";
const COMMANDS: &str = "/api/v1/commands";
const FOREIGN: &str = "evil.example";
/// A project id that no test registers.
const UNKNOWN_PROJECT: u64 = 9_999;
/// How long a stream may be silent before the listener looks at its stop flag.
const QUIET: Duration = Duration::from_millis(300);
/// The time events need to reach a listener after the last command answered.
const AFTER_TRAFFIC: Duration = Duration::from_millis(800);
/// How long a request may take on a loaded machine; the server closes the connection sooner.
const PATIENCE: Duration = Duration::from_secs(60);

/// Opens a connection and sends one raw request: `headers` follow the request line.
fn connect(url: &str, request: &str, headers: &[String], body: &str) -> TcpStream {
    let address = url.trim_start_matches(URL_SCHEME);
    let mut lines = vec![request.to_owned()];
    if !headers.iter().any(|line| line.starts_with("Host:")) {
        lines.push(format!("Host: {address}"));
    }
    lines.extend(headers.iter().cloned());
    lines.push(format!("Content-Length: {}", body.len()));
    let text = format!("{}\r\n\r\n{body}", lines.join("\r\n"));
    let mut stream = TcpStream::connect(address).unwrap();
    stream.write_all(text.as_bytes()).unwrap();
    stream
}

/// One raw request; the answer is read to the end of the connection.
fn raw(url: &str, request: &str, headers: &[String], body: &str) -> String {
    let mut stream = connect(url, request, headers, body);
    stream.set_read_timeout(Some(PATIENCE)).unwrap();
    let mut bytes = Vec::new();
    let _ = stream.read_to_end(&mut bytes);
    String::from_utf8_lossy(&bytes).into_owned()
}

/// Everything a connection sends until `stop` is set and it has been quiet for a moment.
fn listen(mut stream: TcpStream, stop: &AtomicBool) -> String {
    stream.set_read_timeout(Some(QUIET)).unwrap();
    let mut bytes = Vec::new();
    let mut chunk = [0_u8; 4096];
    loop {
        match stream.read(&mut chunk) {
            Ok(0) => break,
            Ok(count) => bytes.extend_from_slice(&chunk[..count]),
            Err(error) if matches!(error.kind(), ErrorKind::WouldBlock | ErrorKind::TimedOut) => {
                if stop.load(Ordering::SeqCst) {
                    break;
                }
            }
            Err(_) => break,
        }
    }
    String::from_utf8_lossy(&bytes).into_owned()
}

/// Reads from the connection until the text holds `needle`, the connection ends or `PATIENCE`
/// passes without a byte.
fn read_until(stream: &mut TcpStream, needle: &str) -> String {
    stream.set_read_timeout(Some(PATIENCE)).unwrap();
    let mut bytes = Vec::new();
    let mut chunk = [0_u8; 4096];
    while !String::from_utf8_lossy(&bytes).contains(needle) {
        match stream.read(&mut chunk) {
            Ok(0) | Err(_) => break,
            Ok(count) => bytes.extend_from_slice(&chunk[..count]),
        }
    }
    String::from_utf8_lossy(&bytes).into_owned()
}

pub(crate) fn status(answer: &str) -> u16 {
    answer.split_whitespace().nth(1).unwrap().parse().unwrap()
}

pub(crate) fn command_request(url: &str, id: &str, headers: &[String], body: &Value) -> String {
    let mut all = vec![
        "Content-Type: application/json".to_owned(),
        "Connection: close".to_owned(),
    ];
    all.extend_from_slice(headers);
    raw(
        url,
        &format!("POST {COMMANDS}/{id} HTTP/1.1"),
        &all,
        &body.to_string(),
    )
}

pub(crate) fn bearer(token: &str) -> String {
    format!("Authorization: Bearer {token}")
}

/// Source text needs the token although it only reads (ADR 0032).
fn source_needs_token(url: &str, headers: &[String], wrong: Option<&str>) {
    let input = json!({ "project": 1, "symbol": 1 });
    let review = json!({ "project": 1, "review": 1, "path": "a.txt" });
    for (id, input) in [
        ("explorer.source", &input),
        ("usages.code", &input),
        ("review.code_diff", &review),
    ] {
        let answer = command_request(url, id, headers, input);
        assert_eq!(status(&answer), 401, "{id}, token {wrong:?}");
    }
}

/// Calls that change something or serve source are refused one by one without the right token.
fn token_per_call(url: &str, token: &str, source: &str) {
    let body = json!({ "source": source });
    for wrong in [None, Some("csk_wrong"), Some("")] {
        let headers: Vec<String> = wrong.map(bearer).into_iter().collect();
        let answer = command_request(url, "projects.add", &headers, &body);
        assert_eq!(status(&answer), 401, "token {wrong:?}");
        assert!(answer.contains("API-401"));
        source_needs_token(url, &headers, wrong);
    }
    let rpc = json!({"jsonrpc": "2.0", "id": 1, "method": "tools/list", "params": {}}).to_string();
    for wrong in [None, Some("csk_wrong")] {
        let mut headers = vec![
            "Content-Type: application/json".to_owned(),
            "Connection: close".to_owned(),
        ];
        headers.extend(wrong.map(bearer));
        let answer = raw(url, "POST /mcp HTTP/1.1", &headers, &rpc);
        assert_eq!(status(&answer), 401, "mcp token {wrong:?}");
    }
    // The controls: the right token passes, on REST and on MCP.
    assert_eq!(
        status(&command_request(
            url,
            "projects.add",
            &[bearer(token)],
            &body
        )),
        200
    );
    let headers = [
        "Content-Type: application/json".to_owned(),
        "Connection: close".to_owned(),
        "Accept: application/json, text/event-stream".to_owned(),
        bearer(token),
    ];
    assert_eq!(status(&raw(url, "POST /mcp HTTP/1.1", &headers, &rpc)), 200);
}

/// Storing and deleting credentials needs the token, and a body that does not parse never echoes
/// the secret in it.
fn credentials_need_the_token(url: &str, token: &str) -> Vec<String> {
    let stored = json!({ "id": "work", "user": "anton", "secret": CREDENTIAL_CANARY });
    let bad_body = json!({ "id": "work", "user": "anton", "secret": [CREDENTIAL_CANARY] });
    let delete = json!({ "id": "work" });
    let login = json!({ "id": "work", "provider": "github", "client_id": "app" });
    for wrong in [None, Some("csk_wrong"), Some("")] {
        let headers: Vec<String> = wrong.map(bearer).into_iter().collect();
        for (id, body) in [
            ("credentials.set", &stored),
            ("credentials.delete", &delete),
            ("credentials.login_start", &login),
            ("credentials.login_list", &json!(null)),
            ("credentials.login_cancel", &delete),
        ] {
            let answer = command_request(url, id, &headers, body);
            assert_eq!(status(&answer), 401, "{id}, token {wrong:?}");
            assert!(answer.contains("API-401"), "{id}");
        }
    }
    let right = [bearer(token)];
    let bad = command_request(url, "credentials.set", &right, &bad_body);
    assert_eq!(status(&bad), 400);
    assert!(bad.contains("API-101"));
    // The controls: the right token stores and deletes.
    let set = command_request(url, "credentials.set", &right, &stored);
    let gone = command_request(url, "credentials.delete", &right, &delete);
    assert_eq!(status(&set), 200);
    assert_eq!(status(&gone), 200);
    vec![bad, set, gone]
}

/// The log holds paths and names and the convention check reads the code of a project, so both
/// need the token like reading source text (ADR 0115, ADR 0116).
fn the_log_needs_the_token(url: &str, token: &str) {
    for wrong in [None, Some("csk_wrong"), Some("")] {
        let headers: Vec<String> = wrong.map(bearer).into_iter().collect();
        for id in [
            "log.status",
            "log.tail",
            "log.set_level",
            "log.clear",
            "conventions.baseline",
            "conventions.check",
            "conventions.findings",
            "conventions.preview",
            "conventions.set",
            "ui_settings.set_value",
        ] {
            let answer = command_request(url, id, &headers, &json!({ "lines": 1 }));
            assert_eq!(status(&answer), 401, "{id}, token {wrong:?}");
            assert!(answer.contains("API-401"), "{id}");
        }
    }
    assert_guarded(url, token, "conventions.baseline", &json!({ "project": 1 }));
    let right = [bearer(token)];
    let answer = command_request(url, "log.status", &right, &json!(null));
    assert_eq!(status(&answer), 200);
}

/// The MCP log names symbols and parameters, and the switch decides who may use the tools: every
/// command but the plain state (`mcp_log.settings`, a `read` like the status bar) needs the token,
/// and those that change something an own host and origin (ADR 0131).
fn the_mcp_log_needs_the_token_and_the_origin(url: &str, token: &str) {
    for wrong in [None, Some("csk_wrong"), Some("")] {
        let headers: Vec<String> = wrong.map(bearer).into_iter().collect();
        for id in [
            "mcp_log.list",
            "mcp_log.export",
            "mcp_log.clear",
            "mcp_log.settings_set",
        ] {
            let answer = command_request(url, id, &headers, &json!({}));
            assert_eq!(status(&answer), 401, "{id}, token {wrong:?}");
            assert!(answer.contains("API-401"), "{id}");
        }
    }
    assert_guarded(url, token, "mcp_log.clear", &json!(null));
    assert_guarded(
        url,
        token,
        "mcp_log.settings_set",
        &json!({ "enabled": false }),
    );
    let right = [bearer(token)];
    let answer = command_request(url, "mcp_log.settings", &right, &json!(null));
    assert_eq!(status(&answer), 200);
    assert!(answer.contains("\"enabled\":true"), "{answer}");
}

/// A foreign `Host` or `Origin` is refused with `API-402`, whatever the token.
fn host_and_origin(url: &str, token: &str, source: &str) {
    let address = url.trim_start_matches(URL_SCHEME);
    let body = json!({ "source": source });
    let refused = |headers: Vec<String>, what: &str| {
        let answer = command_request(url, "projects.add", &headers, &body);
        assert!(answer.contains("API-402"), "{what}");
        assert_eq!(status(&answer), 403, "{what}");
    };
    refused(
        vec![bearer(token), format!("Host: {FOREIGN}")],
        "foreign host",
    );
    refused(
        vec![bearer(token), format!("Origin: http://{FOREIGN}")],
        "foreign origin",
    );
    refused(
        vec![bearer(token), "Origin: null".to_owned()],
        "null origin",
    );
    // A foreign host with the right origin, and the other way round, is as bad.
    let own = format!("Origin: http://{address}");
    refused(
        vec![bearer(token), own.clone(), format!("Host: {FOREIGN}")],
        "host only",
    );
    // The control: the same request with our own origin passes.
    assert_eq!(
        status(&command_request(
            url,
            "projects.add",
            &[bearer(token), own],
            &body
        )),
        200
    );
}

/// A call that changes something needs the token and an own host and origin: a missing, wrong or
/// empty token is 401, a foreign host or origin 403.
fn assert_guarded(url: &str, token: &str, command: &str, body: &Value) {
    for wrong in [None, Some("csk_wrong"), Some("")] {
        let headers: Vec<String> = wrong.map(bearer).into_iter().collect();
        let answer = command_request(url, command, &headers, body);
        assert_eq!(status(&answer), 401, "token {wrong:?}");
        assert!(answer.contains("API-401"));
    }
    for (headers, what) in [
        (
            vec![bearer(token), format!("Host: {FOREIGN}")],
            "foreign host",
        ),
        (
            vec![bearer(token), format!("Origin: http://{FOREIGN}")],
            "foreign origin",
        ),
        (
            vec![bearer(token), "Origin: null".to_owned()],
            "null origin",
        ),
    ] {
        let answer = command_request(url, command, &headers, body);
        assert_eq!(status(&answer), 403, "{what}");
        assert!(answer.contains("API-402"), "{what}");
    }
}

/// Removing a project is destructive: like `projects.add` it needs the token and an own host and
/// origin. The controls use an unknown project, so nothing of the suite is lost.
fn removal_needs_the_token_and_the_origin(url: &str, token: &str) {
    let address = url.trim_start_matches(URL_SCHEME);
    let body = json!({ "project": UNKNOWN_PROJECT });
    assert_guarded(url, token, "projects.remove", &body);
    // The controls: with the token and our own origin the call gets to the command, which does
    // not know the project.
    for headers in [
        vec![bearer(token)],
        vec![bearer(token), format!("Origin: http://{address}")],
    ] {
        let answer = command_request(url, "projects.remove", &headers, &body);
        assert!(answer.contains("PRJ-201"), "{answer}");
    }
}

/// Stopping a job and clearing the list change something: they need the token and an own host and
/// origin. The control asks for jobs that do not exist, with numbers no row can have, and for an
/// id that is none (ADR 0123).
fn stopping_a_job_needs_the_token_and_the_origin(url: &str, token: &str) {
    let address = url.trim_start_matches(URL_SCHEME);
    assert_guarded(url, token, "jobs.clear", &json!(null));
    for job in ["r9999", "s9999", "r18446744073709551615", "x1"] {
        let body = json!({ "job": job });
        assert_guarded(url, token, "jobs.cancel", &body);
        for headers in [
            vec![bearer(token)],
            vec![bearer(token), format!("Origin: http://{address}")],
        ] {
            let answer = command_request(url, "jobs.cancel", &headers, &body);
            assert!(answer.contains("JOB-101"), "{answer}");
        }
    }
}

/// The folder dialog opens a window on the machine of the app, so a foreign page must not be able
/// to open it: the guard refuses it like a removal. No control opens the dialog; the question
/// whether one exists is a read and is answered.
fn the_folder_dialog_needs_the_token_and_the_origin(url: &str, token: &str) {
    assert_guarded(url, token, "projects.pick_folder", &Value::Null);
    let answer = command_request(
        url,
        "projects.folder_dialog",
        &[bearer(token)],
        &Value::Null,
    );
    assert!(answer.contains("available"), "{answer}");
}

/// An answer sends the security headers and allows no cross-site read.
fn assert_safe_headers(answer: &str) {
    let lower = answer.to_ascii_lowercase();
    assert!(!lower.contains("access-control-allow-origin"));
    assert!(lower.contains("content-security-policy:"));
    assert!(lower.contains("frame-ancestors 'none'"));
    assert!(lower.contains("x-content-type-options: nosniff"));
    assert!(lower.contains("cache-control:"));
}

/// No answer allows a cross-site read, and a preflight from a foreign site is refused.
fn cors_and_headers(url: &str, token: &str) -> Vec<String> {
    let preflight = raw(
        url,
        &format!("OPTIONS {COMMANDS}/projects.add HTTP/1.1"),
        &[
            format!("Origin: http://{FOREIGN}"),
            "Access-Control-Request-Method: POST".to_owned(),
            "Connection: close".to_owned(),
        ],
        "",
    );
    let normal = raw(
        url,
        &format!("GET {COMMANDS} HTTP/1.1"),
        &[bearer(token), "Connection: close".to_owned()],
        "",
    );
    let foreign = raw(
        url,
        &format!("GET {COMMANDS} HTTP/1.1"),
        &[
            bearer(token),
            format!("Origin: http://{FOREIGN}"),
            "Connection: close".to_owned(),
        ],
        "",
    );
    let answers = vec![preflight, normal, foreign];
    for answer in &answers {
        assert_safe_headers(answer);
    }
    assert!(answers[0].contains("API-402"));
    assert_eq!(status(&answers[1]), 200);
    assert!(answers[2].contains("API-402"));
    answers
}

fn upgrade_headers(origin: String) -> Vec<String> {
    vec![
        "Connection: Upgrade".to_owned(),
        "Upgrade: websocket".to_owned(),
        "Sec-WebSocket-Version: 13".to_owned(),
        "Sec-WebSocket-Key: dGhlIHNhbXBsZSBub25jZQ==".to_owned(),
        origin,
    ]
}

fn upgrade(url: &str, origin: String) -> TcpStream {
    connect(
        url,
        &format!("GET {EVENTS} HTTP/1.1"),
        &upgrade_headers(origin),
        "",
    )
}

/// The event stream refuses a foreign origin; for our own it streams, and nothing it sends is a
/// secret.
fn event_stream(url: &str, token: &str, source: &str) -> (String, String) {
    let address = url.trim_start_matches(URL_SCHEME);
    let foreign = read_until(
        &mut upgrade(url, format!("Origin: http://{FOREIGN}")),
        "API-402",
    );
    assert!(foreign.contains("API-402"));
    assert!(!foreign.contains("101 Switching"));
    // Listen on one connection while the traffic runs on others.
    let stop = Arc::new(AtomicBool::new(false));
    let mut stream = upgrade(url, format!("Origin: http://{address}"));
    // The server subscribes before it answers the handshake, so nothing is missed after this.
    let head = read_until(&mut stream, "\r\n\r\n");
    let flag = Arc::clone(&stop);
    let listener = std::thread::spawn(move || listen(stream, &flag));
    let secret = format!("https://user:{CREDENTIAL_CANARY}@127.0.0.1:9/r.git");
    let _ = command(
        url,
        Some(token),
        "projects.add",
        &json!({ "source": secret }),
    );
    let _ = command(
        url,
        Some(token),
        "projects.add",
        &json!({ "source": source }),
    );
    std::thread::sleep(AFTER_TRAFFIC);
    stop.store(true, Ordering::SeqCst);
    (foreign, head + &listener.join().unwrap())
}

/// Changing an annotation or an alert needs the token; reading them does not (ADR 0068).
fn annotations_need_the_token_to_change(url: &str, token: &str) {
    let changes = [
        ("annotations.add_note", json!({ "project": 1, "text": "x" })),
        ("annotations.delete", json!({ "project": 1, "id": 1 })),
        ("alerts.dismiss", json!({ "project": 1, "alert": 1 })),
        (
            "alerts.dismiss_all",
            json!({ "project": 1, "confirm": true }),
        ),
    ];
    let reads = [
        ("annotations.list", json!({ "project": 1 })),
        ("annotations.summary", json!({ "project": 1 })),
        ("alerts.list", json!({ "project": 1 })),
    ];
    for wrong in [None, Some("csk_wrong")] {
        let headers: Vec<String> = wrong.map(bearer).into_iter().collect();
        for (id, body) in &changes {
            let answer = command_request(url, id, &headers, body);
            assert_eq!(status(&answer), 401, "{id}, token {wrong:?}");
            assert!(answer.contains("API-401"), "{id}");
        }
        for (id, body) in &reads {
            let answer = command_request(url, id, &headers, body);
            assert_ne!(status(&answer), 401, "{id} needs no token");
        }
    }
    // The control: with the token the call gets past the guard and fails for its own reason.
    let right = [bearer(token)];
    for (id, body) in &changes {
        let answer = command_request(url, id, &right, body);
        assert_ne!(status(&answer), 401, "{id} with the token");
    }
}

#[test]
fn changing_annotations_and_alerts_over_http_needs_the_token() {
    let folders = folders();
    let outcome = run(&folders, |url, token| {
        annotations_need_the_token_to_change(url, token);
        Vec::new()
    });
    assert_eq!(outcome.answers.len(), 0);
}

#[test]
fn bad_tokens_hosts_and_origins_are_refused_and_the_event_stream_leaks_nothing() {
    let folders = folders();
    let source = folders.project.display().to_string();
    let outcome = run(&folders, move |url, token| {
        token_per_call(url, token, &source);
        host_and_origin(url, token, &source);
        removal_needs_the_token_and_the_origin(url, token);
        stopping_a_job_needs_the_token_and_the_origin(url, token);
        the_folder_dialog_needs_the_token_and_the_origin(url, token);
        the_log_needs_the_token(url, token);
        the_mcp_log_needs_the_token_and_the_origin(url, token);
        let mut answers = credentials_need_the_token(url, token);
        answers.extend(cors_and_headers(url, token));
        let (foreign, stream) = event_stream(url, token, &source);
        answers.push(foreign);
        answers.push(stream);
        answers
    });
    let stream = outcome.answers.last().unwrap();
    // The control: the handshake succeeded and events came after it.
    assert!(stream.contains("101 Switching"));
    let body = stream.split_once("\r\n\r\n").map_or("", |parts| parts.1);
    assert!(!body.is_empty(), "no event arrived");
    assert_answers_clean(
        &outcome.answers,
        &[CREDENTIAL_CANARY, outcome.token.as_str()],
    );
}
