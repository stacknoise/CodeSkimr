//! The start, the state and the stop of an AI code review (ADR 0257 points 5, 7 and 8), and the
//! worker that asks the provider in the background.
//!
//! The worker holds the text that is sent only for the time of the request. What it hands to the
//! store, the job list, the log and the errors are the findings, a code and numbers: never the
//! text that was sent, the answer of the model or a file content.

use std::sync::Arc;
use std::sync::mpsc::{self, RecvTimeoutError};
use std::thread;
use std::time::Duration;

use codeskimr_application::activity::{Activity, JobHandle};
use codeskimr_application::cancel::CancelToken;
use codeskimr_application::config::ExplainAi;
use codeskimr_application::error::CodedError;
use codeskimr_application::ports::{AiAnswer, AnswerLanguage, ReviewFocus};
use codeskimr_codes::{Coded, ErrorCode};
use codeskimr_domain::{JobKind, Principal, ProjectId};
use codeskimr_screens::explain_review::{Finding, SentRange, parse};

use super::consts::{LOG_AI_REVIEW_SENT, REVIEW_POLL_MS};
use super::explain_ai_inflight::{InflightGuard, Refused};
use super::review_ai::{
    CodeLineOut, FindingOut, Prepared, ReviewAi, ReviewAiPorts, ReviewAsk, ReviewCancelOut,
    ReviewGetOut, ReviewRef, ReviewStartInput, ReviewStartOut, SentFileOut, request_of,
};
use super::review_ai_store::{ReviewEntry, ReviewState, SentFile};
use super::symbol_explain_ai::provider_label;
use crate::job_mirror::now_ms;

impl ReviewAi {
    /// Starts the review as a background job and returns its number. The text is built again
    /// from the files; it is sent only if it has the digest that a preview handed out, which is
    /// used up by this call.
    pub(super) fn start(
        &self,
        principal: Principal,
        input: &ReviewStartInput,
    ) -> Result<ReviewStartOut, CodedError> {
        let prepared = self.prepare(principal, &input.ask)?;
        if prepared.selected.is_empty() && prepared.unit {
            return Err(CodedError::new(ErrorCode::ToolArgumentsInvalid));
        }
        let confirmed = !prepared.unit || input.confirm_files == Some(count_of(&prepared));
        let instruction = self.instruction_of_prepared(&prepared, &input.ask);
        let number = self.ports.store.redeem(&input.digest);
        let current = match &number {
            Some(number) => Some(self.digest_of(&prepared, (&input.ask, &instruction), number)?),
            None => None,
        };
        if !confirmed || current.as_deref() != Some(input.digest.as_str()) {
            return Err(CodedError::new(ErrorCode::AiPreviewNotConfirmed));
        }
        self.launch(prepared, &input.ask, &input.digest)
    }

    /// The instruction that goes with the prepared text.
    fn instruction_of_prepared(&self, prepared: &Prepared, ask: &ReviewAsk) -> String {
        let request = request_of(
            &prepared.language,
            &prepared.payload,
            (ask.focus, ask.answer_language),
        );
        self.ports.provider.instruction(&request)
    }

    /// Takes the place of the request in the list of the running ones and starts the worker.
    fn launch(
        &self,
        prepared: Prepared,
        ask: &ReviewAsk,
        digest: &str,
    ) -> Result<ReviewStartOut, CodedError> {
        let symbol = prepared.detail.symbol.id.get();
        let guard = match self.ports.inflight.begin(digest, now_ms()) {
            Ok(guard) => guard,
            Err(Refused::Running(_)) => {
                return self
                    .ports
                    .store
                    .running_of(ask.project, symbol)
                    .map(|id| ReviewStartOut { id })
                    .ok_or_else(|| CodedError::new(ErrorCode::AiTooManyRequests));
            }
            Err(Refused::Full) => return Err(CodedError::new(ErrorCode::AiTooManyRequests)),
        };
        tracing::info!(
            event = LOG_AI_REVIEW_SENT,
            provider = provider_label(prepared.settings.provider),
            language = prepared.language,
            files = prepared.selected.len(),
            lines = prepared.lines,
            chars = prepared.chars
        );
        let token = CancelToken::new();
        let id = self.ports.store.begin(entry_of(&prepared, ask, &token));
        let job = self.open_job(&prepared, ask.project, (id, &token));
        let worker = Worker::new(
            Arc::clone(&self.ports),
            (id, prepared, ask),
            (token, guard, job),
        );
        worker.spawn();
        Ok(ReviewStartOut { id })
    }

    /// The row of the review in the list of jobs, if there is a list.
    fn open_job(
        &self,
        prepared: &Prepared,
        project: u64,
        (id, token): (u64, &CancelToken),
    ) -> Option<JobHandle> {
        let activity: &Activity = self.ports.activity.as_ref()?;
        let handle = activity.begin(
            JobKind::AiReview,
            ProjectId::new(project),
            Some(token.clone()),
        );
        handle.tag_review(
            (
                &prepared.detail.symbol.qualified_name.to_string(),
                prepared.detail.symbol.kind.label(),
            ),
            id,
        );
        Some(handle)
    }

    /// The state of a review and, when it is done, its findings.
    ///
    /// # Errors
    /// `XPL-204` if the review is not in memory; the error of a review that failed.
    pub(super) fn get(
        &self,
        principal: Principal,
        input: &ReviewRef,
    ) -> Result<ReviewGetOut, CodedError> {
        codeskimr_application::access::require(
            &principal,
            codeskimr_domain::Permission::ExplainAi,
        )?;
        let entry = self.ports.store.get(input.project, input.id)?;
        if let Some(code) = entry.failure.filter(|_| entry.state == ReviewState::Failed) {
            return Err(CodedError::new(code));
        }
        Ok(get_out(input.id, &entry))
    }

    /// Stops a review that runs. The provider still bills what was sent.
    ///
    /// # Errors
    /// `XPL-204` if the review is not in memory.
    pub(super) fn cancel(
        &self,
        principal: Principal,
        input: &ReviewRef,
    ) -> Result<ReviewCancelOut, CodedError> {
        codeskimr_application::access::require(
            &principal,
            codeskimr_domain::Permission::ExplainAi,
        )?;
        let cancelled = self.ports.store.cancel(input.project, input.id, now_ms())?;
        Ok(ReviewCancelOut { cancelled })
    }
}

/// The number of files that a start confirms.
fn count_of(prepared: &Prepared) -> u32 {
    u32::try_from(prepared.selected.len()).unwrap_or(u32::MAX)
}

/// The entry of a review that starts now.
fn entry_of(prepared: &Prepared, ask: &ReviewAsk, token: &CancelToken) -> ReviewEntry {
    ReviewEntry {
        project: ask.project,
        symbol: prepared.detail.symbol.id.get(),
        name: prepared.detail.symbol.qualified_name.to_string(),
        state: ReviewState::Running,
        started_ms: now_ms(),
        finished_ms: None,
        provider: provider_label(prepared.settings.provider),
        model: None,
        focus: ask.focus,
        sent: Arc::new(prepared.sent.clone()),
        findings: Vec::new(),
        failure: None,
        token: token.clone(),
    }
}

/// The answer of `review_ai_get` for an entry.
fn get_out(id: u64, entry: &ReviewEntry) -> ReviewGetOut {
    let (code, files) = split_sent(&entry.sent);
    ReviewGetOut {
        id,
        symbol: entry.symbol,
        name: entry.name.clone(),
        state: entry.state.label(),
        started_ms: entry.started_ms,
        finished_ms: entry.finished_ms,
        provider: entry.provider,
        model: entry.model.clone(),
        tokens: None,
        code,
        files,
        findings: entry.findings.iter().map(finding_out).collect(),
    }
}

/// The text that was sent, as the code of one symbol or as the files of a unit.
fn split_sent(sent: &[SentFile]) -> (Vec<CodeLineOut>, Vec<SentFileOut>) {
    let lines = |file: &SentFile| -> Vec<CodeLineOut> {
        file.lines
            .iter()
            .zip(file.first_line..)
            .map(|(text, line)| CodeLineOut {
                line,
                text: text.clone(),
            })
            .collect()
    };
    match sent {
        [one] if one.path.is_none() => (lines(one), Vec::new()),
        _ => (
            Vec::new(),
            sent.iter()
                .filter_map(|file| {
                    file.path.as_ref().map(|path| SentFileOut {
                        id: file.id,
                        path: path.clone(),
                        code: lines(file),
                    })
                })
                .collect(),
        ),
    }
}

/// A finding in the form of the answer.
fn finding_out(finding: &Finding) -> FindingOut {
    FindingOut {
        severity: finding.severity.label(),
        title: finding.title.clone(),
        text: finding.text.clone(),
        file: finding.file.clone(),
        first_line: finding.first_line,
        last_line: finding.last_line,
    }
}

/// What the background thread of a review needs.
pub(super) struct Worker {
    ports: Arc<ReviewAiPorts>,
    id: u64,
    project: u64,
    request: Option<Owned>,
    ranges: Vec<SentRange>,
    token: CancelToken,
    _guard: InflightGuard,
    job: Option<JobHandle>,
}

/// The request to the provider, with the text it owns, for the thread that asks.
struct Owned {
    settings: ExplainAi,
    language: String,
    payload: String,
    focus: ReviewFocus,
    answer_language: AnswerLanguage,
}

impl Worker {
    fn new(
        ports: Arc<ReviewAiPorts>,
        (id, prepared, ask): (u64, Prepared, &ReviewAsk),
        (token, guard, job): (CancelToken, InflightGuard, Option<JobHandle>),
    ) -> Self {
        let mut settings = prepared.settings;
        settings.max_output_tokens = settings.review_max_output_tokens;
        settings.timeout_seconds = settings.review_timeout_seconds;
        Self {
            ports,
            id,
            project: ask.project,
            request: Some(Owned {
                settings,
                language: prepared.language,
                payload: prepared.payload,
                focus: ask.focus,
                answer_language: ask.answer_language,
            }),
            ranges: prepared.ranges,
            token,
            _guard: guard,
            job,
        }
    }

    /// Runs the review on a thread of its own. If the thread cannot be made, the review fails
    /// (the row of the job list closes as failed when the worker is dropped).
    fn spawn(self) {
        let (ports, id) = (Arc::clone(&self.ports), self.id);
        if thread::Builder::new().spawn(move || self.run()).is_err() {
            ports
                .store
                .failed(id, ErrorCode::UnexpectedInternalError, now_ms());
        }
    }

    /// Asks, reads the answer and closes the review and its row of the job list.
    fn run(mut self) {
        let outcome = self.ask();
        let now = now_ms();
        let store = &self.ports.store;
        let closing = match outcome {
            Ok((model, findings)) => {
                if let Some(job) = &self.job {
                    job.set_findings(u32::try_from(findings.len()).unwrap_or(u32::MAX));
                }
                store.done(self.id, (model, findings), now);
                Ok(())
            }
            Err(error) if error.code() == ErrorCode::JobCancelled => {
                let _ = store.cancel(self.project, self.id, now);
                Err(ErrorCode::JobCancelled)
            }
            Err(error) => {
                store.failed(self.id, error.code(), now);
                Err(error.code())
            }
        };
        if let Some(job) = self.job {
            job.finish(closing);
        }
    }

    /// The model and the findings of the answer.
    fn ask(&mut self) -> Result<(String, Vec<Finding>), CodedError> {
        let request = self
            .request
            .take()
            .ok_or_else(|| CodedError::new(ErrorCode::UnexpectedInternalError))?;
        let answer = self.wait_for_answer(request)?;
        if answer.cut_off {
            return Err(CodedError::new(ErrorCode::AiAnswerCutOff));
        }
        let findings = parse(&answer.text, &self.ranges)?;
        Ok((answer.model, findings))
    }

    /// Asks the provider on another thread and waits for it, looking at the stop now and then. A
    /// stopped review does not wait: the other thread ends with its request, and its answer is
    /// dropped.
    fn wait_for_answer(&self, request: Owned) -> Result<AiAnswer, CodedError> {
        let (sender, receiver) = mpsc::channel();
        let provider = Arc::clone(&self.ports.provider);
        thread::Builder::new()
            .spawn(move || {
                let asked = request_of(
                    &request.language,
                    &request.payload,
                    (request.focus, request.answer_language),
                );
                let _ = sender.send(provider.explain(&request.settings, &asked));
            })
            .map_err(|_| CodedError::new(ErrorCode::UnexpectedInternalError))?;
        loop {
            match receiver.recv_timeout(Duration::from_millis(REVIEW_POLL_MS)) {
                Ok(answer) => return answer,
                Err(RecvTimeoutError::Timeout) if self.token.is_cancelled() => {
                    return Err(CodedError::new(ErrorCode::JobCancelled));
                }
                Err(RecvTimeoutError::Timeout) => {}
                Err(RecvTimeoutError::Disconnected) => {
                    return Err(CodedError::new(ErrorCode::UnexpectedInternalError));
                }
            }
        }
    }
}
