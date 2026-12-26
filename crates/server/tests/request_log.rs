//! The log names every failed request of the API: status, method, path and registered code, and
//! no input of the command. This file is a test program of its own, so it can install the one
//! global subscriber that sees every thread.
#![cfg(test)]

mod common;

use std::io::Write;
use std::sync::{Arc, Mutex, PoisonError};

use common::{Call, owner, start};
use tracing_subscriber::fmt::MakeWriter;

#[derive(Clone, Default)]
struct LogBuffer(Arc<Mutex<Vec<u8>>>);

impl Write for LogBuffer {
    fn write(&mut self, chunk: &[u8]) -> std::io::Result<usize> {
        self.0
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .extend_from_slice(chunk);
        Ok(chunk.len())
    }

    fn flush(&mut self) -> std::io::Result<()> {
        Ok(())
    }
}

impl<'a> MakeWriter<'a> for LogBuffer {
    type Writer = Self;

    fn make_writer(&'a self) -> Self::Writer {
        self.clone()
    }
}

/// Installs the one global subscriber of this program and gives back what it writes.
fn capture() -> LogBuffer {
    let sink = LogBuffer::default();
    let subscriber = tracing_subscriber::fmt()
        .with_writer(sink.clone())
        .with_max_level(tracing::Level::TRACE)
        .finish();
    tracing::subscriber::set_global_default(subscriber).unwrap();
    sink
}

#[tokio::test]
async fn a_failed_call_is_logged_with_status_path_and_code_but_not_its_input() {
    let sink = capture();
    let server = start(owner()).await;
    let secret = "input-that-must-not-be-logged";
    let missing = Call::post("/api/v1/commands/no.such_command")
        .json(&format!("\"{secret}\""))
        .send(&server)
        .await;
    assert!(missing.status >= 400);
    let ok = Call::post("/api/v1/commands/test.echo")
        .json("\"hi\"")
        .send(&server)
        .await;
    assert_eq!(ok.status, 200);
    let log = String::from_utf8(
        sink.0
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .clone(),
    )
    .unwrap();
    assert!(log.contains("request_failed"), "{log}");
    assert!(log.contains(&missing.status.to_string()), "{log}");
    assert!(log.contains("/api/v1/commands/no.such_command"), "{log}");
    assert!(log.contains(&missing.code()), "{log}");
    assert!(!log.contains(secret), "{log}");
    assert_eq!(log.matches("request_failed").count(), 1, "{log}");
}
