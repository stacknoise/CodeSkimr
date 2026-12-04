//! The MCP call log and the switch of this process (ADR 0131).
//!
//! The call path never waits for the catalog: it hands the row to a bounded queue, and a writer
//! thread writes the rows in batches with a short lock timeout. A row that cannot be written, or
//! that does not fit into a full queue, is dropped and one warning per minute says so. The switch
//! is read from the catalog at most once per second and cached, so a change reaches a running
//! client within a second.

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{
    Receiver, RecvTimeoutError, Sender, SyncSender, TryRecvError, channel, sync_channel,
};
use std::sync::{Arc, Mutex, PoisonError};
use std::thread::JoinHandle;
use std::time::{Duration, Instant};

use codeskimr_application::error::CodedError;
use codeskimr_application::ports::{McpCall, McpLog, McpLogLimits, McpObserver, McpState};
use codeskimr_codes::{Coded, ErrorCode};
use codeskimr_mcp::{LOG_CHARS_KEY, LOG_PARAMS_TEXT_MAX};
use serde_json::{Map, Value};

use crate::consts::{
    LOG_MCP_LOG_DROPPED, LOG_MCP_SWITCH_UNREAD, MCP_LOG_BATCH, MCP_LOG_BUSY_MS, MCP_LOG_FIELD_MAX,
    MCP_LOG_PRUNE_INTERVAL, MCP_LOG_QUEUE, MCP_LOG_RETRIES, MCP_LOG_RETRY_PAUSE,
    MCP_LOG_THREAD_NAME, MCP_LOG_WARN_INTERVAL, MCP_SWITCH_CACHE, MCP_SWITCH_THREAD_NAME,
};
use crate::job_mirror::now_ms;
use crate::redact::redact;

/// Lets an event through at most once per `interval`.
struct Throttle {
    interval: Duration,
    last: Mutex<Option<Instant>>,
}

impl Throttle {
    const fn new(interval: Duration) -> Self {
        Self {
            interval,
            last: Mutex::new(None),
        }
    }

    fn due(&self) -> bool {
        let mut last = self.last.lock().unwrap_or_else(PoisonError::into_inner);
        let due = last.is_none_or(|at| at.elapsed() >= self.interval);
        if due {
            *last = Some(Instant::now());
        }
        due
    }
}

/// The log and the switch of one process: it is what the MCP server of the process asks.
///
/// A call never touches the catalog: it reads the switch from memory and hands its row to a queue.
/// A reader thread reads the switch from the catalog every `cache_for` (the catalog may be locked
/// by a scan or by the pruning of the log for seconds, and a call must not wait for that).
pub struct McpRecorder {
    sender: Mutex<Option<SyncSender<McpCall>>>,
    writer: Mutex<Option<JoinHandle<()>>>,
    state: Arc<Mutex<McpState>>,
    reader: Mutex<Option<(Sender<()>, JoinHandle<()>)>>,
    warnings: Throttle,
    /// Set by `close`: the writer then tries every batch once and does not wait for a lock.
    closing: Arc<AtomicBool>,
}

impl McpRecorder {
    /// Starts the writer thread and the reader of the switch over `log`.
    pub fn start(log: Arc<dyn McpLog>) -> Arc<Self> {
        Self::start_with(log, MCP_SWITCH_CACHE)
    }

    /// Like [`Self::start`], with the time between two reads of the switch. The first read is done
    /// before this returns, so the switch is known when the first call comes.
    pub fn start_with(log: Arc<dyn McpLog>, cache_for: Duration) -> Arc<Self> {
        let (sender, receiver) = sync_channel(MCP_LOG_QUEUE);
        let writer_log = Arc::clone(&log);
        let closing = Arc::new(AtomicBool::new(false));
        let writer_closing = Arc::clone(&closing);
        let writer = std::thread::Builder::new()
            .name(MCP_LOG_THREAD_NAME.to_owned())
            .spawn(move || write_rows(writer_log.as_ref(), &receiver, &writer_closing))
            .ok();
        let state = Arc::new(Mutex::new(log.state().unwrap_or_default()));
        let reader = spawn_reader(log, Arc::clone(&state), cache_for);
        Arc::new(Self {
            sender: Mutex::new(writer.is_some().then_some(sender)),
            writer: Mutex::new(writer),
            state,
            reader: Mutex::new(reader),
            warnings: Throttle::new(MCP_LOG_WARN_INTERVAL),
            closing,
        })
    }

    /// Writes what is queued and stops the writer and the reader; a process that ends right after
    /// its last call calls it, so that the last rows are not lost. Calls that come later are
    /// dropped.
    pub fn close(&self) {
        self.closing.store(true, Ordering::SeqCst);
        drop(
            self.sender
                .lock()
                .unwrap_or_else(PoisonError::into_inner)
                .take(),
        );
        let reader = self
            .reader
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .take();
        if let Some((stop, thread)) = reader {
            drop(stop);
            let _ = thread.join();
        }
        let writer = self
            .writer
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .take();
        if let Some(writer) = writer {
            let _ = writer.join();
        }
    }
}

/// The reader of the switch: reads it every `every` until `stop` is dropped. A failed read keeps
/// the last value and is tried again; one warning per minute says so.
fn spawn_reader(
    log: Arc<dyn McpLog>,
    state: Arc<Mutex<McpState>>,
    every: Duration,
) -> Option<(Sender<()>, JoinHandle<()>)> {
    let (stop, stopped) = channel::<()>();
    let thread = std::thread::Builder::new()
        .name(MCP_SWITCH_THREAD_NAME.to_owned())
        .spawn(move || {
            let warnings = Throttle::new(MCP_LOG_WARN_INTERVAL);
            while let Err(RecvTimeoutError::Timeout) = stopped.recv_timeout(every) {
                match log.state() {
                    Ok(read) => *state.lock().unwrap_or_else(PoisonError::into_inner) = read,
                    Err(error) => {
                        if warnings.due() {
                            tracing::warn!(event = LOG_MCP_SWITCH_UNREAD, code = error.code().id());
                        }
                    }
                }
            }
        })
        .ok()?;
    Some((stop, thread))
}

impl McpObserver for McpRecorder {
    fn state(&self) -> McpState {
        *self.state.lock().unwrap_or_else(PoisonError::into_inner)
    }

    fn record(&self, call: McpCall) {
        let sender = self.sender.lock().unwrap_or_else(PoisonError::into_inner);
        let sent = sender
            .as_ref()
            .is_some_and(|sender| sender.try_send(redacted(call)).is_ok());
        if !sent && self.warnings.due() {
            tracing::warn!(event = LOG_MCP_LOG_DROPPED);
        }
    }
}

/// The text of a call after the redaction of the log (secrets in a parameter never reach the
/// catalog) and the limit of its size. The parameters are redacted text by text inside the JSON, so
/// that a replaced secret cannot break the JSON.
fn redacted(mut call: McpCall) -> McpCall {
    call.client = shorten(redact(&shorten(call.client)));
    call.tool = shorten(redact(&shorten(call.tool)));
    call.symbol = call.symbol.map(|text| shorten(redact(&shorten(text))));
    call.params = call.params.as_deref().map(redacted_params);
    call
}

/// The parameters with every text and every name redacted; text that is no JSON is not kept. A
/// result that grew past the limit of a row is replaced by its length.
fn redacted_params(params: &str) -> String {
    if params.len() > LOG_PARAMS_TEXT_MAX {
        return length_only(params);
    }
    let Ok(value) = serde_json::from_str::<Value>(params) else {
        return length_only(params);
    };
    let text = redact_value(value).to_string();
    if text.len() > LOG_PARAMS_TEXT_MAX {
        return length_only(&text);
    }
    text
}

fn length_only(text: &str) -> String {
    let mut length = Map::new();
    length.insert(LOG_CHARS_KEY.to_owned(), text.chars().count().into());
    Value::Object(length).to_string()
}

fn redact_value(value: Value) -> Value {
    match value {
        Value::String(text) => Value::String(redact(&text)),
        Value::Array(items) => Value::Array(items.into_iter().map(redact_value).collect()),
        Value::Object(fields) => Value::Object(
            fields
                .into_iter()
                .map(|(name, inner)| (redact(&name), redact_value(inner)))
                .collect(),
        ),
        other => other,
    }
}

/// `text` cut at `MCP_LOG_FIELD_MAX` bytes, at a character boundary.
fn shorten(mut text: String) -> String {
    let mut end = MCP_LOG_FIELD_MAX.min(text.len());
    while !text.is_char_boundary(end) {
        end -= 1;
    }
    text.truncate(end);
    text
}

/// Writes `batch`; a lock of the catalog (a scan or the pruning holds it for seconds) is waited out
/// by trying again every `pause`, so a call that came while the catalog was busy is not lost. Any
/// other failure ends the attempt at once, and so does `closing`: a process that ends does not wait.
fn insert_with_retries(
    log: &dyn McpLog,
    batch: &[McpCall],
    (pause, closing): (Duration, &AtomicBool),
) -> Result<(), CodedError> {
    let mut tried = 0;
    loop {
        match log.insert(batch, MCP_LOG_BUSY_MS) {
            Err(error)
                if error.code() == ErrorCode::TransactionConflict
                    && tried < MCP_LOG_RETRIES
                    && !closing.load(Ordering::SeqCst) =>
            {
                tried += 1;
                std::thread::sleep(pause);
            }
            other => return other,
        }
    }
}

/// The writer: takes the queued rows in batches, writes them, and forgets old rows now and then.
fn write_rows(log: &dyn McpLog, receiver: &Receiver<McpCall>, closing: &AtomicBool) {
    let warnings = Throttle::new(MCP_LOG_WARN_INTERVAL);
    let mut pruned: Option<Instant> = None;
    while let Ok(first) = receiver.recv() {
        let mut batch = vec![first];
        while batch.len() < MCP_LOG_BATCH {
            match receiver.try_recv() {
                Ok(call) => batch.push(call),
                Err(TryRecvError::Empty | TryRecvError::Disconnected) => break,
            }
        }
        let failed = insert_with_retries(log, &batch, (MCP_LOG_RETRY_PAUSE, closing)).err();
        if let Some(error) = failed.filter(|_| warnings.due()) {
            tracing::warn!(event = LOG_MCP_LOG_DROPPED, code = error.code().id());
        }
        if pruned.is_none_or(|at| at.elapsed() >= MCP_LOG_PRUNE_INTERVAL) {
            pruned = Some(Instant::now());
            // Forgetting rows is a courtesy; a lock that stays is tried again next time.
            let _ = log.prune(now_ms(), &McpLogLimits::STANDARD, MCP_LOG_BUSY_MS);
        }
    }
}

#[cfg(test)]
#[path = "mcp_recorder_tests.rs"]
mod tests;
