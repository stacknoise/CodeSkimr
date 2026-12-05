//! The providers against a stub server on the loopback address: what is sent, what comes back,
//! and the refusals.

use std::io::{Read, Write};
use std::net::TcpListener;
use std::sync::mpsc;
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
fn stub(status: u16, body: &'static str) -> (String, mpsc::Receiver<String>) {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let address = format!("http://{}", listener.local_addr().unwrap());
    let (sender, receiver) = mpsc::channel();
    thread::spawn(move || {
        let (mut stream, _) = listener.accept().unwrap();
        let mut seen = Vec::new();
        let mut chunk = [0_u8; 4096];
        loop {
            let read = stream.read(&mut chunk).unwrap();
            seen.extend_from_slice(&chunk[..read]);
            let text = String::from_utf8_lossy(&seen).to_string();
            if let Some((head, rest)) = text.split_once("\r\n\r\n") {
                let length = head
                    .to_lowercase()
                    .lines()
                    .find_map(|l| {
                        l.strip_prefix("content-length: ")
                            .map(|v| v.trim().parse::<usize>().unwrap())
                    })
                    .unwrap_or(0);
                if rest.len() >= length {
                    break;
                }
            }
        }
        let reply = format!(
            "HTTP/1.1 {status} X\r\ncontent-type: application/json\r\ncontent-length: {}\r\nconnection: close\r\n\r\n{body}",
            body.len()
        );
        stream.write_all(reply.as_bytes()).unwrap();
        sender
            .send(String::from_utf8_lossy(&seen).to_string())
            .unwrap();
    });
    (address, receiver)
}

fn settings(provider: AiProvider, endpoint: &str) -> ExplainAi {
    let mut ai = Config::defaults().unwrap().explain.ai;
    ai.enabled = true;
    ai.provider = provider;
    endpoint.clone_into(&mut ai.local_endpoint);
    ai
}

fn request() -> AiRequest<'static> {
    AiRequest {
        language: "csharp",
        code: "int Twice(int x) => x * 2;",
        level: DetailLevel::Simple,
        answer_language: AnswerLanguage::En,
    }
}

fn code(result: Result<impl std::fmt::Debug, CodedError>) -> ErrorCode {
    result.unwrap_err().code()
}

const ANTHROPIC_ANSWER: &str =
    r#"{"model":"m-1","content":[{"type":"text","text":"It doubles x."}]}"#;
const LOCAL_ANSWER: &str =
    r#"{"model":"l-1","choices":[{"message":{"role":"assistant","content":"It doubles x."}}]}"#;

#[test]
fn anthropic_gets_the_key_and_only_the_code() {
    let (host, seen) = stub(200, ANTHROPIC_ANSWER);
    let providers = AiProviders::new(Store(Some("sk-test-123"))).with_anthropic_host(&host);
    let answer = providers
        .explain(&settings(AiProvider::Anthropic, ""), &request())
        .unwrap();
    assert_eq!(
        (answer.text.as_str(), answer.model.as_str()),
        ("It doubles x.", "m-1")
    );
    let sent = seen.recv().unwrap();
    assert!(sent.starts_with("POST /v1/messages "));
    assert!(sent.to_lowercase().contains("x-api-key: sk-test-123"));
    assert!(sent.contains("int Twice(int x) => x * 2;"));
    assert!(sent.contains("csharp"));
}

#[test]
fn anthropic_without_a_stored_key_is_not_set_up() {
    let providers = AiProviders::new(Store(None));
    let result = providers.explain(&settings(AiProvider::Anthropic, ""), &request());
    assert_eq!(code(result), ErrorCode::AiProviderNotSetUp);
}

#[test]
fn no_provider_sends_nothing() {
    let providers = AiProviders::new(Store(Some("k")));
    let result = providers.explain(&settings(AiProvider::None, ""), &request());
    assert_eq!(code(result), ErrorCode::AiProviderNotSetUp);
}

#[test]
fn a_wrong_key_is_a_refusal_and_a_busy_server_is_retryable() {
    let (host, _seen) = stub(401, "{}");
    let providers = AiProviders::new(Store(Some("bad"))).with_anthropic_host(&host);
    let result = providers.explain(&settings(AiProvider::Anthropic, ""), &request());
    assert_eq!(code(result), ErrorCode::AiProviderRefused);
    let (host, _seen) = stub(529, "{}");
    let providers = AiProviders::new(Store(Some("k"))).with_anthropic_host(&host);
    let result = providers.explain(&settings(AiProvider::Anthropic, ""), &request());
    assert_eq!(code(result), ErrorCode::AiProviderUnreachable);
}

#[test]
fn an_answer_without_text_is_a_refusal() {
    let (host, _seen) = stub(200, r#"{"content":[]}"#);
    let providers = AiProviders::new(Store(Some("k"))).with_anthropic_host(&host);
    let result = providers.explain(&settings(AiProvider::Anthropic, ""), &request());
    assert_eq!(code(result), ErrorCode::AiProviderRefused);
}

#[test]
fn the_local_model_is_asked_without_a_key() {
    let (host, seen) = stub(200, LOCAL_ANSWER);
    let providers = AiProviders::new(Store(None));
    let answer = providers
        .explain(&settings(AiProvider::Local, &host), &request())
        .unwrap();
    assert_eq!(answer.text, "It doubles x.");
    let sent = seen.recv().unwrap();
    assert!(sent.starts_with("POST /v1/chat/completions "));
    assert!(!sent.to_lowercase().contains("x-api-key"));
}

#[test]
fn a_local_endpoint_that_is_not_loopback_is_refused_before_anything_is_sent() {
    let providers = AiProviders::new(Store(None));
    for endpoint in [
        "http://192.0.2.1:11434",
        "https://example.com",
        "http://localhost.example.com",
    ] {
        let result = providers.explain(&settings(AiProvider::Local, endpoint), &request());
        assert_eq!(code(result), ErrorCode::AiProviderNotSetUp, "{endpoint}");
    }
}

#[test]
fn a_dead_endpoint_is_unreachable() {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let address = format!("http://{}", listener.local_addr().unwrap());
    drop(listener);
    let providers = AiProviders::new(Store(None));
    let result = providers.explain(&settings(AiProvider::Local, &address), &request());
    assert_eq!(code(result), ErrorCode::AiProviderUnreachable);
}
