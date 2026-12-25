//! The MCP call log and the switch of this process (ADR 0131).
//!
//! The call path never waits for the catalog: it hands the row to a bounded queue, and a writer
//! thread writes the rows in batches with a short lock timeout. A row that cannot be written, or
//! that does not fit into a full queue, is dropped and one warning per minute says so. The switch
//! is read from the catalog at most once per second and cached, so a change reaches a running
//! client within a second.

use std::collections::VecDeque;
use std::sync::mpsc::{
    Receiver, RecvTimeoutError, Sender, SyncSender, TryRecvError, channel, sync_channel,
};
use std::sync::{Arc, Mutex, PoisonError};
use std::thread::JoinHandle;
use std::time::{Duration, Instant};

use codeskimr_application::error::CodedError;
use codeskimr_application::ports::{
    McpAnswer, McpCall, McpLog, McpLogKeepSource, McpObserver, McpState,
};
use codeskimr_codes::{Coded, ErrorCode};
use codeskimr_mcp::{LOG_CHARS_KEY, LOG_PARAMS_TEXT_MAX, fit_answer};
use serde_json::{Map, Value};

use crate::consts::{
    LOG_MCP_LOG_DROPPED, LOG_MCP_SWITCH_UNREAD, MCP_LOG_BACKLOG_MAX, MCP_LOG_BATCH,
    MCP_LOG_BUSY_MS, MCP_LOG_FIELD_MAX, MCP_LOG_PRUNE_INTERVAL, MCP_LOG_QUEUE, MCP_LOG_RETRY_PAUSE,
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
}

impl McpRecorder {
    /// Starts the writer thread and the reader of the switch over `log`; the writer forgets the rows
    /// that pass `limits`.
    pub fn start(log: Arc<dyn McpLog>, limits: McpLogKeepSource) -> Arc<Self> {
        Self::start_with(log, limits, MCP_SWITCH_CACHE)
    }

    /// Like [`Self::start`], with the time between two reads of the switch. The first read is done
    /// before this returns, so the switch is known when the first call comes.
    pub fn start_with(
        log: Arc<dyn McpLog>,
        limits: McpLogKeepSource,
        cache_for: Duration,
    ) -> Arc<Self> {
        let (sender, receiver) = sync_channel(MCP_LOG_QUEUE);
        let writer_log = Arc::clone(&log);
        let writer = std::thread::Builder::new()
            .name(MCP_LOG_THREAD_NAME.to_owned())
            .spawn(move || write_rows(writer_log.as_ref(), limits, &receiver))
            .ok();
        let state = Arc::new(Mutex::new(log.state().unwrap_or_default()));
        let reader = spawn_reader(log, Arc::clone(&state), cache_for);
        Arc::new(Self {
            sender: Mutex::new(writer.is_some().then_some(sender)),
            writer: Mutex::new(writer),
            state,
            reader: Mutex::new(reader),
            warnings: Throttle::new(MCP_LOG_WARN_INTERVAL),
        })
    }

    /// Writes what is queued and stops the writer and the reader; a process that ends right after
    /// its last call calls it, so that the last rows are not lost. Calls that come later are
    /// dropped.
    pub fn close(&self) {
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
    call.reason = call.reason.map(|text| shorten(redact(&shorten(text))));
    call.params = call.params.as_deref().map(redacted_params);
    call.answer = call.answer.as_ref().map(redacted_answer);
    call
}

/// The text of an answer after the redaction of the log. A replaced secret can make the text longer
/// than the limit, so it is cut again, at a line break like the first cut.
fn redacted_answer(answer: &McpAnswer) -> McpAnswer {
    let fitted = fit_answer(redact(&answer.text));
    McpAnswer {
        cut: answer.cut || fitted.cut,
        text: fitted.text,
    }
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

/// The rows that wait for the catalog: the queue is taken into it, so a lock that stays (a scan
/// writes its register for minutes) costs memory and no row, up to `MCP_LOG_BACKLOG_MAX` rows.
type Backlog = VecDeque<McpCall>;

/// What `take_queued` found: whether the queue is still open and how many rows did not fit.
struct Taken {
    open: bool,
    overflow: usize,
}

/// Takes the queued rows into `backlog`. With nothing waiting it blocks for the next row; with a
/// lock in the way (`locked`) it waits one pause for one, and a closed queue ends the wait at once.
fn take_queued(backlog: &mut Backlog, receiver: &Receiver<McpCall>, locked: bool) -> Taken {
    let first = match (locked, backlog.is_empty()) {
        (true, _) => receiver.recv_timeout(MCP_LOG_RETRY_PAUSE),
        (false, true) => receiver.recv().map_err(|_| RecvTimeoutError::Disconnected),
        (false, false) => Err(RecvTimeoutError::Timeout),
    };
    let mut taken = Taken {
        open: !matches!(first, Err(RecvTimeoutError::Disconnected)),
        overflow: 0,
    };
    let mut next = first.ok();
    while let Some(call) = next.take() {
        if backlog.len() < MCP_LOG_BACKLOG_MAX {
            backlog.push_back(call);
        } else {
            taken.overflow += 1;
        }
        next = match receiver.try_recv() {
            Ok(call) => Some(call),
            Err(TryRecvError::Empty) => None,
            Err(TryRecvError::Disconnected) => {
                taken.open = false;
                None
            }
        };
    }
    taken
}

/// Says that `rows` rows are lost, at most once per minute: only a loss is a warning, a lock that
/// holds a batch back is not.
fn warn_lost(warnings: &Throttle, rows: usize, code: Option<&CodedError>) {
    if rows > 0 && warnings.due() {
        tracing::warn!(
            event = LOG_MCP_LOG_DROPPED,
            rows,
            code = code.map(|error| error.code().id())
        );
    }
}

/// The state of the writer thread: the waiting rows and what the last write found.
struct Writer<'a> {
    log: &'a dyn McpLog,
    /// What the log keeps (`[mcp_log]`): asked at every pruning.
    limits: McpLogKeepSource,
    warnings: Throttle,
    pruned: Option<Instant>,
    backlog: Backlog,
    open: bool,
    locked: bool,
}

impl Writer<'_> {
    /// One round: takes new rows, then writes the first batch of the backlog.
    fn round(&mut self, receiver: &Receiver<McpCall>) {
        if self.open {
            let taken = take_queued(&mut self.backlog, receiver, self.locked);
            self.open = taken.open;
            warn_lost(&self.warnings, taken.overflow, None);
        }
        let batch: Vec<McpCall> = self.backlog.iter().take(MCP_LOG_BATCH).cloned().collect();
        if batch.is_empty() {
            return;
        }
        let failed = self.log.insert(&batch, MCP_LOG_BUSY_MS).err();
        self.locked = self.open && failed.as_ref().is_some_and(is_lock);
        if !self.locked {
            self.settle(batch.len(), failed.as_ref());
        }
    }

    /// Takes a written or lost batch off the backlog, says what was lost and prunes when due.
    fn settle(&mut self, batch: usize, failed: Option<&CodedError>) {
        let gone = if failed.is_some_and(is_lock) {
            // The queue is closed and the catalog is locked: the process does not wait for it.
            std::mem::take(&mut self.backlog).len()
        } else {
            let rows = self.backlog.drain(..batch).count();
            if failed.is_some() { rows } else { 0 }
        };
        warn_lost(&self.warnings, gone, failed);
        if failed.is_none() {
            self.prune_when_due();
        }
    }

    /// Forgets old rows if the last time is longer ago than the prune interval.
    fn prune_when_due(&mut self) {
        if self
            .pruned
            .is_none_or(|at| at.elapsed() >= MCP_LOG_PRUNE_INTERVAL)
        {
            self.pruned = Some(Instant::now());
            // Forgetting rows is a courtesy; a lock that stays is tried again next time.
            let _ = self.log.prune(now_ms(), &(self.limits)(), MCP_LOG_BUSY_MS);
        }
    }
}

/// The writer: writes the waiting rows in batches and forgets old rows now and then. A batch that
/// meets a lock of the catalog stays and is tried again after a pause, while new rows queue up
/// behind it; a failure that is no lock drops the batch. When the queue is closed (the process
/// ends) a lock drops everything that waits, so ending never waits for the catalog.
fn write_rows(log: &dyn McpLog, limits: McpLogKeepSource, receiver: &Receiver<McpCall>) {
    let mut writer = Writer {
        log,
        limits,
        warnings: Throttle::new(MCP_LOG_WARN_INTERVAL),
        pruned: None,
        backlog: Backlog::new(),
        open: true,
        locked: false,
    };
    while writer.open || !writer.backlog.is_empty() {
        writer.round(receiver);
    }
}

/// Whether the catalog was locked by another writer: the batch can be tried again.
fn is_lock(error: &CodedError) -> bool {
    error.code() == ErrorCode::TransactionConflict
}

#[cfg(test)]
#[path = "mcp_recorder_tests.rs"]
mod tests;
