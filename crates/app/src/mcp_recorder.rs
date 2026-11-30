//! The MCP call log and the switch of this process (ADR 0131).
//!
//! The call path never waits for the catalog: it hands the row to a bounded queue, and a writer
//! thread writes the rows in batches with a short lock timeout. A row that cannot be written, or
//! that does not fit into a full queue, is dropped and one warning per minute says so. The switch
//! is read from the catalog at most once per second and cached, so a change reaches a running
//! client within a second.

use std::sync::mpsc::{Receiver, SyncSender, TryRecvError, sync_channel};
use std::sync::{Arc, Mutex, PoisonError};
use std::thread::JoinHandle;
use std::time::{Duration, Instant};

use codeskimr_application::error::CodedError;
use codeskimr_application::ports::{McpCall, McpLog, McpLogLimits, McpObserver, McpState};
use codeskimr_codes::Coded;

use crate::consts::{
    LOG_MCP_LOG_DROPPED, LOG_MCP_SWITCH_UNREAD, MCP_LOG_BATCH, MCP_LOG_BUSY_MS,
    MCP_LOG_PRUNE_INTERVAL, MCP_LOG_QUEUE, MCP_LOG_THREAD_NAME, MCP_LOG_WARN_INTERVAL,
    MCP_SWITCH_CACHE,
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

/// The switch as it was read last.
struct Cached {
    read_at: Option<Instant>,
    state: McpState,
}

/// The log and the switch of one process: it is what the MCP server of the process asks.
pub struct McpRecorder {
    log: Arc<dyn McpLog>,
    sender: Mutex<Option<SyncSender<McpCall>>>,
    writer: Mutex<Option<JoinHandle<()>>>,
    cache: Mutex<Cached>,
    cache_for: Duration,
    warnings: Throttle,
}

impl McpRecorder {
    /// Starts the writer thread over `log`.
    pub fn start(log: Arc<dyn McpLog>) -> Arc<Self> {
        Self::start_with(log, MCP_SWITCH_CACHE)
    }

    /// Like [`Self::start`], with the time the switch is cached.
    pub fn start_with(log: Arc<dyn McpLog>, cache_for: Duration) -> Arc<Self> {
        let (sender, receiver) = sync_channel(MCP_LOG_QUEUE);
        let writer_log = Arc::clone(&log);
        let writer = std::thread::Builder::new()
            .name(MCP_LOG_THREAD_NAME.to_owned())
            .spawn(move || write_rows(writer_log.as_ref(), &receiver))
            .ok();
        Arc::new(Self {
            log,
            sender: Mutex::new(writer.is_some().then_some(sender)),
            writer: Mutex::new(writer),
            cache: Mutex::new(Cached {
                read_at: None,
                state: McpState::default(),
            }),
            cache_for,
            warnings: Throttle::new(MCP_LOG_WARN_INTERVAL),
        })
    }

    /// Writes what is queued and stops the writer; a process that ends right after its last call
    /// calls it, so that the last rows are not lost. Calls that come later are dropped.
    pub fn close(&self) {
        drop(
            self.sender
                .lock()
                .unwrap_or_else(PoisonError::into_inner)
                .take(),
        );
        let writer = self
            .writer
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .take();
        if let Some(writer) = writer {
            let _ = writer.join();
        }
    }

    fn fresh(&self) -> Option<McpState> {
        let cache = self.cache.lock().unwrap_or_else(PoisonError::into_inner);
        cache
            .read_at
            .filter(|at| at.elapsed() < self.cache_for)
            .map(|_| cache.state)
    }

    fn warn(&self, event: &str, error: &CodedError) {
        if self.warnings.due() {
            tracing::warn!(event, code = error.code().id());
        }
    }
}

impl McpObserver for McpRecorder {
    fn state(&self) -> McpState {
        if let Some(state) = self.fresh() {
            return state;
        }
        let read = self.log.state();
        let mut cache = self.cache.lock().unwrap_or_else(PoisonError::into_inner);
        match read {
            Ok(state) => cache.state = state,
            Err(error) => self.warn(LOG_MCP_SWITCH_UNREAD, &error),
        }
        // A failed read keeps the last value and is tried again after the cache time.
        cache.read_at = Some(Instant::now());
        cache.state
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
/// catalog).
fn redacted(mut call: McpCall) -> McpCall {
    call.client = redact(&call.client);
    call.symbol = call.symbol.as_deref().map(redact);
    call.params = call.params.as_deref().map(redact);
    call
}

/// The writer: takes the queued rows in batches, writes them, and forgets old rows now and then.
fn write_rows(log: &dyn McpLog, receiver: &Receiver<McpCall>) {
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
        let failed = log.insert(&batch, MCP_LOG_BUSY_MS).err();
        if let Some(error) = failed.filter(|_| warnings.due()) {
            tracing::warn!(event = LOG_MCP_LOG_DROPPED, code = error.code().id());
        }
        if pruned.is_none_or(|at| at.elapsed() >= MCP_LOG_PRUNE_INTERVAL) {
            pruned = Some(Instant::now());
            // Forgetting rows is a courtesy; a lock that stays is tried again next time.
            let _ = log.prune(now_ms(), &McpLogLimits::STANDARD);
        }
    }
}

#[cfg(test)]
#[path = "mcp_recorder_tests.rs"]
mod tests;
