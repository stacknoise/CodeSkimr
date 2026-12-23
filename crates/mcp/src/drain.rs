//! The end of the input waits for the calls that still run (issue 2119).
//!
//! The protocol library gives the answers a fixed time after the end of the input and drops
//! what is not done by then. A call that takes longer would get no answer and no row in the
//! MCP log. [`AfterCalls`] reports the end of the input only when no call runs any more, so
//! that the library finds nothing left to wait for.

use std::future::Future;
use std::io;
use std::pin::Pin;
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::task::{Context, Poll};
use std::time::{Duration, Instant};

use tokio::io::{AsyncRead, ReadBuf};
use tokio::time::{Sleep, sleep};

use crate::consts::{DRAIN_MAX_MS, DRAIN_POLL_MS};

/// How many calls run right now.
#[derive(Clone, Default)]
pub struct Running(Arc<AtomicUsize>);

impl Running {
    /// Counts one more call until the returned guard is dropped.
    pub fn begin(&self) -> RunningGuard {
        self.0.fetch_add(1, Ordering::SeqCst);
        RunningGuard(Arc::clone(&self.0))
    }

    /// The number of calls that run.
    #[must_use]
    pub fn count(&self) -> usize {
        self.0.load(Ordering::SeqCst)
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
