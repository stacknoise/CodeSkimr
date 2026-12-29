//! The event stream (blueprint 10.3): domain events as JSON text messages over a WebSocket.

use std::collections::VecDeque;
use std::sync::Arc;
use std::sync::mpsc::RecvTimeoutError;
use std::thread;
use std::time::Duration;

use axum::body::Bytes;
use axum::extract::State;
use axum::extract::ws::{CloseFrame, Message, WebSocket, WebSocketUpgrade, close_code};
use axum::response::{IntoResponse, Response};
use codeskimr_application::access;
use codeskimr_application::events::{
    AlertsChanged, Event, EventBus, FilesChanged, JobChanged, JobProgressed, Level2Finished,
    Level2Progressed, Level2Started, ScanProgressed, ScanStopped, SnapshotCreated, StopReason,
    Subscription,
};
use codeskimr_application::stage::PersistStep;
use codeskimr_codes::ErrorCode;
use codeskimr_domain::Permission;
use serde::Serialize;
use tokio::sync::mpsc::{Receiver, Sender, channel};
use tokio::sync::{OwnedSemaphorePermit, watch};
use tokio::time::{Instant, timeout};

use crate::consts::{
    EVENT_BUFFER, EVENT_POLL, EVENT_THREAD_NAME, MAX_SOCKET_MESSAGE_BYTES, REASON_CANCELLED,
    REASON_FAILED, SOCKET_CLOSE_REASON, SOCKET_IDLE_LIMIT, SOCKET_PING_INTERVAL,
    SOCKET_SEND_TIMEOUT, SOCKET_SLOW_BUDGET, SOCKET_SLOW_SEND,
};
use crate::error::Failure;
use crate::state::AppState;

/// Whether `value` is zero, so that a field without a meaning is left out of the JSON.
#[allow(clippy::trivially_copy_pass_by_ref)] // the signature serde's `skip_serializing_if` needs
const fn is_zero(value: &u32) -> bool {
    *value == 0
}

/// One event as it goes over the wire. Only ids, counts and registered codes: no names, no paths
/// and no source text, so a stream needs no more than the `read` permission.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum WireEvent {
    /// A stage of a scan advanced.
    ScanProgressed {
        /// Project being scanned.
        project: u64,
        /// Label of the stage.
        stage: &'static str,
        /// Units finished.
        done: u32,
        /// Units in total, zero if unknown.
        total: u32,
        /// Milliseconds since the stage started.
        elapsed_ms: u64,
        /// Label of the step of writing the snapshot, while the stage `persist` is in one.
        #[serde(skip_serializing_if = "Option::is_none")]
        step: Option<&'static str>,
        /// Place of that step in the write, counted from one; zero without a step.
        #[serde(skip_serializing_if = "is_zero")]
        step_number: u32,
        /// How many steps a write has at most; zero without a step.
        #[serde(skip_serializing_if = "is_zero")]
        steps: u32,
    },
    /// A snapshot was written.
    SnapshotCreated {
        /// Owning project.
        project: u64,
        /// The new snapshot.
        snapshot: u64,
        /// Milliseconds that loading language packs took during the scan.
        pack_load_ms: u64,
        /// Whether the scan found no file changed and only confirmed the snapshot.
        unchanged: bool,
        /// Whether the snapshot is a base scan that is kept apart from the history (ADR 0305);
        /// left out otherwise.
        #[serde(skip_serializing_if = "std::ops::Not::not")]
        base: bool,
    },
    /// Files changed on disk.
    FilesChanged {
        /// Project whose files changed.
        project: u64,
        /// Number of changed files.
        files: u32,
        /// Events were lost; scan the whole folder.
        rescan: bool,
    },
    /// A scan ended without a snapshot.
    ScanStopped {
        /// Project that was scanned.
        project: u64,
        /// `cancelled` or `failed`.
        reason: &'static str,
        /// The code of the failure, if it failed.
        code: Option<&'static str>,
    },
    /// The alert list of a project changed (ADR 0068). It carries the project and a count, never a
    /// symbol or a text: events are not filtered per user.
    AlertsChanged {
        /// Project whose alerts changed.
        project: u64,
        /// Number of open alerts of the project now.
        open: u32,
    },
    /// A level 2 run started (ADR 0123).
    Level2Started {
        /// Project whose run it is.
        project: u64,
    },
    /// A level 2 run works on a language (ADR 0072). Ids and labels only.
    Level2Progressed {
        /// Project whose run it is.
        project: u64,
        /// Id of the language.
        language: String,
        /// `level2_running` or `level2_importing`.
        stage: &'static str,
    },
    /// A job started, ended or was lost (ADR 0120, 0123). Ids and labels only; the progress of a
    /// scan is an ordinary `scan_progressed`.
    JobChanged {
        /// The id of the job: `r<n>` for a row of the job register, `s<n>` for one of the server.
        job: String,
        /// What the job does: `scan`, `level2`, `stats` or `export`.
        kind: &'static str,
        /// The project the job works on.
        project: u64,
        /// The channel that started it: `browser`, `terminal`, `watch` or `mcp`.
        origin: &'static str,
        /// `waiting`, `running`, `finished`, `failed`, `cancelled`, `skipped` or `lost`.
        status: &'static str,
        /// The code of the failure, if it failed.
        #[serde(skip_serializing_if = "Option::is_none")]
        code: Option<&'static str>,
        /// The snapshot a finished scan wrote or confirmed.
        #[serde(skip_serializing_if = "Option::is_none")]
        snapshot: Option<u64>,
    },
    /// A job that has no event of its own advanced (ADR 0123): statistics and export.
    JobProgressed {
        /// The id of the job, as in `job_changed`.
        job: String,
        /// Units done.
        done: u32,
        /// Units in total; zero while that is not known.
        total: u32,
    },
    /// A level 2 run ended, in any way (ADR 0072).
    Level2Finished {
        /// Project whose run it was.
        project: u64,
        /// The snapshot it worked on.
        snapshot: u64,
        /// Languages that were checked.
        checked: u32,
        /// Languages that were skipped.
        skipped: u32,
        /// Languages whose run failed.
        failed: u32,
        /// Why the run did not start, if it was refused as a whole.
        #[serde(skip_serializing_if = "Option::is_none")]
        reason: Option<&'static str>,
    },
}

impl WireEvent {
    /// The wire form of an event.
    #[must_use]
    pub fn of(event: &Event) -> Self {
        match event {
            Event::ScanProgressed(progressed) => Self::scan_progressed(progressed),
            Event::SnapshotCreated(created) => Self::snapshot_created(created),
            Event::FilesChanged(FilesChanged {
                project,
                files,
                rescan,
            }) => Self::FilesChanged {
                project: project.get(),
                files: *files,
                rescan: *rescan,
            },
            Event::ScanStopped(stopped) => Self::stopped(stopped),
            Event::AlertsChanged(AlertsChanged { project, open }) => Self::AlertsChanged {
                project: project.get(),
                open: *open,
            },
            Event::Level2Started(started) => Self::level2_started(*started),
            Event::Level2Progressed(progress) => Self::level2_progressed(progress),
            Event::Level2Finished(done) => Self::level2_finished(done),
            Event::JobChanged(changed) => Self::job_changed(changed),
            Event::JobProgressed(progressed) => Self::job_progressed(progressed),
        }
    }

    fn scan_progressed(progressed: &ScanProgressed) -> Self {
        let ScanProgressed {
            project,
            stage,
            done,
            total,
            elapsed_ms,
            step,
        } = progressed;
        Self::ScanProgressed {
            project: project.get(),
            stage: stage.label(),
            done: *done,
            total: *total,
            elapsed_ms: *elapsed_ms,
            step: step.map(PersistStep::label),
            step_number: step.map_or(0, PersistStep::number),
            steps: step.map_or(0, |_| PersistStep::count()),
        }
    }

    fn job_progressed(progressed: &JobProgressed) -> Self {
        Self::JobProgressed {
            job: progressed.job.to_string(),
            done: progressed.done,
            total: progressed.total,
        }
    }

    fn job_changed(changed: &JobChanged) -> Self {
        Self::JobChanged {
            job: changed.job.to_string(),
            kind: changed.kind.label(),
            project: changed.project.get(),
            origin: changed.origin.label(),
            status: changed.status.label(),
            code: changed.code.map(ErrorCode::id),
            snapshot: changed.snapshot.map(codeskimr_domain::SnapshotId::get),
        }
    }

    fn level2_started(started: Level2Started) -> Self {
        Self::Level2Started {
            project: started.project.get(),
        }
    }

    fn level2_progressed(progress: &Level2Progressed) -> Self {
        Self::Level2Progressed {
            project: progress.project.get(),
            language: progress.language.to_string(),
            stage: progress.stage.label(),
        }
    }

    fn level2_finished(done: &Level2Finished) -> Self {
        Self::Level2Finished {
            project: done.project.get(),
            snapshot: done.snapshot.get(),
            checked: done.checked,
            skipped: done.skipped,
            failed: done.failed,
            reason: done.reason.map(codeskimr_domain::SkipReason::label),
        }
    }

    /// The wire form of a created snapshot, with the pack load time in milliseconds.
    fn snapshot_created(created: &SnapshotCreated) -> Self {
        Self::SnapshotCreated {
            project: created.snapshot.project.get(),
            snapshot: created.snapshot.id.get(),
            pack_load_ms: u64::try_from(created.pack_load.as_millis()).unwrap_or(u64::MAX),
            unchanged: created.unchanged,
            base: created.base,
        }
    }

    fn stopped(stopped: &ScanStopped) -> Self {
        let (reason, code): (_, Option<ErrorCode>) = match stopped.reason {
            StopReason::Cancelled => (REASON_CANCELLED, None),
            StopReason::Failed(code) => (REASON_FAILED, Some(code)),
        };
        Self::ScanStopped {
            project: stopped.project.get(),
            reason,
            code: code.map(ErrorCode::id),
        }
    }
}

/// Starts carrying every event of `bus` into a bounded channel of the async runtime. The thread
/// ends when the receiving end is dropped, or when the channel is full: a client that does not
/// keep up loses its stream instead of making the server hold more and more events.
fn bridge(bus: &EventBus) -> Option<Receiver<Event>> {
    let (sender, receiver) = channel(EVENT_BUFFER);
    let subscription = bus.subscribe();
    thread::Builder::new()
        .name(EVENT_THREAD_NAME.to_owned())
        .spawn(move || forward(&subscription, &sender))
        .ok()
        .map(|_| receiver)
}

fn forward(subscription: &Subscription, sender: &Sender<Event>) {
    loop {
        let gone = match subscription.recv_timeout(EVENT_POLL) {
            Ok(event) => sender.try_send(event).is_err(),
            Err(RecvTimeoutError::Timeout) => sender.is_closed(),
            Err(RecvTimeoutError::Disconnected) => true,
        };
        if gone {
            return;
        }
    }
}

/// `GET /api/v1/events`: upgrades to a WebSocket that streams the events from now on.
///
/// The `Origin` check of the guard has passed already. No token is read from the URL; the stream
/// is read-only and needs the `read` permission only. At most `MAX_EVENT_STREAMS` streams run at
/// once; one more gets `API-502`.
pub async fn stream(State(app): State<AppState>, upgrade: WebSocketUpgrade) -> Response {
    if let Err(error) = access::require(&app.principal, Permission::Read) {
        return Failure(error).into_response();
    }
    let Ok(slot) = Arc::clone(&app.streams).try_acquire_owned() else {
        return Failure::code(ErrorCode::ServerBusy).into_response();
    };
    let stop = app.stop.clone();
    // Subscribe first, then look at the running scans: an event may then arrive twice but is
    // never lost between the two.
    let Some(events) = bridge(&app.events) else {
        return Failure::code(ErrorCode::UnexpectedInternalError).into_response();
    };
    let replay = replay(&app.events);
    upgrade
        .max_message_size(MAX_SOCKET_MESSAGE_BYTES)
        .on_upgrade(move |socket| pump(socket, (replay, events), slot, stop))
}

/// The last report of each stage of each scan that runs now, as events: a client that connects
/// in the middle of a scan (a page that was reloaded) learns how far it has come.
fn replay(bus: &EventBus) -> VecDeque<Event> {
    bus.running_scans()
        .into_iter()
        .map(Event::ScanProgressed)
        .collect()
}

/// When the client was last heard and last pinged.
struct Liveness {
    heard: Instant,
    pinged: Instant,
}

/// Sends events until the client goes away, falls too far behind or the bus ends. What the client
/// sends is ignored, but an idle client is pinged and must answer.
///
/// While no event comes, the socket is looked at every `EVENT_POLL`, so a client that left is
/// noticed without waiting for the next event. The slot is given back when the stream ends.
async fn pump(
    mut socket: WebSocket,
    (mut replay, mut events): (VecDeque<Event>, Receiver<Event>),
    slot: OwnedSemaphorePermit,
    stop: watch::Receiver<()>,
) {
    let mut live = Liveness {
        heard: Instant::now(),
        pinged: Instant::now(),
    };
    let mut waits = SlowSends::default();
    loop {
        if stop.has_changed().unwrap_or(true) {
            close(&mut socket, close_code::AWAY).await;
            break;
        }
        let next = match replay.pop_front() {
            Some(event) => Ok(Some(event)),
            None => timeout(EVENT_POLL, events.recv()).await,
        };
        match next {
            Ok(Some(event)) => {
                let Ok(text) = serde_json::to_string(&WireEvent::of(&event)) else {
                    continue;
                };
                if !send_within(&mut socket, Message::Text(text.into()), &mut waits).await {
                    break;
                }
            }
            Ok(None) => {
                close(&mut socket, close_code::AGAIN).await;
                break;
            }
            Err(_) if !keep_alive(&mut socket, &mut live).await => break,
            Err(_) => {}
        }
    }
    drop(slot);
}

/// Ends the stream with a close frame of `code`.
async fn close(socket: &mut WebSocket, code: u16) {
    let frame = CloseFrame {
        code,
        reason: SOCKET_CLOSE_REASON.into(),
    };
    send(socket, Message::Close(Some(frame))).await;
}

/// Sends `message`; false if the client failed or took longer than `SOCKET_SEND_TIMEOUT`.
async fn send(socket: &mut WebSocket, message: Message) -> bool {
    matches!(
        timeout(SOCKET_SEND_TIMEOUT, socket.send(message)).await,
        Ok(Ok(()))
    )
}

/// Where messages of a stream go; the socket in the server, a stand-in in the tests.
trait Outgoing {
    /// Sends `message`; false if the client failed or was too slow for one send.
    async fn push(&mut self, message: Message) -> bool;
}

impl Outgoing for WebSocket {
    async fn push(&mut self, message: Message) -> bool {
        send(self, message).await
    }
}

/// Sends `message`, but returns false once the slow sends of the stream have used up their
/// budget (or this one failed).
async fn send_within(out: &mut impl Outgoing, message: Message, slow: &mut SlowSends) -> bool {
    let started = Instant::now();
    let sent = out.push(message).await;
    slow.add(started.elapsed());
    sent && !slow.exhausted()
}

/// The time one stream has spent in sends that took longer than `SOCKET_SLOW_SEND`.
#[derive(Default)]
struct SlowSends {
    spent: Duration,
}

impl SlowSends {
    /// Counts one send of `took` against the budget if it was slow.
    fn add(&mut self, took: Duration) {
        if took > SOCKET_SLOW_SEND {
            self.spent += took;
        }
    }

    fn exhausted(&self) -> bool {
        self.spent > SOCKET_SLOW_BUDGET
    }
}

/// Looks at the socket once without waiting and pings it when it has been quiet. False if the
/// client left, failed or has not been heard for `SOCKET_IDLE_LIMIT`.
async fn keep_alive(socket: &mut WebSocket, live: &mut Liveness) -> bool {
    match timeout(Duration::ZERO, socket.recv()).await {
        Ok(None | Some(Err(_) | Ok(Message::Close(_)))) => return false,
        Ok(Some(Ok(_))) => live.heard = Instant::now(),
        Err(_) => {}
    }
    if live.heard.elapsed() > SOCKET_IDLE_LIMIT {
        return false;
    }
    if live.pinged.elapsed() < SOCKET_PING_INTERVAL {
        return true;
    }
    live.pinged = Instant::now();
    send(socket, Message::Ping(Bytes::new())).await
}

#[cfg(test)]
mod tests {
    use codeskimr_domain::ProjectId;

    use super::*;

    fn created(base: bool) -> String {
        let snapshot = codeskimr_domain::Snapshot {
            id: codeskimr_domain::SnapshotId::new(3),
            project: ProjectId::new(1),
            commit: None,
            created: codeskimr_domain::Timestamp(1),
            mode: codeskimr_domain::ScanMode::Full,
            stats: codeskimr_domain::SnapshotStats::default(),
        };
        let event = Event::SnapshotCreated(SnapshotCreated {
            snapshot,
            pack_load: Duration::ZERO,
            unchanged: false,
            base,
        });
        serde_json::to_string(&WireEvent::of(&event)).unwrap()
    }

    #[test]
    fn the_end_event_says_base_only_for_a_base_scan() {
        assert!(created(true).contains("\"base\":true"));
        assert!(!created(false).contains("base"));
    }

    /// A client that takes `delay` for every message, a little less than the send timeout.
    struct Slow {
        delay: Duration,
        sent: usize,
    }

    impl Outgoing for Slow {
        async fn push(&mut self, _: Message) -> bool {
            tokio::time::sleep(self.delay).await;
            self.sent += 1;
            true
        }
    }

    #[tokio::test(start_paused = true)]
    async fn a_client_that_always_beats_the_send_timeout_is_dropped_by_the_budget() {
        let mut client = Slow {
            delay: Duration::from_secs(9),
            sent: usize::default(),
        };
        let mut slow = SlowSends::default();
        while send_within(&mut client, Message::Text("x".into()), &mut slow).await {}
        let spent = client.delay * u32::try_from(client.sent).unwrap();
        assert!(spent > SOCKET_SLOW_BUDGET, "dropped too early: {spent:?}");
        assert!(
            spent <= SOCKET_SLOW_BUDGET + client.delay,
            "dropped too late: {spent:?}"
        );
    }

    #[tokio::test(start_paused = true)]
    async fn a_prompt_client_is_never_dropped_by_the_budget() {
        let mut client = Slow {
            delay: Duration::from_millis(1),
            sent: usize::default(),
        };
        let mut slow = SlowSends::default();
        for _ in 0..1000 {
            assert!(send_within(&mut client, Message::Text("x".into()), &mut slow).await);
        }
    }

    #[test]
    fn only_slow_sends_use_up_the_budget_and_enough_of_them_end_the_stream() {
        let mut slow = SlowSends::default();
        for _ in 0..10_000 {
            slow.add(SOCKET_SLOW_SEND);
        }
        assert!(!slow.exhausted(), "fast sends cost nothing");
        slow.add(SOCKET_SEND_TIMEOUT);
        slow.add(SOCKET_SEND_TIMEOUT);
        assert!(!slow.exhausted());
        slow.add(SOCKET_SEND_TIMEOUT);
        slow.add(SOCKET_SLOW_SEND + Duration::from_millis(1));
        assert!(slow.exhausted());
    }

    fn changed(id: u64) -> Event {
        Event::FilesChanged(FilesChanged {
            project: ProjectId::new(id),
            files: 1,
            rescan: false,
        })
    }

    #[tokio::test]
    async fn a_client_that_does_not_read_loses_its_stream_after_the_buffer_is_full() {
        let bus = EventBus::new();
        let mut events = bridge(&bus).unwrap();
        for id in 0..2 * EVENT_BUFFER as u64 {
            bus.publish(&changed(id));
        }
        while events.len() < EVENT_BUFFER {
            tokio::time::sleep(Duration::from_millis(10)).await;
        }
        // The forwarding thread meets the full buffer with the next event and ends.
        tokio::time::sleep(EVENT_POLL).await;
        let mut received = 0_usize;
        while timeout(Duration::from_secs(5), events.recv())
            .await
            .unwrap()
            .is_some()
        {
            received += 1;
        }
        assert_eq!(
            received, EVENT_BUFFER,
            "the buffer holds no more than its size"
        );
    }
}
