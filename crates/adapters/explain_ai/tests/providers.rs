//! The providers against a stub server on the loopback address: what is sent, what comes back,
//! and the refusals.

use std::io::{Read, Write};
use std::net::TcpListener;
use std::sync::{Arc, mpsc};
use std::thread;

use codeskimr_application::config::{AiProvider, Config, ExplainAi};
use codeskimr_application::error::CodedError;
use codeskimr_application::ports::{
    AiExplainer, AiRequest, AnswerLanguage, AuthError, Credential, CredentialStore, DetailLevel,
    LockedSecret,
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
    let listener = TcpListener::bind("127.0.0.1:0")?;
    let address = format!("http://{}", listener.local_addr()?);
    let (sender, receiver) = mpsc::channel();
    thread::spawn(move || {
        if let Ok(seen) = serve(&listener, (status, body), location.as_deref()) {
            sender.send(seen).ok();
        }
    });
    Ok((address, receiver))
}

/// Reads one request up to the end of its body and answers it.
fn serve(
    listener: &TcpListener,
    (status, body): (u16, &str),
    location: Option<&str>,
) -> TestResult<String> {
    let (mut stream, _) = listener.accept()?;
    let mut seen = Vec::new();
    let mut chunk = [0_u8; 4096];
    while !complete(&String::from_utf8_lossy(&seen)) {
        let read = stream.read(&mut chunk)?;
        seen.extend_from_slice(chunk.get(..read).unwrap_or_default());
    }
    let moved = location
        .map(|to| format!("location: {to}\r\n"))
        .unwrap_or_default();
    let reply = format!(
        "HTTP/1.1 {status} X\r\n{moved}content-type: application/json\r\ncontent-length: {}\r\nconnection: close\r\n\r\n{body}",
        body.len()
    );
    stream.write_all(reply.as_bytes())?;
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
        level: DetailLevel::Simple,
        answer_language: AnswerLanguage::En,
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
