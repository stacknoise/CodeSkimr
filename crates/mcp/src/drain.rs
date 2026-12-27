//! The end of the input waits for the calls that still run (issue 2119).
//!
//! The protocol library gives the answers a fixed time after the end of the input and drops
//! what is not done by then. A call that takes longer would get no answer and no row in the
//! MCP log. [`AfterCalls`] reports the end of the input only when no call runs any more, so
//! that the library finds nothing left to wait for.
//!
//! A call is counted when its handler starts, which is after the library has read the request.
//! If the request and the end of the input arrive together, the end could come first. So the
//! reader also counts a request at its arrival: it reads the method of every complete line it
//! passes on, and the handler that starts takes over that count (issue 2130).

use std::collections::VecDeque;
use std::future::Future;
use std::io;
use std::pin::Pin;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex, PoisonError};
use std::task::{Context, Poll};
use std::time::{Duration, Instant};

use tokio::io::{AsyncRead, ReadBuf};
use tokio::time::{Sleep, sleep};

use crate::consts::{
    DRAIN_CLAIM_GRACE_MS, DRAIN_COUNTED_METHODS, DRAIN_LINE_MAX, DRAIN_MAX_MS, DRAIN_POLL_MS,
    LINE_END_BYTE,
};

/// How many calls run right now, and which requests have arrived but are not taken up yet.
#[derive(Clone)]
pub struct Running {
    calls: Arc<AtomicUsize>,
    arrived: Arc<Mutex<VecDeque<Instant>>>,
    grace: Duration,
}

impl Default for Running {
    fn default() -> Self {
        Self::with_grace(Duration::from_millis(DRAIN_CLAIM_GRACE_MS))
    }
}

impl Running {
    /// A count in which an arrived request that no handler takes up counts for `grace`.
    #[must_use]
    pub fn with_grace(grace: Duration) -> Self {
        Self {
            calls: Arc::default(),
            arrived: Arc::default(),
            grace,
        }
    }

    /// Counts one more call until the returned guard is dropped. It takes over the oldest
    /// request that arrived and was not taken up yet.
    pub fn begin(&self) -> RunningGuard {
        self.calls.fetch_add(1, Ordering::SeqCst);
        self.arrivals().pop_front();
        RunningGuard(Arc::clone(&self.calls))
    }

    /// Counts a request that the input has just passed on, until a handler takes it up or the
    /// grace period is over.
    pub fn arrive(&self) {
        self.arrivals().push_back(Instant::now());
    }

    /// The number of calls that run, and of requests that arrived and wait for their handler.
    #[must_use]
    pub fn count(&self) -> usize {
        let waiting = {
            let mut arrived = self.arrivals();
            while arrived
                .front()
                .is_some_and(|since| since.elapsed() >= self.grace)
            {
                arrived.pop_front();
            }
            arrived.len()
        };
        self.calls.load(Ordering::SeqCst).saturating_add(waiting)
    }

    fn arrivals(&self) -> std::sync::MutexGuard<'_, VecDeque<Instant>> {
        self.arrived.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

/// The method of a line of the input, if it is a request that a handler counts.
fn is_counted_request(line: &[u8]) -> bool {
    #[derive(serde::Deserialize)]
    struct Probe {
        method: Option<String>,
    }
    serde_json::from_slice::<Probe>(line)
        .ok()
        .and_then(|probe| probe.method)
        .is_some_and(|method| DRAIN_COUNTED_METHODS.contains(&method.as_str()))
}

/// Cuts the bytes that pass into lines and tells [`Running`] about the requests among them.
#[derive(Default)]
struct Arrivals {
    line: Vec<u8>,
    too_long: bool,
}

impl Arrivals {
    fn see(&mut self, bytes: &[u8], running: &Running) {
        for part in bytes.split_inclusive(|byte| *byte == LINE_END_BYTE) {
            let (text, ends) = match part.split_last() {
                Some((&LINE_END_BYTE, text)) => (text, true),
                _ => (part, false),
            };
            if self.line.len().saturating_add(text.len()) > DRAIN_LINE_MAX {
                self.too_long = true;
                self.line.clear();
            } else if !self.too_long {
                self.line.extend_from_slice(text);
            }
            if ends {
                if !self.too_long && is_counted_request(&self.line) {
                    running.arrive();
                }
                self.line.clear();
                self.too_long = false;
            }
        }
    }
}

/// One running call; it counts as done when it is dropped.
pub struct RunningGuard(Arc<AtomicUsize>);

impl Drop for RunningGuard {
    fn drop(&mut self) {
        self.0.fetch_sub(1, Ordering::SeqCst);
    }
}

/// A reader that reports its end only when no call runs any more.
pub struct AfterCalls<R> {
    inner: R,
    running: Running,
    wait: Option<Pin<Box<Sleep>>>,
    limit: Duration,
    ended: Option<Instant>,
    arrivals: Arrivals,
}

impl<R> AfterCalls<R> {
    /// Wraps `inner`; the end waits at most [`DRAIN_MAX_MS`].
    pub fn new(inner: R, running: Running) -> Self {
        Self::with_limit(inner, running, Duration::from_millis(DRAIN_MAX_MS))
    }

    /// Wraps `inner`; the end waits at most `limit` for the calls that run.
    pub fn with_limit(inner: R, running: Running, limit: Duration) -> Self {
        Self {
            inner,
            running,
            wait: None,
            limit,
            ended: None,
            arrivals: Arrivals::default(),
        }
    }
}

impl<R> AfterCalls<R> {
    /// Whether the input ended longer ago than the limit allows.
    fn over_limit(&mut self) -> bool {
        self.ended.get_or_insert_with(Instant::now).elapsed() >= self.limit
    }
}

impl<R: AsyncRead + Unpin> AsyncRead for AfterCalls<R> {
    fn poll_read(
        mut self: Pin<&mut Self>,
        cx: &mut Context<'_>,
        buf: &mut ReadBuf<'_>,
    ) -> Poll<io::Result<()>> {
        let this = &mut *self;
        if let Some(wait) = this.wait.as_mut() {
            if wait.as_mut().poll(cx).is_pending() {
                return Poll::Pending;
            }
            this.wait = None;
            if this.running.count() == 0 || this.over_limit() {
                return Poll::Ready(Ok(()));
            }
        }
        let before = buf.filled().len();
        match Pin::new(&mut this.inner).poll_read(cx, buf) {
            Poll::Ready(Ok(()))
                if buf.filled().len() == before
                    && this.running.count() > 0
                    && !this.over_limit() =>
            {
                let mut wait = Box::pin(sleep(Duration::from_millis(DRAIN_POLL_MS)));
                if wait.as_mut().poll(cx).is_ready() {
                    cx.waker().wake_by_ref();
                } else {
                    this.wait = Some(wait);
                }
                Poll::Pending
            }
            Poll::Ready(Ok(())) => {
                let passed = buf.filled().get(before..).unwrap_or_default();
                this.arrivals.see(passed, &this.running);
                Poll::Ready(Ok(()))
            }
            other => other,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use tokio::io::{AsyncReadExt, AsyncWriteExt, duplex};
    use tokio::time::timeout;

    const WAIT_MS: u64 = 150;
    const LIMIT_MS: u64 = 2_000;
    const BYTES: usize = 8;

    async fn finished(reader: &mut AfterCalls<tokio::io::DuplexStream>, wait: u64) -> bool {
        let mut rest = Vec::new();
        timeout(Duration::from_millis(wait), reader.read_to_end(&mut rest))
            .await
            .is_ok()
    }

    #[tokio::test]
    async fn the_end_waits_for_a_running_call() {
        let (mut writer, reader) = duplex(BYTES);
        let running = Running::default();
        let mut reader = AfterCalls::new(reader, running.clone());
        let call = running.begin();
        writer.shutdown().await.unwrap();
        assert!(!finished(&mut reader, WAIT_MS).await);
        drop(call);
        assert!(finished(&mut reader, LIMIT_MS).await);
    }

    #[tokio::test]
    async fn the_end_comes_after_the_limit_although_a_call_runs() {
        let (mut writer, reader) = duplex(BYTES);
        let running = Running::default();
        let mut reader =
            AfterCalls::with_limit(reader, running.clone(), Duration::from_millis(WAIT_MS));
        let _call = running.begin();
        writer.shutdown().await.unwrap();
        assert!(finished(&mut reader, LIMIT_MS).await);
    }

    const REQUEST: &[u8] =
        b"{\"jsonrpc\":\"2.0\",\"id\":3,\"method\":\"tools/call\",\"params\":{}}\n";

    /// A reader whose input held one request and then ended; the request is read already.
    async fn request_then_end(running: Running) -> (Running, AfterCalls<tokio::io::DuplexStream>) {
        let (mut writer, reader) = duplex(REQUEST.len() * 2);
        let mut reader = AfterCalls::new(reader, running.clone());
        writer.write_all(REQUEST).await.unwrap();
        writer.shutdown().await.unwrap();
        let mut line = vec![0_u8; REQUEST.len()];
        reader.read_exact(&mut line).await.unwrap();
        (running, reader)
    }

    #[tokio::test]
    async fn a_request_is_counted_at_its_arrival_before_its_handler_starts() {
        let (running, mut reader) = request_then_end(Running::default()).await;
        assert_eq!(running.count(), 1, "counted before any handler runs");
        // The handler starts late; the end of the input must not be reported before it is done.
        assert!(!finished(&mut reader, WAIT_MS).await);
        let call = running.begin();
        assert_eq!(running.count(), 1, "the handler takes over the count");
        assert!(!finished(&mut reader, WAIT_MS).await);
        drop(call);
        assert!(finished(&mut reader, LIMIT_MS).await);
    }

    #[tokio::test]
    async fn a_request_that_no_handler_takes_up_stops_counting_after_the_grace() {
        let running = Running::with_grace(Duration::from_millis(WAIT_MS));
        let (running, mut reader) = request_then_end(running).await;
        assert!(finished(&mut reader, LIMIT_MS).await);
        assert_eq!(running.count(), 0);
    }

    #[tokio::test]
    async fn other_lines_and_lines_in_pieces_are_read_right() {
        let running = Running::default();
        let mut arrivals = Arrivals::default();
        arrivals.see(b"{\"method\":\"notifications/initialized\"}\n", &running);
        arrivals.see(b"not json\n", &running);
        assert_eq!(running.count(), 0);
        let (first, second) = REQUEST.split_at(REQUEST.len() / 2);
        arrivals.see(first, &running);
        assert_eq!(running.count(), 0, "the line is not complete");
        arrivals.see(second, &running);
        assert_eq!(running.count(), 1);
    }

    #[tokio::test]
    async fn the_end_comes_at_once_without_a_call() {
        let (mut writer, reader) = duplex(BYTES);
        let mut reader = AfterCalls::new(reader, Running::default());
        writer.shutdown().await.unwrap();
        assert!(finished(&mut reader, LIMIT_MS).await);
    }

    #[tokio::test]
    async fn bytes_pass_while_a_call_runs() {
        let (mut writer, reader) = duplex(BYTES);
        let running = Running::default();
        let mut reader = AfterCalls::new(reader, running.clone());
        let _call = running.begin();
        writer.write_all(b"x").await.unwrap();
        let mut byte = [0_u8; 1];
        reader.read_exact(&mut byte).await.unwrap();
        assert_eq!(&byte, b"x");
        assert_eq!(running.count(), 1);
    }
}
