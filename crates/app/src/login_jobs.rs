//! Sign-ins with the OAuth device flow that the UI starts (ADR 0124, gap C of ADR 0092).
//!
//! `codeskimr credential login` blocks the terminal until the user has approved the code. The UI
//! cannot block a request that long, so the flow runs on its own thread: the start answers as
//! soon as the platform has given the code, and the page asks for the state until it ends. The
//! code and the page are no secrets and are shown; the token goes from the flow straight into the
//! credential store (with its refresh entry) and is never part of a state, an answer or a log line.

use std::collections::BTreeMap;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::time::{Duration, Instant};

use codeskimr_application::error::CodedError;
use codeskimr_codes::{Coded, ErrorCode};
use codeskimr_domain::CredentialId;
use codeskimr_secrets::{DeviceFlow, Prompt, Provider};
use serde::Serialize;

use crate::consts::{
    LOG_LOGIN_ENDED, LOG_LOGIN_OUTCOME_DONE, LOG_LOGIN_OUTCOME_FAILED, LOGIN_ANNOUNCE_TIMEOUT,
    LOGIN_MAX_ACTIVE, LOGIN_THREAD_NAME,
};
use crate::refresh::{self, Link};
use crate::wiring::Secrets;

/// Everything a sign-in needs. The host is already checked by the command.
pub struct LoginRequest {
    /// The name the credential is stored under.
    pub id: CredentialId,
    /// The platform.
    pub provider: Provider,
    /// The application id of the device flow, kept to renew the token later.
    pub client_id: String,
    /// The host of a self-managed installation.
    pub host: Option<String>,
    /// The flow built from the three above.
    pub flow: DeviceFlow,
}

/// Where a sign-in stands.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum LoginState {
    /// The code is shown and the platform waits for the user.
    Waiting,
    /// The token is stored.
    Done,
    /// The sign-in failed, was denied or the code expired.
    Failed,
    /// The user stopped it.
    Cancelled,
}

/// One sign-in as the page sees it. Nothing in it is a secret.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct LoginRow {
    /// The name of the credential.
    pub id: String,
    /// Where it stands.
    pub state: LoginState,
    /// The code to enter, while waiting.
    pub user_code: Option<String>,
    /// The page to enter it on, while waiting.
    pub verification_uri: Option<String>,
    /// Seconds until the code expires, while waiting.
    pub remaining_secs: Option<u64>,
    /// The error code of a failure, for example `NET-601`.
    pub error: Option<String>,
}

enum Phase {
    Starting,
    Waiting { prompt: Prompt, since: Instant },
    Done,
    Failed(ErrorCode),
    Cancelled,
}

struct Job {
    generation: u64,
    cancel: Arc<AtomicBool>,
    phase: Phase,
}

impl Job {
    const fn active(&self) -> bool {
        matches!(self.phase, Phase::Starting | Phase::Waiting { .. })
    }
}

#[derive(Default)]
struct Inner {
    next: u64,
    jobs: BTreeMap<String, Job>,
}

/// The sign-ins of this process, by credential name: at most one per name.
pub struct LoginJobs {
    inner: Mutex<Inner>,
    pause: fn(Duration),
}

impl LoginJobs {
    /// A registry whose flows sleep between two polls.
    #[must_use]
    pub fn new() -> Arc<Self> {
        Self::with_pause(std::thread::sleep)
    }

    /// A registry with another way to pause between two polls (tests do not sleep).
    #[must_use]
    pub fn with_pause(pause: fn(Duration)) -> Arc<Self> {
        Arc::new(Self {
            inner: Mutex::default(),
            pause,
        })
    }

    fn lock(&self) -> MutexGuard<'_, Inner> {
        self.inner.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// Starts a sign-in and returns once the platform has given the code.
    ///
    /// # Errors
    /// - `API-101` if the name already has a sign-in waiting or too many are waiting.
    /// - `NET-601` if the platform gives no code.
    pub fn start(
        self: &Arc<Self>,
        secrets: &Arc<Secrets>,
        request: LoginRequest,
    ) -> Result<LoginRow, CodedError> {
        let name = request.id.to_string();
        let (generation, cancel) = self.reserve(&name)?;
        let (announced, told) = mpsc::channel();
        let (jobs, store) = (Arc::clone(self), Arc::clone(secrets));
        let ticket = Ticket {
            name: name.clone(),
            generation,
            cancel: Arc::clone(&cancel),
        };
        let spawned = std::thread::Builder::new()
            .name(LOGIN_THREAD_NAME.to_owned())
            .spawn(move || jobs.run(&store, &request, &ticket, &announced));
        if spawned.is_ok() && told.recv_timeout(LOGIN_ANNOUNCE_TIMEOUT).is_ok() {
            return self.row_of(&name);
        }
        cancel.store(true, Ordering::SeqCst);
        self.lock().jobs.remove(&name);
        Err(CodedError::new(ErrorCode::OauthFlowFailed))
    }

    /// The sign-ins in the order of their names.
    #[must_use]
    pub fn rows(&self) -> Vec<LoginRow> {
        self.lock()
            .jobs
            .iter()
            .map(|(name, job)| row(name, job))
            .collect()
    }

    /// Stops the sign-in of `name` that waits, or forgets one that has ended. Nothing happens for
    /// an unknown name.
    pub fn cancel(&self, name: &str) {
        let mut inner = self.lock();
        let Some(job) = inner.jobs.get_mut(name) else {
            return;
        };
        if job.active() {
            job.cancel.store(true, Ordering::SeqCst);
            job.phase = Phase::Cancelled;
        } else {
            inner.jobs.remove(name);
        }
    }

    fn row_of(&self, name: &str) -> Result<LoginRow, CodedError> {
        let inner = self.lock();
        let job = inner
            .jobs
            .get(name)
            .ok_or_else(|| CodedError::new(ErrorCode::OauthFlowFailed))?;
        Ok(row(name, job))
    }

    fn reserve(&self, name: &str) -> Result<(u64, Arc<AtomicBool>), CodedError> {
        let mut inner = self.lock();
        let active = inner.jobs.values().filter(|job| job.active()).count();
        let busy = inner.jobs.get(name).is_some_and(Job::active);
        if busy || active >= LOGIN_MAX_ACTIVE {
            return Err(CodedError::new(ErrorCode::RequestInvalid));
        }
        inner.next += 1;
        let generation = inner.next;
        let cancel = Arc::new(AtomicBool::new(false));
        inner.jobs.insert(
            name.to_owned(),
            Job {
                generation,
                cancel: Arc::clone(&cancel),
                phase: Phase::Starting,
            },
        );
        Ok((generation, cancel))
    }

    /// The body of the thread: signs in, then stores the token if nobody cancelled meanwhile.
    fn run(
        &self,
        secrets: &Secrets,
        request: &LoginRequest,
        ticket: &Ticket,
        announced: &mpsc::Sender<()>,
    ) {
        let outcome = request.flow.sign_in_until(
            |prompt| {
                let phase = Phase::Waiting {
                    prompt: prompt.clone(),
                    since: Instant::now(),
                };
                self.set(ticket, phase);
                let _ = announced.send(());
            },
            |pause| (self.pause)(pause),
            || ticket.cancel.load(Ordering::SeqCst),
        );
        let ended = match outcome {
            Ok(signed) => {
                let link = Link {
                    provider: request.provider,
                    client_id: &request.client_id,
                    host: request.host.as_deref(),
                };
                // The check and the write happen under the lock: a cancel that came first wins.
                let mut inner = self.lock();
                if !still_ours(&inner, ticket) {
                    return;
                }
                let saved = refresh::save(secrets, &request.id, signed, &link);
                let phase = saved.map_or_else(|e| Phase::Failed(e.code()), |()| Phase::Done);
                end(&mut inner, ticket, phase)
            }
            Err(_) => self.set(ticket, Phase::Failed(ErrorCode::OauthFlowFailed)),
        };
        if let Some(outcome) = ended {
            tracing::info!(event = LOG_LOGIN_ENDED, credential = %ticket.name, outcome);
        }
    }

    fn set(&self, ticket: &Ticket, phase: Phase) -> Option<&'static str> {
        end(&mut self.lock(), ticket, phase)
    }
}

/// Which sign-in a thread belongs to: the name, and the run, because a name can be started again.
struct Ticket {
    name: String,
    generation: u64,
    cancel: Arc<AtomicBool>,
}

fn still_ours(inner: &Inner, ticket: &Ticket) -> bool {
    inner.jobs.get(&ticket.name).is_some_and(|job| {
        job.generation == ticket.generation && !matches!(job.phase, Phase::Cancelled)
    })
}

/// Records `phase` for the sign-in of `ticket` unless it was cancelled, forgotten or replaced.
/// Returns the word for the log when the phase is a final one.
fn end(inner: &mut Inner, ticket: &Ticket, phase: Phase) -> Option<&'static str> {
    if !still_ours(inner, ticket) {
        return None;
    }
    let word = match phase {
        Phase::Done => Some(LOG_LOGIN_OUTCOME_DONE),
        Phase::Failed(_) => Some(LOG_LOGIN_OUTCOME_FAILED),
        Phase::Starting | Phase::Waiting { .. } | Phase::Cancelled => None,
    };
    inner.jobs.get_mut(&ticket.name)?.phase = phase;
    word
}

fn row(name: &str, job: &Job) -> LoginRow {
    let mut row = LoginRow {
        id: name.to_owned(),
        state: LoginState::Waiting,
        user_code: None,
        verification_uri: None,
        remaining_secs: None,
        error: None,
    };
    match &job.phase {
        Phase::Starting => {}
        Phase::Waiting { prompt, since } => {
            row.user_code = Some(prompt.user_code.clone());
            row.verification_uri = Some(prompt.verification_uri.clone());
            let left = Duration::from_secs(prompt.expires_in_secs).saturating_sub(since.elapsed());
            row.remaining_secs = Some(left.as_secs());
        }
        Phase::Done => row.state = LoginState::Done,
        Phase::Cancelled => row.state = LoginState::Cancelled,
        Phase::Failed(code) => {
            row.state = LoginState::Failed;
            row.error = Some(code.id().to_owned());
        }
    }
    row
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use codeskimr_application::ports::CredentialStore;
    use codeskimr_secrets::Provider;

    use super::*;
    use crate::memory_keystore;
    use crate::oauth_stub;

    const DEVICE_ANSWER: &str = r#"{"device_code":"d","user_code":"WDJB-MJHT","verification_uri":"https://example.com/d","expires_in":900,"interval":1}"#;
    const PENDING_ANSWER: &str = r#"{"error":"authorization_pending"}"#;
    const DENIED_ANSWER: &str = r#"{"error":"access_denied"}"#;
    const TOKEN_ANSWER: &str =
        r#"{"access_token":"CANARY-access-1","refresh_token":"CANARY-refresh-1"}"#;

    fn jobs() -> Arc<LoginJobs> {
        LoginJobs::with_pause(|_| std::thread::sleep(Duration::from_millis(5)))
    }

    fn request(name: &str, host: &str) -> LoginRequest {
        LoginRequest {
            id: CredentialId::new(name).unwrap(),
            provider: Provider::GitLab,
            client_id: "app".to_owned(),
            host: Some(host.to_owned()),
            flow: Provider::GitLab.flow("app", Some(host)).unwrap(),
        }
    }

    /// The state of `name` once it is no longer waiting.
    fn ended(jobs: &LoginJobs, name: &str) -> LoginRow {
        for _ in 0..1000 {
            let row = jobs.rows().into_iter().find(|row| row.id == name).unwrap();
            if row.state != LoginState::Waiting {
                return row;
            }
            std::thread::sleep(Duration::from_millis(5));
        }
        panic!("the sign-in did not end");
    }

    fn stored(secrets: &Secrets, name: &str) -> Option<String> {
        let id = CredentialId::new(name).unwrap();
        secrets
            .with_credential(&id, |c| Ok(c.expose_secret().to_owned()))
            .ok()
    }

    #[test]
    fn an_approved_sign_in_stores_the_token_and_shows_no_secret() {
        let (jobs, secrets) = (jobs(), memory_keystore::secrets());
        let (host, _) = oauth_stub::serve(&[DEVICE_ANSWER, PENDING_ANSWER, TOKEN_ANSWER]);
        let first = jobs.start(&secrets, request("work", &host)).unwrap();
        assert_eq!(first.state, LoginState::Waiting);
        assert_eq!(first.user_code.as_deref(), Some("WDJB-MJHT"));
        assert_eq!(
            first.verification_uri.as_deref(),
            Some("https://example.com/d")
        );
        assert!(first.remaining_secs.unwrap() > 800);
        let last = ended(&jobs, "work");
        assert_eq!(last.state, LoginState::Done);
        assert_eq!(last.user_code, None);
        let shown = format!("{first:?}{last:?}{:?}", jobs.rows());
        assert!(!shown.contains("CANARY"), "a token is in a state");
        // The controls: the keystore holds the token and the refresh entry.
        assert!(stored(&secrets, "work").is_some_and(|t| t == "CANARY-access-1"));
        assert!(stored(&secrets, "work.refresh").is_some_and(|t| t == "CANARY-refresh-1"));
    }

    #[test]
    fn a_cancelled_sign_in_stores_nothing_and_is_forgotten_by_a_second_cancel() {
        let (jobs, secrets) = (jobs(), memory_keystore::secrets());
        let (host, _) = oauth_stub::serve(&[DEVICE_ANSWER, PENDING_ANSWER]);
        jobs.start(&secrets, request("work", &host)).unwrap();
        jobs.cancel("work");
        assert_eq!(jobs.rows()[0].state, LoginState::Cancelled);
        std::thread::sleep(Duration::from_millis(100));
        assert!(stored(&secrets, "work").is_none());
        jobs.cancel("work");
        assert_eq!(jobs.rows(), Vec::<LoginRow>::new());
    }

    #[test]
    fn a_name_has_one_sign_in_at_a_time() {
        let (jobs, secrets) = (jobs(), memory_keystore::secrets());
        let (host, _) = oauth_stub::serve(&[DEVICE_ANSWER, PENDING_ANSWER]);
        jobs.start(&secrets, request("work", &host)).unwrap();
        let again = jobs.start(&secrets, request("work", &host));
        assert_eq!(again.unwrap_err().code(), ErrorCode::RequestInvalid);
        let (other_host, _) = oauth_stub::serve(&[DEVICE_ANSWER, PENDING_ANSWER]);
        jobs.start(&secrets, request("other", &other_host)).unwrap();
        assert_eq!(jobs.rows().len(), 2);
        jobs.cancel("work");
        jobs.cancel("other");
    }

    #[test]
    fn a_denied_sign_in_fails_with_the_platform_code_and_stores_nothing() {
        let (jobs, secrets) = (jobs(), memory_keystore::secrets());
        let (host, _) = oauth_stub::serve(&[DEVICE_ANSWER, DENIED_ANSWER]);
        jobs.start(&secrets, request("work", &host)).unwrap();
        let row = ended(&jobs, "work");
        assert_eq!(row.state, LoginState::Failed);
        assert_eq!(row.error.as_deref(), Some(ErrorCode::OauthFlowFailed.id()));
        assert!(stored(&secrets, "work").is_none());
    }

    #[test]
    fn a_platform_that_gives_no_code_leaves_no_row() {
        let (jobs, secrets) = (jobs(), memory_keystore::secrets());
        let down = jobs.start(&secrets, request("work", "http://127.0.0.1:9"));
        assert_eq!(down.unwrap_err().code(), ErrorCode::OauthFlowFailed);
        assert_eq!(jobs.rows(), Vec::<LoginRow>::new());
    }
}
