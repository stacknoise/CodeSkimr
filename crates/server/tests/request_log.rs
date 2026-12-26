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

/// Everything the log holds so far.
fn read_log(sink: &LogBuffer) -> String {
    String::from_utf8(
        sink.0
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .clone(),
    )
    .unwrap()
}

/// One test for all: the global subscriber can be installed once per program.
#[tokio::test]
async fn failed_calls_are_logged_cut_and_turned_away_ones_only_at_debug() {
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
    let marker = "tail-of-a-very-long-path";
    let path = format!("/api/v1/commands/{}{marker}", "a".repeat(400));
    assert!(Call::post(&path).json("null").send(&server).await.status >= 400);
    let invalid = Call::post("/api/v1/commands/test.echo")
        .raw("text/plain", b"x")
        .send(&server)
        .await;
    assert!(invalid.status >= 400);
    let log = read_log(&sink);
    assert!(log.contains("/api/v1/commands/no.such_command"), "{log}");
    assert!(log.contains(&missing.code()), "{log}");
    assert!(!log.contains(secret), "{log}");
    assert!(!log.contains(marker), "{log}");
    assert_levels(&log);
}

/// Two lines at debug (unknown command, cut path), one warning (invalid request), one cut mark.
fn assert_levels(log: &str) {
    let lines: Vec<&str> = log
        .lines()
        .filter(|line| line.contains("request_failed"))
        .collect();
    assert_eq!(lines.len(), 3, "{log}");
    assert_eq!(
        lines.iter().filter(|line| line.contains("DEBUG")).count(),
        2,
        "{log}"
    );
    assert_eq!(
        lines.iter().filter(|line| line.contains("WARN")).count(),
        1,
        "{log}"
    );
    assert!(lines.iter().any(|line| line.contains("…")), "{log}");
}
