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
use serde::Deserialize;

use super::consts::{
    FORM_OUTLINE, FORM_OVERVIEW, FORM_WHOLE, LINE_OFFSET, LOG_AI_EXPLAIN_SENT, OUTPUT_EXPLANATION,
    OUTPUT_PSEUDOCODE, SYMBOLS_EXPLAIN_AI, SYMBOLS_EXPLAIN_AI_DESCRIPTION,
    SYMBOLS_EXPLAIN_AI_TITLE,
};
use super::symbol_explain::{
    ExplainInput, ExplainMode, SymbolCode, SymbolExplain, SymbolExplainPorts,
};
use super::tracked::Tracked;
use crate::job_mirror::now_ms;
use crate::redact::redact;
pub use codeskimr_screens::explain_ai_out::AiExplainOut;
use codeskimr_screens::explain_ai_out::AnswerSymbol;
use codeskimr_screens::explain_cache::{AiCache, answer_digest};
use codeskimr_screens::explain_gate::{provider_label, settings_in_use};
use codeskimr_screens::explain_inflight::{AiInflight, Refused};
use codeskimr_screens::explain_outline::{member_starts, subject_of, subject_word, type_text};
use codeskimr_screens::explain_overview::{ModuleText, Place, module_text};
use codeskimr_screens::explain_pseudocode::{Span, numbered};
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
        if subject == AiSubject::Module {
            return self.module_preview(&code, input, settings);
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

    /// The preview of a module or a namespace: the overview of its children, built from the index
    /// without reading a file (ADR 0259).
    fn module_preview(
        &self,
        code: &SymbolCode,
        input: &AiExplainInput,
        settings: &ExplainAi,
    ) -> Result<Previewed, CodedError> {
        let overview = module_overview(&self.ports.explain, code, settings.max_chars)?;
        let text = Sent {
            payload: overview.payload,
            whole: overview.whole,
            subject: AiSubject::Module,
        };
        check_sendable(&text.payload, settings.max_chars)?;
        let digest = self.digest_of(code, &text, (input.output, settings))?;
        let mut out = preview(code, &text.payload, (settings.provider, digest));
        out.output = output_label(input.output);
        out.text_form = FORM_OVERVIEW;
        out.children = Some(overview.children);
        let path = code.detail.path.to_string();
        // A unit has no lines of its own; the span is only a placeholder that nothing reads.
        let span = Span { first: 1, last: 1 };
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
        if !out.fill_pseudocode(&kept.text, span) {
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
        if !out.fill_pseudocode(&answer.text, span) {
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

/// The overview of the module of `code` (ADR 0259).
fn module_overview(
    ports: &SymbolExplainPorts,
    code: &SymbolCode,
    max_chars: u32,
) -> Result<ModuleText, CodedError> {
    let place = Place {
        index: ports.explorer.index.as_ref(),
        snapshot: code.snapshot,
        id: code.detail.symbol.id,
        languages: ports.signatures.as_ref(),
    };
    let name = code.detail.symbol.qualified_name.to_string();
    module_text(
        place,
        &name,
        usize::try_from(max_chars).unwrap_or(usize::MAX),
    )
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
        let symbol = &code.detail.symbol;
        let text = if symbol.kind.is_container() {
            module_overview(&self.reader, &code, u32::MAX)
                .map(|module| module.whole)
                .ok()?
        } else {
            sent_text(&code, output)
        };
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
fn preview(code: &SymbolCode, text: &str, provider: (AiProvider, String)) -> AiExplainOut {
    let symbol = AnswerSymbol {
        id: code.detail.symbol.id.get(),
        name: code.detail.symbol.qualified_name.to_string(),
        language: code.detail.language.to_string(),
        stale: code.stale,
    };
    AiExplainOut::preview(symbol, provider, text)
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

/// The word the answer names the output by.
pub(super) const fn output_label(output: AiOutput) -> &'static str {
    match output {
        AiOutput::Explanation => OUTPUT_EXPLANATION,
        AiOutput::Pseudocode => OUTPUT_PSEUDOCODE,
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
