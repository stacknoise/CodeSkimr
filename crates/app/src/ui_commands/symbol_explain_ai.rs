//! The explanation of one symbol by an AI provider (ADR 0158 step 6, ADR 0187).
//!
//! This is the one command that sends source text out of the machine, so it is narrow: it needs
//! the right `explain_ai` (which MCP clients never hold) and the proof that the call comes from the
//! UI of the app, it is not read-only (so the installation token is needed), it works only after
//! the user switched the explanation on, and it sends the text of the one symbol and the name of
//! its language, nothing else. Without `send` it only says what would be sent, so that the screen
//! can show it before the first request. A text that looks like it holds a secret is never sent.
//! An answer is kept (ADR 0190): the same text, provider, model, level and language are answered
//! from the cache, without a request, unless the call asks to `refresh`.

use std::sync::Arc;

use codeskimr_application::access;
use codeskimr_application::activity::Activity;
use codeskimr_application::config::{AiProvider, ExplainAi};
use codeskimr_application::error::CodedError;
use codeskimr_application::ports::{
    AiAnswer, AiExplainer, AiOutput, AiRequest, AiSubject, AnswerLanguage, AnswerToKeep,
    ContentDigest, DetailLevel,
};
use codeskimr_application::registry::{Command, CommandDescriptor, CommandId, Request, UiProof};
use codeskimr_codes::ErrorCode;
use codeskimr_domain::{JobKind, Permission, Principal, ProjectId, Timestamp};
use serde::{Deserialize, Serialize};

use super::consts::{
    FORM_OUTLINE, FORM_WHOLE, LINE_OFFSET, LOG_AI_EXPLAIN_SENT, MODE_AI, OUTPUT_EXPLANATION,
    OUTPUT_PSEUDOCODE, PROVIDER_ANTHROPIC, PROVIDER_LOCAL, PROVIDER_NONE, SYMBOLS_EXPLAIN_AI,
    SYMBOLS_EXPLAIN_AI_DESCRIPTION, SYMBOLS_EXPLAIN_AI_TITLE,
};
use super::explain_ai_inflight::{AiInflight, Refused};
use super::symbol_explain::{
    ExplainInput, ExplainMode, SymbolCode, SymbolExplain, SymbolExplainPorts,
};
use super::tracked::Tracked;
use crate::job_mirror::now_ms;
use crate::redact::redact;
use codeskimr_screens::explain_cache::{AiCache, answer_digest};
use codeskimr_screens::explain_outline::{member_starts, subject_of, subject_word, type_text};
use codeskimr_screens::explain_pseudocode::{PseudoLine, Span, numbered, parse};
use codeskimr_screens::explain_search::{AnswerTarget, SymbolFreshness, SymbolNow};

/// What the command needs.
pub struct SymbolExplainAiPorts {
    /// Reads the symbol and its file.
    pub(super) explain: Arc<SymbolExplainPorts>,
    /// Asks the provider.
    pub(super) provider: Arc<dyn AiExplainer>,
    /// The settings `explain.ai` as they count now (the screen can change them while the app runs).
    pub(super) settings: Arc<dyn Fn() -> ExplainAi + Send + Sync>,
    /// Hashes the text of the preview, so that only the text that was shown is sent.
    pub(super) digest: Arc<dyn ContentDigest>,
    /// The kept answers.
    pub(super) cache: Arc<AiCache>,
    /// The requests that run now.
    pub(super) inflight: Arc<AiInflight>,
    /// The list of jobs of the server, if there is one.
    pub(super) activity: Option<Activity>,
}

/// The input of `symbols.explain_ai`.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct AiExplainInput {
    /// Id of the project.
    pub project: u64,
    /// Id of the symbol; one of `symbol` and `name` is needed.
    #[serde(default)]
    pub symbol: Option<u64>,
    /// Qualified name of the symbol.
    #[serde(default)]
    pub name: Option<String>,
    /// How much the answer says; "simple" if absent.
    #[serde(default = "default_level")]
    pub level: DetailLevel,
    /// The language of the answer; English if absent.
    #[serde(default = "default_language")]
    pub answer_language: AnswerLanguage,
    /// What the model writes: the explanation (default) or the pseudocode.
    #[serde(default)]
    pub output: AiOutput,
    /// Whether to send. Without it nothing leaves the machine and the answer only says what would
    /// be sent.
    #[serde(default)]
    pub send: bool,
    /// The `digest` of the preview that the user saw. Sending needs it and sends only if the text
    /// still has that digest, so no call sends a text that no preview named.
    #[serde(default)]
    pub confirm: Option<String>,
    /// Ask the provider again even if an answer is kept; the new answer replaces the kept one.
    #[serde(default)]
    pub refresh: bool,
}

const fn default_level() -> DetailLevel {
    DetailLevel::Simple
}

const fn default_language() -> AnswerLanguage {
    AnswerLanguage::En
}

/// The answer of `symbols.explain_ai`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct AiExplainOut {
    /// Always `ai`.
    pub mode: &'static str,
    /// What the model writes: `explanation` or `pseudocode`.
    pub output: &'static str,
    /// Id of the symbol.
    pub symbol: u64,
    /// Qualified name.
    pub name: String,
    /// Id of the language pack.
    pub language: String,
    /// Whether the file changed since the newest scan (as in ADR 0099).
    pub stale: Option<bool>,
    /// The provider that is asked: `anthropic` or `local`.
    pub provider: &'static str,
    /// Number of lines that are sent.
    pub lines: u32,
    /// Number of characters that are sent.
    pub chars: u32,
    /// Hash of what would be sent (language, provider and text); `confirm` of the call that sends.
    pub digest: String,
    /// Whether the text was sent. `false` for a preview and for an answer from the cache.
    pub sent: bool,
    /// Whether the explanation was kept from an earlier request and nothing was sent now.
    pub cached: bool,
    /// Since when a request for this very text runs, in milliseconds since the Unix epoch. While it
    /// runs, no second one is started; ask again for the preview to see the answer.
    pub running_since_ms: Option<i64>,
    /// The text of the explanation that the provider has written so far, while the request runs
    /// (ADR 0200). It is a part, not the answer: it is never kept.
    pub partial_text: Option<String>,
    /// The explanation; if the text was sent now or an answer is kept.
    pub text: Option<String>,
    /// The pseudocode, for the output `pseudocode` once there is an answer: the sentences, each
    /// with the lines of the symbol it describes (none if the model named lines outside the
    /// symbol).
    pub pseudocode: Option<Vec<PseudoLine>>,
    /// The model that wrote it; only if the text was sent.
    pub model: Option<String>,
    /// What form the text that is sent has: `whole`, or `outline` for a long type, of which only
    /// the first line and the first line of each member go out (ADR 0228).
    pub text_form: &'static str,
    /// The explanation stops at the token limit of the model, not where it ended. Such an answer is
    /// shown with a note and never kept.
    pub cut_off: bool,
}

/// What the preview found: the answer that says what would be sent, the text, the lines of the
/// symbol and the path of its file.
struct Previewed {
    out: AiExplainOut,
    text: Sent,
    span: Span,
    path: String,
}

/// The text of a symbol: what is sent, the whole text of the symbol (its digest tells whether the
/// symbol changed) and what the text is.
struct Sent {
    payload: String,
    whole: String,
    subject: AiSubject,
}

/// What is sent: the text, the settings that count and the lines of the symbol.
type Sending<'a> = (&'a Sent, &'a ExplainAi, Span);

/// The explanation of a symbol by an AI provider.
pub struct SymbolExplainAi {
    pub(super) ports: Arc<SymbolExplainAiPorts>,
}

impl Command for SymbolExplainAi {
    type Input = AiExplainInput;
    type Output = AiExplainOut;

    const DESCRIPTOR: CommandDescriptor = CommandDescriptor {
        id: CommandId::new(SYMBOLS_EXPLAIN_AI),
        title_key: SYMBOLS_EXPLAIN_AI_TITLE,
        description_key: SYMBOLS_EXPLAIN_AI_DESCRIPTION,
        shortcut: None,
        read_only: false,
        permission: Permission::ExplainAi,
    };

    const UI_PROOF: UiProof = UiProof::Required;

    fn execute(&self, request: Request<'_, Self>) -> Result<AiExplainOut, CodedError> {
        self.answer(*request.principal, &request.input)
    }
}

/// The settings that count now, after the right, the switch and the provider are checked. The
/// AI explanation and the AI code review (ADR 0257) share this gate.
pub(super) fn settings_in_use(
    principal: Principal,
    current: &(dyn Fn() -> ExplainAi + Send + Sync),
) -> Result<ExplainAi, CodedError> {
    access::require(&principal, Permission::ExplainAi)?;
    let settings = current();
    if !settings.enabled {
        return Err(CodedError::new(ErrorCode::AiExplanationSwitchedOff));
    }
    if settings.provider == AiProvider::None {
        return Err(CodedError::new(ErrorCode::AiProviderNotSetUp));
    }
    Ok(settings)
}

/// The word that names the provider in the answer.
pub(super) const fn provider_label(provider: AiProvider) -> &'static str {
    match provider {
        AiProvider::Anthropic => PROVIDER_ANTHROPIC,
        AiProvider::Local => PROVIDER_LOCAL,
        AiProvider::None => PROVIDER_NONE,
    }
}

impl SymbolExplainAi {
    /// The answer of the command.
    pub(super) fn answer(
        &self,
        principal: Principal,
        input: &AiExplainInput,
    ) -> Result<AiExplainOut, CodedError> {
        let settings = self.settings_in_use(principal)?;
        let Previewed {
            mut out,
            text,
            span,
            path,
        } = self.preview_of(principal, input, &settings)?;
        let key = self.cache_key(&out, input)?;
        out.running_since_ms = self.ports.inflight.since(&key);
        out.partial_text = self.ports.inflight.partial(&key);
        if !input.send {
            self.keep_into(&mut out, (input.project, &key), span);
            return Ok(out);
        }
        if input.confirm.as_deref() != Some(out.digest.as_str()) {
            return Err(CodedError::new(ErrorCode::AiPreviewNotConfirmed));
        }
        if !input.refresh && self.keep_into(&mut out, (input.project, &key), span) {
            return Ok(out);
        }
        self.send(&mut out, (&text, &settings, span), (input, &key, &path))?;
        Ok(out)
    }

    /// The settings that count now, after the right, the switch and the provider are checked.
    fn settings_in_use(&self, principal: Principal) -> Result<ExplainAi, CodedError> {
        settings_in_use(principal, self.ports.settings.as_ref())
    }

    /// The answer that says what would be sent, and the text, once the symbol is read and the text
    /// is small enough and holds no secret.
    fn preview_of(
        &self,
        principal: Principal,
        input: &AiExplainInput,
        settings: &ExplainAi,
    ) -> Result<Previewed, CodedError> {
        let reader = SymbolExplain {
            ports: Arc::clone(&self.ports.explain),
        };
        let code = reader.read_declared(principal, &read_input(input))?;
        let subject = subject_of(code.detail.symbol.kind);
        if subject != AiSubject::Body && input.output == AiOutput::Pseudocode {
            return Err(CodedError::new(ErrorCode::SymbolHasNoBody));
        }
        let (text, outline) = self.text_of(&code, (input.output, subject), settings.max_chars);
        check_sendable(&text.payload, settings.max_chars)?;
        let digest = self.digest_of(&code, &text, (input.output, settings))?;
        let mut out = preview(&code, &text.payload, (settings.provider, digest));
        out.output = output_label(input.output);
        out.text_form = if outline { FORM_OUTLINE } else { FORM_WHOLE };
        let span = Span {
            first: code.span.0.saturating_add(LINE_OFFSET),
            last: code.span.1.saturating_add(LINE_OFFSET),
        };
        let path = code.detail.path.to_string();
        Ok(Previewed {
            out,
            text,
            span,
            path,
        })
    }

    /// The text that is sent for the symbol, and whether it is an outline of a long type.
    fn text_of(
        &self,
        code: &SymbolCode,
        (output, subject): (AiOutput, AiSubject),
        max_chars: u32,
    ) -> (Sent, bool) {
        let whole = sent_text(code, output);
        let (sent, outline) = if subject == AiSubject::Type {
            let index = self.ports.explain.explorer.index.as_ref();
            let starts = member_starts(index, code.snapshot, code.detail.symbol.id);
            let shape = (code.file.as_slice(), code.span.0, starts.as_slice());
            type_text(
                whole.clone(),
                usize::try_from(max_chars).unwrap_or(usize::MAX),
                shape,
            )
        } else {
            (whole.clone(), false)
        };
        (
            Sent {
                payload: sent,
                whole,
                subject,
            },
            outline,
        )
    }

    /// Puts the kept answer for `key` into `out`; `false` if none is kept.
    fn keep_into(&self, out: &mut AiExplainOut, (project, key): (u64, &str), span: Span) -> bool {
        let Some(kept) = self.ports.cache.get(ProjectId::new(project), key) else {
            return false;
        };
        if !fill_pseudocode(out, &kept.text, span) {
            return false;
        }
        out.cached = true;
        out.text = Some(kept.text);
        out.model = Some(kept.model);
        true
    }

    /// The hash of what would be sent: the provider, the language and the text.
    fn digest_of(
        &self,
        code: &SymbolCode,
        text: &Sent,
        (output, settings): (AiOutput, &ExplainAi),
    ) -> Result<String, CodedError> {
        let provider = provider_label(settings.provider);
        let (model, endpoint) = match settings.provider {
            AiProvider::Local => (
                settings.local_model.as_str(),
                settings.local_endpoint.as_str(),
            ),
            _ => (settings.anthropic_model.as_str(), <&str>::default()),
        };
        let language = code.detail.language.to_string();
        let mut parts = vec![
            provider,
            model,
            endpoint,
            &language,
            output_label(output),
            &text.payload,
        ];
        // A function keeps the digest it had before the subject existed (ADR 0228).
        parts.extend(subject_word(text.subject));
        let hash = self.ports.digest.digest(&parts)?;
        Ok(hash.as_str().to_owned())
    }

    /// The key of the kept answer: what was shown in the preview, the symbol, the level and the
    /// language of the answer.
    pub(super) fn cache_key(
        &self,
        out: &AiExplainOut,
        input: &AiExplainInput,
    ) -> Result<String, CodedError> {
        let symbol = out.symbol.to_string();
        let level = serde_json::to_string(&input.level).unwrap_or_default();
        let language = serde_json::to_string(&input.answer_language).unwrap_or_default();
        let hash = self.ports.digest.digest(&[
            &out.digest,
            &symbol,
            &level,
            &language,
            output_label(input.output),
        ])?;
        Ok(hash.as_str().to_owned())
    }

    /// Asks the provider and puts its answer into `out`. The request is on the list of the jobs
    /// while it runs. If the same request runs already, nothing is sent and `out` says since when.
    fn send(
        &self,
        out: &mut AiExplainOut,
        sending: Sending<'_>,
        (input, key, path): (&AiExplainInput, &str, &str),
    ) -> Result<(), CodedError> {
        let _guard = match self.ports.inflight.begin(key, now_ms()) {
            Ok(guard) => guard,
            Err(Refused::Running(since)) => {
                out.running_since_ms = Some(since);
                return Ok(());
            }
            Err(Refused::Full) => return Err(CodedError::new(ErrorCode::AiTooManyRequests)),
        };
        out.running_since_ms = None;
        // A request that ended since the first read has kept its answer: ask the cache once more
        // now that this request is on the list, so the same text is not sent twice (issue #1483).
        if !input.refresh && self.keep_into(out, (input.project, key), sending.2) {
            return Ok(());
        }
        let job = Tracked::begin_fixed(
            self.ports.activity.as_ref(),
            JobKind::AiExplain,
            input.project,
        );
        job.finish(self.ask(out, sending, (input, key, path)))
    }

    /// The request to the provider and the keeping of its answer.
    fn ask(
        &self,
        out: &mut AiExplainOut,
        (text, settings, span): Sending<'_>,
        (input, key, path): (&AiExplainInput, &str, &str),
    ) -> Result<(), CodedError> {
        let request = AiRequest {
            language: &out.language,
            code: &text.payload,
            output: input.output,
            subject: text.subject,
            level: input.level,
            answer_language: input.answer_language,
            review: None,
        };
        tracing::info!(
            event = LOG_AI_EXPLAIN_SENT,
            provider = out.provider,
            language = out.language,
            lines = out.lines,
            chars = out.chars
        );
        let answer = self
            .ports
            .provider
            .explain_in_parts(settings, &request, &mut |text| {
                self.ports.inflight.set_partial(key, text);
            })?;
        if !fill_pseudocode(out, &answer.text, span) {
            return Err(CodedError::new(ErrorCode::AiProviderRefused));
        }
        self.keep_answer(out, (&text.whole, path), (input, key), &answer)?;
        out.sent = true;
        out.cut_off = answer.cut_off;
        out.text = Some(answer.text);
        out.model = Some(answer.model);
        Ok(())
    }
}

impl SymbolExplainAi {
    /// Keeps the answer with where it belongs (ADR 0212); the digest is over the output and the
    /// text that was sent, which tells later whether the symbol changed.
    fn keep_answer(
        &self,
        out: &AiExplainOut,
        (text, path): (&str, &str),
        (input, key): (&AiExplainInput, &str),
        answer: &AiAnswer,
    ) -> Result<(), CodedError> {
        let text_digest =
            answer_digest(self.ports.digest.as_ref(), output_label(input.output), text)?;
        self.ports.cache.put(&AnswerToKeep {
            project: ProjectId::new(input.project),
            key,
            qualified_name: &out.name,
            path,
            text_digest: &text_digest,
            output: input.output,
            level: input.level,
            language: input.answer_language,
            answer,
            now: Timestamp(now_ms()),
        });
        Ok(())
    }
}

/// The text that is sent for `code`: the code itself, or its lines with their numbers in the file
/// for the pseudocode.
fn sent_text(code: &SymbolCode, output: AiOutput) -> String {
    match output {
        AiOutput::Explanation => code.text(),
        AiOutput::Pseudocode => numbered(code.lines(), code.span.0.saturating_add(LINE_OFFSET)),
    }
}

/// The symbols of the kept answers as they are now, for the search over the answers (ADR 0212).
pub(super) struct NowOfSymbols {
    pub(super) reader: Arc<SymbolExplainPorts>,
    pub(super) digest: Arc<dyn ContentDigest>,
}

impl SymbolFreshness for NowOfSymbols {
    fn now(
        &self,
        principal: Principal,
        project: ProjectId,
        qualified_name: &str,
        output: AiOutput,
    ) -> Option<SymbolNow> {
        let reader = SymbolExplain {
            ports: Arc::clone(&self.reader),
        };
        let input = ExplainInput {
            project: project.get(),
            symbol: None,
            name: Some(qualified_name.to_owned()),
            mode: ExplainMode::Code,
        };
        let code = reader.read_declared(principal, &input).ok()?;
        let text = sent_text(&code, output);
        let symbol = &code.detail.symbol;
        Some(SymbolNow {
            digest: answer_digest(self.digest.as_ref(), output_label(output), &text).ok(),
            target: AnswerTarget {
                id: symbol.id.get(),
                parent: symbol.parent.map(codeskimr_domain::SymbolId::get),
                kind: symbol.kind.label(),
            },
        })
    }
}

/// The answer that says what would be sent, before anything is.
fn preview(
    code: &SymbolCode,
    text: &str,
    (provider, digest): (AiProvider, String),
) -> AiExplainOut {
    AiExplainOut {
        mode: MODE_AI,
        output: OUTPUT_EXPLANATION,
        pseudocode: None,
        symbol: code.detail.symbol.id.get(),
        name: code.detail.symbol.qualified_name.to_string(),
        language: code.detail.language.to_string(),
        stale: code.stale,
        provider: provider_label(provider),
        lines: u32::try_from(text.lines().count()).unwrap_or(u32::MAX),
        chars: u32::try_from(text.chars().count()).unwrap_or(u32::MAX),
        digest,
        sent: false,
        cached: false,
        cut_off: false,
        text_form: FORM_WHOLE,
        running_since_ms: None,
        partial_text: None,
        text: None,
        model: None,
    }
}

/// The input of the reading of the symbol.
fn read_input(input: &AiExplainInput) -> ExplainInput {
    ExplainInput {
        project: input.project,
        symbol: input.symbol,
        name: input.name.clone(),
        mode: ExplainMode::Flow,
    }
}

/// Whether the text may leave the machine: not longer than `max_chars` (refused, not cut) and
/// without anything that looks like a secret.
fn check_sendable(text: &str, max_chars: u32) -> Result<(), CodedError> {
    let longest = usize::try_from(max_chars).unwrap_or(usize::MAX);
    if text.chars().count() > longest {
        return Err(CodedError::new(ErrorCode::SymbolTooLongToSend));
    }
    if redact(text) != text {
        return Err(CodedError::new(ErrorCode::CodeHoldsASecret));
    }
    Ok(())
}

/// The word the answer names the output by.
pub(super) const fn output_label(output: AiOutput) -> &'static str {
    match output {
        AiOutput::Explanation => OUTPUT_EXPLANATION,
        AiOutput::Pseudocode => OUTPUT_PSEUDOCODE,
    }
}

/// For the output `pseudocode`, parses `text` into the entries of `out`; `false` if it is not a
/// list of entries. The output `explanation` needs nothing and is always fine.
fn fill_pseudocode(out: &mut AiExplainOut, text: &str, span: Span) -> bool {
    if out.output != OUTPUT_PSEUDOCODE {
        return true;
    }
    match parse(text, span) {
        Ok(lines) => {
            out.pseudocode = Some(lines);
            true
        }
        Err(_) => false,
    }
}
