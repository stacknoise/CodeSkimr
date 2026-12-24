//! The providers against a stub server on the loopback address: what is sent, what comes back,
//! and the refusals.

use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};
use std::sync::{Arc, mpsc};
use std::thread;

use codeskimr_application::config::{AiProvider, Config, ExplainAi};
use codeskimr_application::error::CodedError;
use codeskimr_application::ports::{
    AiExplainer, AiOutput, AiRequest, AiSubject, AnswerLanguage, AuthError, Credential,
    CredentialStore, DetailLevel, LockedSecret,
};
use codeskimr_codes::{Coded, ErrorCode};
use codeskimr_domain::CredentialId;
use codeskimr_explain_ai::AiProviders;

type TestResult<T = ()> = Result<T, Box<dyn std::error::Error>>;

struct Bytes(Vec<u8>);

impl LockedSecret for Bytes {
    fn bytes(&self) -> &[u8] {
        &self.0
    }
}

/// A store with one key, or none.
struct Store(Option<&'static str>);

impl CredentialStore for Store {
    fn with_credential<T>(
        &self,
        _id: &CredentialId,
        action: impl FnOnce(&Credential) -> Result<T, AuthError>,
    ) -> Result<T, AuthError> {
        let key = self.0.ok_or(AuthError::NotFound)?;
        let packed = format!("key\0{key}").into_bytes();
        action(&Credential::from_packed(Box::new(Bytes(packed)))?)
    }

    fn exists(&self, _id: &CredentialId) -> Result<bool, AuthError> {
        Ok(self.0.is_some())
    }

    fn store(&self, _id: &CredentialId, _credential: &Credential) -> Result<(), AuthError> {
        Ok(())
    }

    fn delete(&self, _id: &CredentialId) -> Result<(), AuthError> {
        Ok(())
    }
}

/// Serves one answer and hands back the request it got.
fn stub(status: u16, body: &'static str) -> TestResult<(String, mpsc::Receiver<String>)> {
    stub_with(status, body, None)
}

/// Answers with a redirect to `location`.
fn stub_with_location(
    location: &str,
    body: &'static str,
) -> TestResult<(String, mpsc::Receiver<String>)> {
    stub_with(302, body, Some(location.to_owned()))
}

fn stub_with(
    status: u16,
    body: &'static str,
    location: Option<String>,
) -> TestResult<(String, mpsc::Receiver<String>)> {
    spawn_stub(move |listener, sender| {
        if let Ok(seen) = serve(&listener, (status, body), location.as_deref()) {
            sender.send(seen).ok();
        }
    })
}

/// Runs `serve` in a thread on a listener of the loopback address and returns the address and the
/// channel that carries what the stub saw.
fn spawn_stub(
    serve: impl FnOnce(TcpListener, mpsc::Sender<String>) + Send + 'static,
) -> TestResult<(String, mpsc::Receiver<String>)> {
    let listener = TcpListener::bind("127.0.0.1:0")?;
    let address = format!("http://{}", listener.local_addr()?);
    let (sender, receiver) = mpsc::channel();
    thread::spawn(move || serve(listener, sender));
    Ok((address, receiver))
}

/// Reads one request up to the end of its body and answers it.
fn serve(
    listener: &TcpListener,
    (status, body): (u16, &str),
    location: Option<&str>,
) -> TestResult<String> {
    let (mut stream, _) = listener.accept()?;
    let seen = read_request(&mut stream)?;
    let moved = location
        .map(|to| format!("location: {to}\r\n"))
        .unwrap_or_default();
    let reply = format!(
        "HTTP/1.1 {status} X\r\n{moved}content-type: application/json\r\ncontent-length: {}\r\nconnection: close\r\n\r\n{body}",
        body.len()
    );
    stream.write_all(reply.as_bytes())?;
    Ok(seen)
}

/// Reads one request up to the end of its body.
fn read_request(stream: &mut TcpStream) -> TestResult<String> {
    let mut seen = Vec::new();
    let mut chunk = [0_u8; 4096];
    while !complete(&String::from_utf8_lossy(&seen)) {
        let read = stream.read(&mut chunk)?;
        seen.extend_from_slice(chunk.get(..read).unwrap_or_default());
    }
    Ok(String::from_utf8_lossy(&seen).to_string())
}

/// Whether the text holds a whole request: the head and as many body bytes as it announces.
fn complete(text: &str) -> bool {
    let Some((head, rest)) = text.split_once("\r\n\r\n") else {
        return false;
    };
    let length = head
        .to_lowercase()
        .lines()
        .find_map(|line| {
            line.strip_prefix("content-length: ")?
                .trim()
                .parse::<usize>()
                .ok()
        })
        .unwrap_or(0);
    rest.len() >= length
}

/// Serves one answer in parts: each part after the pause (in milliseconds) that goes with it. The
/// connection is closed after the last part, unless `hold` keeps it open a while longer.
fn stub_events(
    parts: Vec<(u64, String)>,
    hold: u64,
) -> TestResult<(String, mpsc::Receiver<String>)> {
    stub_events_paced(parts, hold, None)
}

/// Like `stub_events`; with `shown`, the stub sends the next part only after the reader has
/// shown the one before, so that no two parts arrive in one read, however slow the machine is.
fn stub_events_paced(
    parts: Vec<(u64, String)>,
    hold: u64,
    shown: Option<mpsc::Receiver<()>>,
) -> TestResult<(String, mpsc::Receiver<String>)> {
    spawn_stub(move |listener, sender| {
        if let Ok((mut stream, _)) = listener.accept() {
            let Ok(seen) = read_request(&mut stream) else {
                return;
            };
            sender.send(seen).ok();
            let head =
                "HTTP/1.1 200 X\r\ncontent-type: text/event-stream\r\nconnection: close\r\n\r\n";
            stream.write_all(head.as_bytes()).ok();
            for (pause, part) in parts {
                thread::sleep(std::time::Duration::from_millis(pause));
                if stream.write_all(part.as_bytes()).is_err() || stream.flush().is_err() {
                    return;
                }
                if let Some(shown) = &shown {
                    shown.recv_timeout(ACKNOWLEDGE_WAIT).ok();
                }
            }
            thread::sleep(std::time::Duration::from_millis(hold));
        }
    })
}

/// How long a paced stub waits for the reader to show a part (a part that shows nothing, as the
/// last one, lets it run into this wait, so it is short).
const ACKNOWLEDGE_WAIT: std::time::Duration = std::time::Duration::from_millis(300);

/// One event of a local model with `text` in it.
fn piece(text: &str, finish: Option<&str>) -> (u64, String) {
    let finish = finish.map_or_else(|| "null".to_owned(), |reason| format!("\"{reason}\""));
    (
        20,
        format!(
            "data: {{\"model\":\"l-1\",\"choices\":[{{\"delta\":{{\"content\":\"{text}\"}},\"finish_reason\":{finish}}}]}}\n\n"
        ),
    )
}

/// One event of Anthropic.
fn event(json: &str) -> (u64, String) {
    (20, format!("event: x\ndata: {json}\n\n"))
}

/// What `on_text` was given.
fn shown_while_asking(
    providers: &AiProviders<Store>,
    settings: &ExplainAi,
) -> (
    Result<codeskimr_application::ports::AiAnswer, CodedError>,
    Vec<String>,
) {
    shown_while_acknowledging(providers, settings, None)
}

/// Like `shown_while_asking`; every text that is shown is announced on `announce`.
fn shown_while_acknowledging(
    providers: &AiProviders<Store>,
    settings: &ExplainAi,
    announce: Option<&mpsc::Sender<()>>,
) -> (
    Result<codeskimr_application::ports::AiAnswer, CodedError>,
    Vec<String>,
) {
    let mut shown = Vec::new();
    let answer = providers.explain_in_parts(settings, &request(), &mut |text| {
        shown.push(text.to_owned());
        if let Some(announce) = announce {
            announce.send(()).ok();
        }
    });
    (answer, shown)
}

fn settings(provider: AiProvider, endpoint: &str) -> TestResult<ExplainAi> {
    let mut ai = Config::defaults()?.explain.ai;
    ai.enabled = true;
    ai.provider = provider;
    endpoint.clone_into(&mut ai.local_endpoint);
    Ok(ai)
}

fn request() -> AiRequest<'static> {
    AiRequest {
        language: "csharp",
        code: "int Twice(int x) => x * 2;",
        output: AiOutput::Explanation,
        subject: AiSubject::Body,
        level: DetailLevel::Simple,
        answer_language: AnswerLanguage::En,
        review: None,
    }
}

fn code(result: Result<impl std::fmt::Debug, CodedError>) -> TestResult<ErrorCode> {
    Ok(result.err().ok_or("expected a refusal")?.code())
}

const ANTHROPIC_ANSWER: &str =
    r#"{"model":"m-1","content":[{"type":"text","text":"It doubles x."}]}"#;
const LOCAL_ANSWER: &str =
    r#"{"model":"l-1","choices":[{"message":{"role":"assistant","content":"It doubles x."}}]}"#;

fn providers(key: Option<&'static str>) -> AiProviders<Store> {
    AiProviders::new(Arc::new(Store(key)))
}

#[test]
fn anthropic_gets_the_key_and_only_the_code() -> TestResult {
    let (host, seen) = stub(200, ANTHROPIC_ANSWER)?;
    let providers = providers(Some("sk-test-123")).with_anthropic_host(&host);
    let answer = providers.explain(&settings(AiProvider::Anthropic, "")?, &request())?;
    assert_eq!(
        (answer.text.as_str(), answer.model.as_str()),
        ("It doubles x.", "m-1")
    );
    let sent = seen.recv()?;
    assert!(sent.starts_with("POST /v1/messages "));
    assert!(sent.to_lowercase().contains("x-api-key: sk-test-123"));
    assert!(sent.contains("int Twice(int x) => x * 2;"));
    assert!(sent.contains("csharp"));
    Ok(())
}

#[test]
fn anthropic_without_a_stored_key_is_not_set_up() -> TestResult {
    let result = providers(None).explain(&settings(AiProvider::Anthropic, "")?, &request());
    assert_eq!(code(result)?, ErrorCode::AiProviderNotSetUp);
    Ok(())
}

#[test]
fn no_provider_sends_nothing() -> TestResult {
    let result = providers(Some("k")).explain(&settings(AiProvider::None, "")?, &request());
    assert_eq!(code(result)?, ErrorCode::AiProviderNotSetUp);
    Ok(())
}

#[test]
fn a_wrong_key_is_a_refusal_and_a_busy_server_is_retryable() -> TestResult {
    let (host, _seen) = stub(401, "{}")?;
    let result = providers(Some("bad"))
        .with_anthropic_host(&host)
        .explain(&settings(AiProvider::Anthropic, "")?, &request());
    assert_eq!(code(result)?, ErrorCode::AiProviderRefused);
    let (host, _seen) = stub(529, "{}")?;
    let result = providers(Some("k"))
        .with_anthropic_host(&host)
        .explain(&settings(AiProvider::Anthropic, "")?, &request());
    assert_eq!(code(result)?, ErrorCode::AiProviderUnreachable);
    Ok(())
}

#[test]
fn an_answer_without_text_is_a_refusal() -> TestResult {
    let (host, _seen) = stub(200, r#"{"content":[]}"#)?;
    let result = providers(Some("k"))
        .with_anthropic_host(&host)
        .explain(&settings(AiProvider::Anthropic, "")?, &request());
    assert_eq!(code(result)?, ErrorCode::AiProviderRefused);
    Ok(())
}

#[test]
fn the_local_model_is_asked_without_a_key() -> TestResult {
    let (host, seen) = stub(200, LOCAL_ANSWER)?;
    let answer = providers(None).explain(&settings(AiProvider::Local, &host)?, &request())?;
    assert_eq!(answer.text, "It doubles x.");
    let sent = seen.recv()?;
    assert!(sent.starts_with("POST /v1/chat/completions "));
    assert!(!sent.to_lowercase().contains("x-api-key"));
    Ok(())
}

#[test]
fn a_local_endpoint_that_is_not_loopback_is_refused_before_anything_is_sent() -> TestResult {
    for endpoint in [
        "http://192.0.2.1:11434",
        "https://example.com",
        "http://localhost.example.com",
    ] {
        let result = providers(None).explain(&settings(AiProvider::Local, endpoint)?, &request());
        assert_eq!(code(result)?, ErrorCode::AiProviderNotSetUp, "{endpoint}");
    }
    Ok(())
}

#[test]
fn a_dead_endpoint_is_unreachable() -> TestResult {
    let listener = TcpListener::bind("127.0.0.1:0")?;
    let address = format!("http://{}", listener.local_addr()?);
    drop(listener);
    let result = providers(None).explain(&settings(AiProvider::Local, &address)?, &request());
    assert_eq!(code(result)?, ErrorCode::AiProviderUnreachable);
    Ok(())
}

#[test]
fn a_redirect_is_not_followed_so_the_code_and_the_key_stay_where_they_were_sent() -> TestResult {
    let (elsewhere, visited) = stub(200, ANTHROPIC_ANSWER)?;
    let (host, _seen) = stub_with_location(&elsewhere, "{}")?;
    let result = providers(Some("secret-key"))
        .with_anthropic_host(&host)
        .explain(&settings(AiProvider::Anthropic, "")?, &request());
    assert_eq!(code(result)?, ErrorCode::AiProviderRefused);
    assert!(
        visited
            .recv_timeout(std::time::Duration::from_millis(500))
            .is_err()
    );
    Ok(())
}

#[test]
fn a_local_model_that_streams_is_shown_part_by_part() -> TestResult {
    let parts = vec![
        piece("It", None),
        piece(" doubles", None),
        piece(" x.", Some("stop")),
        (0, "data: [DONE]\n\n".to_owned()),
    ];
    let (announce, shown_parts) = mpsc::channel();
    let (host, seen) = stub_events_paced(parts, 0, Some(shown_parts))?;
    let (answer, shown) = shown_while_acknowledging(
        &providers(None),
        &settings(AiProvider::Local, &host)?,
        Some(&announce),
    );
    let answer = answer?;
    assert_eq!(shown, ["It", "It doubles", "It doubles x."]);
    assert_eq!(
        (answer.text.as_str(), answer.model.as_str()),
        ("It doubles x.", "l-1")
    );
    assert!(!answer.cut_off);
    assert!(seen.recv()?.contains("\"stream\":true"));
    Ok(())
}

#[test]
fn anthropic_that_streams_is_shown_part_by_part_and_a_token_limit_is_told() -> TestResult {
    let parts = vec![
        event(r#"{"type":"message_start","message":{"model":"m-2"}}"#),
        event(r#"{"type":"content_block_delta","delta":{"type":"text_delta","text":"It dou"}}"#),
        event(r#"{"type":"content_block_delta","delta":{"type":"text_delta","text":"bles"}}"#),
        event(r#"{"type":"message_delta","delta":{"stop_reason":"max_tokens"}}"#),
        event(r#"{"type":"message_stop"}"#),
    ];
    let (host, seen) = stub_events(parts, 0)?;
    let providers = providers(Some("k")).with_anthropic_host(&host);
    let (answer, shown) = shown_while_asking(&providers, &settings(AiProvider::Anthropic, "")?);
    let answer = answer?;
    assert_eq!(shown.last().map(String::as_str), Some("It doubles"));
    assert_eq!(
        (answer.text.as_str(), answer.model.as_str()),
        ("It doubles", "m-2")
    );
    assert!(answer.cut_off);
    assert!(seen.recv()?.contains("\"stream\":true"));
    Ok(())
}

#[test]
fn a_stream_that_goes_silent_is_given_up_after_the_wait_without_data() -> TestResult {
    let (host, _seen) = stub_events(vec![piece("It", None)], 4000)?;
    let mut ai = settings(AiProvider::Local, &host)?;
    ai.timeout_seconds = 1;
    let started = std::time::Instant::now();
    let (answer, shown) = shown_while_asking(&providers(None), &ai);
    assert_eq!(code(answer)?, ErrorCode::AiProviderUnreachable);
    assert_eq!(shown, ["It"]);
    assert!(started.elapsed() < std::time::Duration::from_secs(3));
    Ok(())
}

#[test]
fn a_stream_that_ends_before_the_answer_is_complete_is_no_answer() -> TestResult {
    let (host, _seen) = stub_events(vec![piece("It", None)], 0)?;
    let (answer, _shown) =
        shown_while_asking(&providers(None), &settings(AiProvider::Local, &host)?);
    assert_eq!(code(answer)?, ErrorCode::AiProviderUnreachable);
    Ok(())
}

#[test]
fn a_stream_that_never_ends_is_cut_short_at_the_size_limit() -> TestResult {
    let big = "x".repeat(60_000);
    let parts = (0..80).map(|_| piece(&big, None)).collect();
    let (host, _seen) = stub_events(parts, 0)?;
    let (answer, _shown) =
        shown_while_asking(&providers(None), &settings(AiProvider::Local, &host)?);
    let answer = answer?;
    assert!(answer.cut_off && !answer.text.is_empty());
    Ok(())
}
