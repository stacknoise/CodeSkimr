//! The canary suite S-02 for the log (ADR 0261, security notes): whatever happens around the
//! pairing and the use of an editor key, no line of the log holds the key or the code. The log
//! names the number of the key only.
//!
//! This file is a test program of its own, so it can install the one global subscriber that sees
//! every thread, also the threads of the blocking pool where the desk works.
#![cfg(test)]

mod common;

use std::io::Write;
use std::sync::{Arc, Mutex, PoisonError};

use common::Call;
use common::editors::{Editors, start};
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

/// A call of the command an editor may run, with `credential` as its bearer.
async fn run(editors: &Editors, credential: &str) -> u16 {
    Call::post("/api/v1/commands/test.editor_read")
        .token(credential)
        .json("null")
        .send(&editors.server)
        .await
        .status
}

#[tokio::test]
async fn no_line_of_the_log_holds_a_key_or_a_code() {
    let sink = capture();
    let editors = start().await;
    let code = editors.desk.start().unwrap().code.to_string();
    let body = format!("{{\"code\":\"{code}\",\"name\":\"laptop\",\"kind\":\"vscode\"}}");
    let paired = Call::post("/api/v1/editors/pair")
        .json(&body)
        .send(&editors.server)
        .await;
    let key = paired.json()["key"].as_str().unwrap().to_owned();
    assert_eq!(run(&editors, &key).await, 200);
    let wrong = format!("cske_{}", "3".repeat(64));
    assert_eq!(run(&editors, &wrong).await, 401);
    // Wrong codes, until the pause.
    for _ in 0..6 {
        let again = Call::post("/api/v1/editors/pair")
            .json(&body.replace(&code, "22222222"))
            .send(&editors.server)
            .await;
        assert!(again.status == 401 || again.status == 429);
    }
    let text = String::from_utf8(sink.0.lock().unwrap().clone()).unwrap();
    // The control: the log holds the events of the pairing, so that its silence means something.
    assert!(text.contains("editor_paired"), "{text}");
    assert!(text.contains("editor_pairing_paused"), "{text}");
    for secret in [
        key.as_str(),
        &key[5..],
        code.as_str(),
        wrong.as_str(),
        "22222222",
    ] {
        assert!(!text.contains(secret), "a secret is in the log: {text}");
    }
}
