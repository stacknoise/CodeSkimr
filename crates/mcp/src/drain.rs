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
use std::time::Duration;

use tokio::io::{AsyncRead, ReadBuf};
use tokio::time::{Sleep, sleep};

use crate::consts::DRAIN_POLL_MS;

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
}

impl<R> AfterCalls<R> {
    /// Wraps `inner`.
    pub fn new(inner: R, running: Running) -> Self {
        Self {
            inner,
            running,
            wait: None,
        }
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
            if this.running.count() == 0 {
                return Poll::Ready(Ok(()));
            }
        }
        let before = buf.filled().len();
        match Pin::new(&mut this.inner).poll_read(cx, buf) {
            Poll::Ready(Ok(())) if buf.filled().len() == before && this.running.count() > 0 => {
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
