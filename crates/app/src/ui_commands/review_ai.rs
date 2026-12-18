//! The AI code review of a symbol or of a module (ADR 0257): what would be sent, the start, the
//! state and result, and the stop.
//!
//! The review sends more source text than the explanation (ADR 0187): the whole code of a symbol
//! and, for a module or a namespace, the whole code of the files the user leaves ticked. It is
//! therefore as narrow as the explanation and a bit more: all four commands need the right
//! `explain_ai` and the proof that the call comes from the UI of the app, the same switch and
//! provider as the explanation must be set up, the server alone decides which files exist, the
//! text is built again at the start and must have the digest that the preview handed out (valid
//! for one start), and the result lives in the memory of the program only.

use std::sync::Arc;

use codeskimr_application::activity::Activity;
use codeskimr_application::config::{AiProvider, ExplainAi};
use codeskimr_application::error::CodedError;
use codeskimr_application::ports::{
    AiExplainer, AiRequest, AiSubject, AnswerLanguage, ContentDigest, DetailLevel, ReviewFocus,
};
use codeskimr_application::registry::{Command, CommandDescriptor, CommandId, Request, UiProof};
use codeskimr_codes::ErrorCode;
use codeskimr_domain::{Permission, Principal, ProjectId};
use codeskimr_screens::explain_review::SentRange;
use codeskimr_screens::explain_review_text::{estimated_tokens, numbered_lines};
use serde::{Deserialize, Serialize};

use super::consts::{
    KEY_CHECK_CLEAN, LINE_JOIN, LINE_OFFSET, REVIEW_FILE_GAP, REVIEW_FILE_KEY_JOIN,
    SYMBOLS_REVIEW_AI_CANCEL, SYMBOLS_REVIEW_AI_CANCEL_DESCRIPTION, SYMBOLS_REVIEW_AI_CANCEL_TITLE,
    SYMBOLS_REVIEW_AI_GET, SYMBOLS_REVIEW_AI_GET_DESCRIPTION, SYMBOLS_REVIEW_AI_GET_TITLE,
    SYMBOLS_REVIEW_AI_PREVIEW, SYMBOLS_REVIEW_AI_PREVIEW_DESCRIPTION,
    SYMBOLS_REVIEW_AI_PREVIEW_TITLE, SYMBOLS_REVIEW_AI_START, SYMBOLS_REVIEW_AI_START_DESCRIPTION,
    SYMBOLS_REVIEW_AI_START_TITLE,
};
use super::explain_ai_inflight::AiInflight;
use super::review_ai_files::{UnitFile, is_unit, unit_files};
use super::review_ai_store::{ReviewStore, SentFile};
use super::symbol_explain::{
    ExplainInput, ExplainMode, SymbolExplain, SymbolExplainPorts, folder_of,
};
use super::symbol_explain_ai::{provider_label, settings_in_use};
use crate::redact::redact;

/// What the four commands need.
pub struct ReviewAiPorts {
    /// Reads the symbol, its members and the files.
    pub(super) explain: Arc<SymbolExplainPorts>,
    /// Asks the provider.
    pub(super) provider: Arc<dyn AiExplainer>,
    /// The settings `explain.ai` as they count now.
    pub(super) settings: Arc<dyn Fn() -> ExplainAi + Send + Sync>,
    /// Hashes what the preview shows.
    pub(super) digest: Arc<dyn ContentDigest>,
    /// The requests that run now, shared with the explanation (ADR 0199).
    pub(super) inflight: Arc<AiInflight>,
    /// The list of jobs of the server.
    pub(super) activity: Option<Activity>,
    /// The reviews of this process.
    pub(super) store: Arc<ReviewStore>,
}

/// Which review is asked for: the symbol, the focus, the language of the answer and, for a module
/// or a namespace, the files that are ticked.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct ReviewAsk {
    /// Id of the project.
    pub project: u64,
    /// Id of the symbol; one of `symbol` and `name` is needed.
    #[serde(default)]
    pub symbol: Option<u64>,
    /// Qualified name of the symbol.
    #[serde(default)]
    pub name: Option<String>,
    /// What the review looks at most; general if absent.
    #[serde(default)]
    pub focus: ReviewFocus,
    /// The language of the answer; English if absent.
    #[serde(default = "default_language")]
    pub answer_language: AnswerLanguage,
    /// For a module or a namespace: the numbers of the files that are sent, from the set that the
    /// preview named. Absent: the files that are on by default.
    #[serde(default)]
    pub files: Option<Vec<u32>>,
}

const fn default_language() -> AnswerLanguage {
    AnswerLanguage::En
}

/// The input of `symbols.review_ai_preview`.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct ReviewPreviewInput {
    /// Which review.
    #[serde(flatten)]
    pub ask: ReviewAsk,
    /// The number of a file of the set whose exact text the answer should carry.
    #[serde(default)]
    pub view_file: Option<u32>,
}

/// The input of `symbols.review_ai_start`.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct ReviewStartInput {
    /// Which review.
    #[serde(flatten)]
    pub ask: ReviewAsk,
    /// The `digest` of the preview the user saw; valid for one start.
    pub digest: String,
    /// For a module or a namespace: how many files the user confirmed. It is a number and a
    /// second hurdle for the person; the proof of the UI is what protects against a client.
    #[serde(default)]
    pub confirm_files: Option<u32>,
}

/// The input of `symbols.review_ai_get` and `symbols.review_ai_cancel`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
pub struct ReviewRef {
    /// Id of the project.
    pub project: u64,
    /// The number of the review.
    pub id: u64,
}

/// A line of code with its number in the file.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct CodeLineOut {
    /// The number in the file, counted from 1.
    pub line: u32,
    /// The text.
    pub text: String,
}

/// A file of the set of a unit, as the preview names it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct FileOut {
    /// The number of the file in the set; the client names the files it ticks by it.
    pub id: u32,
    /// The path below the root of the project, as the header line names it.
    pub path: String,
    /// Number of lines (zero for a file that is left out).
    pub lines: u32,
    /// Number of characters that the file adds to the text.
    pub chars: u32,
    /// `included`, `generated` (off unless ticked) or `left_out`.
    pub status: &'static str,
    /// Why a file is left out: `name`, `content` or `unreadable`; never the finding itself.
    pub reason: Option<&'static str>,
    /// Whether the file is part of the text that is sent now.
    pub selected: bool,
}

/// The answer of `symbols.review_ai_preview`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct ReviewPreviewOut {
    /// Id of the symbol.
    pub symbol: u64,
    /// Qualified name.
    pub name: String,
    /// Kind label.
    pub kind: &'static str,
    /// The language of the code (the languages of the files, for a unit).
    pub language: String,
    /// The provider that is asked: `anthropic` or `local`.
    pub provider: &'static str,
    /// The model that is asked.
    pub model: String,
    /// Whether the symbol is a module or a namespace that is reviewed by its files.
    pub unit: bool,
    /// Number of lines of the text that is sent.
    pub lines: u32,
    /// Number of characters of the text that is sent.
    pub chars: u32,
    /// An estimate of the tokens (characters divided by four).
    pub tokens_estimate: u32,
    /// `explain.ai.review_max_chars`: a longer text is refused, never cut.
    pub max_chars: u32,
    /// Always `clean`: a text that the masking of the log would change is refused or left out.
    pub key_check: &'static str,
    /// The instruction that is sent with the code.
    pub instruction: String,
    /// The code of one symbol with its line numbers; empty for a unit.
    pub code: Vec<CodeLineOut>,
    /// The set of files of a unit; empty for a symbol.
    pub files: Vec<FileOut>,
    /// The exact text of the file asked for with `view_file`.
    pub file_text: Option<Vec<CodeLineOut>>,
    /// For a unit: the number of files that the confirmation must name.
    pub confirm_needed_files: Option<u32>,
    /// Always true: the provider may keep the text it receives under its own rules.
    pub notice_provider_keeps_text: bool,
    /// The number of the review of this symbol that runs now, if one does.
    pub running_id: Option<u64>,
    /// What `review_ai_start` needs; valid for one start.
    pub digest: String,
}

/// The answer of `symbols.review_ai_start`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub struct ReviewStartOut {
    /// The number of the review, for `review_ai_get` and `review_ai_cancel`.
    pub id: u64,
}

/// The text of one file of a unit in the result.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct SentFileOut {
    /// The number of the file in the set.
    pub id: u32,
    /// Its path.
    pub path: String,
    /// The lines that were sent.
    pub code: Vec<CodeLineOut>,
}

/// The answer of `symbols.review_ai_get`.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct ReviewGetOut {
    /// The number of the review.
    pub id: u64,
    /// Id of the symbol.
    pub symbol: u64,
    /// Qualified name of the symbol.
    pub name: String,
    /// `running`, `done` or `cancelled`; a failed review answers with its error.
    pub state: &'static str,
    /// When it started, in milliseconds since the Unix epoch.
    pub started_ms: i64,
    /// When it ended.
    pub finished_ms: Option<i64>,
    /// The provider that was asked.
    pub provider: &'static str,
    /// The model that wrote the answer.
    pub model: Option<String>,
    /// What the review looked at most.
    pub focus: ReviewFocus,
    /// The tokens of the answer, if the provider told; none so far.
    pub tokens: Option<u32>,
    /// The code of one symbol that was sent, with its line numbers; empty for a unit.
    pub code: Vec<CodeLineOut>,
    /// The files of a unit that were sent.
    pub files: Vec<SentFileOut>,
    /// The findings of a review that is done, as plain text.
    pub findings: Vec<FindingOut>,
}

/// A finding, in the form of the answer.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct FindingOut {
    /// `high`, `medium`, `low` or `note`.
    pub severity: &'static str,
    /// A short title.
    pub title: String,
    /// The explanation.
    pub text: String,
    /// The path of the sent file the finding is about.
    pub file: Option<String>,
    /// First line, counted from 1 in the file; none if the model named lines that were not sent.
    pub first_line: Option<u32>,
    /// Last line.
    pub last_line: Option<u32>,
}

/// The answer of `symbols.review_ai_cancel`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub struct ReviewCancelOut {
    /// Whether the review was running and is stopped now.
    pub cancelled: bool,
}

/// What a review would send: the text and where it comes from.
pub(super) struct Prepared {
    pub(super) detail: codeskimr_application::ports::SymbolDetail,
    pub(super) unit: bool,
    /// The set of files of a unit; empty for a symbol.
    pub(super) files: Vec<UnitFile>,
    /// The numbers of the files that are sent, ascending; empty for a symbol.
    pub(super) selected: Vec<u32>,
    pub(super) language: String,
    pub(super) payload: String,
    pub(super) sent: Vec<SentFile>,
    pub(super) ranges: Vec<SentRange>,
    pub(super) lines: u32,
    pub(super) chars: u32,
    pub(super) settings: ExplainAi,
}

/// The four commands share one set of ports.
pub struct ReviewAi {
    pub(super) ports: Arc<ReviewAiPorts>,
}

macro_rules! review_command {
    ($name:ident, $input:ty, $output:ty, $id:expr, $title:expr, $desc:expr, $method:ident) => {
        /// A command of the AI code review (ADR 0257).
        pub struct $name {
            pub(super) ports: Arc<ReviewAiPorts>,
        }

        impl Command for $name {
            type Input = $input;
            type Output = $output;

            const DESCRIPTOR: CommandDescriptor = CommandDescriptor {
                id: CommandId::new($id),
                title_key: $title,
                description_key: $desc,
                shortcut: None,
                read_only: false,
                permission: Permission::ExplainAi,
            };

            const UI_PROOF: UiProof = UiProof::Required;

            fn execute(&self, request: Request<'_, Self>) -> Result<$output, CodedError> {
                ReviewAi {
                    ports: Arc::clone(&self.ports),
                }
                .$method(*request.principal, &request.input)
            }
        }
    };
}

review_command!(
    SymbolReviewAiPreview,
    ReviewPreviewInput,
    ReviewPreviewOut,
    SYMBOLS_REVIEW_AI_PREVIEW,
    SYMBOLS_REVIEW_AI_PREVIEW_TITLE,
    SYMBOLS_REVIEW_AI_PREVIEW_DESCRIPTION,
    preview
);
review_command!(
    SymbolReviewAiStart,
    ReviewStartInput,
    ReviewStartOut,
    SYMBOLS_REVIEW_AI_START,
    SYMBOLS_REVIEW_AI_START_TITLE,
    SYMBOLS_REVIEW_AI_START_DESCRIPTION,
    start
);
review_command!(
    SymbolReviewAiGet,
    ReviewRef,
    ReviewGetOut,
    SYMBOLS_REVIEW_AI_GET,
    SYMBOLS_REVIEW_AI_GET_TITLE,
    SYMBOLS_REVIEW_AI_GET_DESCRIPTION,
    get
);
review_command!(
    SymbolReviewAiCancel,
    ReviewRef,
    ReviewCancelOut,
    SYMBOLS_REVIEW_AI_CANCEL,
    SYMBOLS_REVIEW_AI_CANCEL_TITLE,
    SYMBOLS_REVIEW_AI_CANCEL_DESCRIPTION,
    cancel
);

/// The input of the reading of the symbol.
fn read_input(ask: &ReviewAsk) -> ExplainInput {
    ExplainInput {
        project: ask.project,
        symbol: ask.symbol,
        name: ask.name.clone(),
        mode: ExplainMode::Code,
    }
}

/// The number of lines or characters as a `u32`.
fn count(value: usize) -> u32 {
    u32::try_from(value).unwrap_or(u32::MAX)
}

impl ReviewAi {
    /// What the review of `ask` would send, built from the files as they are now.
    pub(super) fn prepare(
        &self,
        principal: Principal,
        ask: &ReviewAsk,
    ) -> Result<Prepared, CodedError> {
        let settings = settings_in_use(principal, self.ports.settings.as_ref())?;
        codeskimr_application::access::require(&principal, Permission::ReadSource)?;
        let reader = SymbolExplain {
            ports: Arc::clone(&self.ports.explain),
        };
        let explorer = &self.ports.explain.explorer;
        let snapshot = explorer.newest(ask.project)?.id;
        let detail = reader.find(snapshot, &read_input(ask))?;
        if is_unit(detail.symbol.kind) {
            self.prepare_unit(ask, (detail, snapshot), settings)
        } else {
            self.prepare_symbol(principal, ask, settings)
        }
    }

    /// A symbol with a body or a type: its whole text with the line numbers of its file.
    fn prepare_symbol(
        &self,
        principal: Principal,
        ask: &ReviewAsk,
        settings: ExplainAi,
    ) -> Result<Prepared, CodedError> {
        let reader = SymbolExplain {
            ports: Arc::clone(&self.ports.explain),
        };
        let code = reader.read_declared(principal, &read_input(ask))?;
        let first = code.span.0.saturating_add(LINE_OFFSET);
        let lines = code.lines().to_vec();
        let payload = numbered_lines(&lines, first);
        check_size(&payload, settings.review_max_chars)?;
        if super::review_ai_files::holds_secret_text(&code.text()) || redact(&payload) != payload {
            return Err(CodedError::new(ErrorCode::CodeHoldsASecret));
        }
        let last = first.saturating_add(count(lines.len()).saturating_sub(1));
        Ok(Prepared {
            language: code.detail.language.to_string(),
            detail: code.detail,
            unit: false,
            files: Vec::new(),
            selected: Vec::new(),
            lines: count(lines.len()),
            chars: count(payload.chars().count()),
            ranges: vec![SentRange {
                file: None,
                first,
                last,
            }],
            sent: vec![SentFile {
                id: 0,
                path: None,
                first_line: first,
                lines,
            }],
            payload,
            settings,
        })
    }

    /// A module or a namespace: the files that are ticked, each introduced by its path.
    fn prepare_unit(
        &self,
        ask: &ReviewAsk,
        (detail, snapshot): (
            codeskimr_application::ports::SymbolDetail,
            codeskimr_domain::SnapshotId,
        ),
        settings: ExplainAi,
    ) -> Result<Prepared, CodedError> {
        let explorer = &self.ports.explain.explorer;
        let project = explorer.projects.project(ProjectId::new(ask.project))?;
        let root = folder_of(&project.source)?;
        let files = unit_files(explorer, (root, snapshot), (&detail, &settings))?;
        let selected = choose(&files, ask.files.as_deref())?;
        let chosen: Vec<&UnitFile> = selected
            .iter()
            .filter_map(|id| files.get(*id as usize))
            .collect();
        let payload = chosen
            .iter()
            .map(|file| file.block())
            .collect::<Vec<_>>()
            .join(REVIEW_FILE_GAP);
        check_size(&payload, settings.review_max_chars)?;
        let sent = chosen.iter().map(|file| sent_file(file)).collect();
        let ranges = chosen.iter().map(|file| range_of(file)).collect();
        Ok(Prepared {
            language: languages_of(&chosen),
            lines: count(chosen.iter().map(|file| file.lines.len()).sum()),
            chars: count(payload.chars().count()),
            detail,
            unit: true,
            files,
            selected,
            payload,
            sent,
            ranges,
            settings,
        })
    }
}

/// The numbers of the files that are sent: the ones asked for, each of which must be in the set
/// and may be sent, or the files that are on by default. Anything else is refused: no file that
/// the server did not offer is ever read.
fn choose(files: &[UnitFile], asked: Option<&[u32]>) -> Result<Vec<u32>, CodedError> {
    let mut chosen: Vec<u32> = match asked {
        None => files
            .iter()
            .filter(|file| file.status == super::review_ai_files::FileStatus::Included)
            .map(|file| file.id)
            .collect(),
        Some(ids) => ids.to_vec(),
    };
    chosen.sort_unstable();
    chosen.dedup();
    let allowed = |id: &u32| {
        files
            .get(*id as usize)
            .is_some_and(|file| file.status.can_be_sent())
    };
    if chosen.iter().all(allowed) {
        Ok(chosen)
    } else {
        Err(CodedError::new(ErrorCode::ToolArgumentsInvalid))
    }
}

/// The text is refused, not cut, if it has more than `max` characters.
fn check_size(payload: &str, max: u32) -> Result<(), CodedError> {
    let longest = usize::try_from(max).unwrap_or(usize::MAX);
    if payload.chars().count() > longest {
        return Err(CodedError::new(ErrorCode::ReviewTooLongToSend));
    }
    Ok(())
}

/// A file of a unit as it is kept next to the result.
fn sent_file(file: &UnitFile) -> SentFile {
    SentFile {
        id: file.id,
        path: Some(file.path.clone()),
        first_line: LINE_OFFSET,
        lines: file.lines.clone(),
    }
}

/// The lines of a file that were sent.
fn range_of(file: &UnitFile) -> SentRange {
    SentRange {
        file: Some(file.path.clone()),
        first: LINE_OFFSET,
        last: count(file.lines.len()),
    }
}

/// The languages of the files, each once, in the order of their names.
fn languages_of(files: &[&UnitFile]) -> String {
    let mut names: Vec<&str> = files.iter().map(|file| file.language.as_str()).collect();
    names.sort_unstable();
    names.dedup();
    names.join(", ")
}

/// The model that is asked for `provider`.
fn model_of(settings: &ExplainAi) -> &str {
    match settings.provider {
        AiProvider::Local => &settings.local_model,
        _ => &settings.anthropic_model,
    }
}

/// The request that the provider gets for a review, for the instruction and the call.
pub(super) fn request_of<'a>(
    language: &'a str,
    code: &'a str,
    (focus, answer_language): (ReviewFocus, AnswerLanguage),
) -> AiRequest<'a> {
    AiRequest {
        language,
        code,
        output: codeskimr_application::ports::AiOutput::Explanation,
        subject: AiSubject::Body,
        level: DetailLevel::Precise,
        answer_language,
        review: Some(focus),
    }
}

impl ReviewAi {
    /// What the review would send, with the digest that a start needs.
    pub(super) fn preview(
        &self,
        principal: Principal,
        input: &ReviewPreviewInput,
    ) -> Result<ReviewPreviewOut, CodedError> {
        let prepared = self.prepare(principal, &input.ask)?;
        let instruction = self.instruction_of(&prepared, &input.ask);
        let number = self.ports.store.next_number();
        let digest = self.digest_of(&prepared, (&input.ask, &instruction), &number)?;
        self.ports.store.issue(&digest, &number);
        let file_text = Self::file_text(&prepared, input.view_file)?;
        let symbol = prepared.detail.symbol.id.get();
        Ok(ReviewPreviewOut {
            symbol,
            name: prepared.detail.symbol.qualified_name.to_string(),
            kind: prepared.detail.symbol.kind.label(),
            language: prepared.language.clone(),
            provider: provider_label(prepared.settings.provider),
            model: model_of(&prepared.settings).to_owned(),
            unit: prepared.unit,
            lines: prepared.lines,
            chars: prepared.chars,
            tokens_estimate: estimated_tokens(prepared.chars),
            max_chars: prepared.settings.review_max_chars,
            key_check: KEY_CHECK_CLEAN,
            instruction,
            code: code_out(&prepared.sent, false),
            files: files_out(&prepared),
            file_text,
            confirm_needed_files: prepared.unit.then(|| count(prepared.selected.len())),
            notice_provider_keeps_text: true,
            running_id: self.ports.store.running_of(input.ask.project, symbol),
            digest,
        })
    }

    /// The instruction that goes with the code.
    pub(super) fn instruction_of(&self, prepared: &Prepared, ask: &ReviewAsk) -> String {
        let request = request_of(
            &prepared.language,
            &prepared.payload,
            (ask.focus, ask.answer_language),
        );
        self.ports.provider.instruction(&request)
    }

    /// The exact text of the file `view` of the set, which must be one that may be sent.
    fn file_text(
        prepared: &Prepared,
        view: Option<u32>,
    ) -> Result<Option<Vec<CodeLineOut>>, CodedError> {
        let Some(view) = view else { return Ok(None) };
        let file = prepared
            .files
            .get(view as usize)
            .filter(|file| file.status.can_be_sent())
            .ok_or_else(|| CodedError::new(ErrorCode::ToolArgumentsInvalid))?;
        Ok(Some(lines_out(&file.lines, LINE_OFFSET)))
    }

    /// The digest of what the preview shows. It is over the project, the symbol, the choice of
    /// files, the provider with its model and address, the language, the focus, the instruction
    /// and the exact text with the file headers, and over `number`, which makes it valid for one
    /// preview and so for one start.
    pub(super) fn digest_of(
        &self,
        prepared: &Prepared,
        (ask, instruction): (&ReviewAsk, &str),
        number: &str,
    ) -> Result<String, CodedError> {
        let settings = &prepared.settings;
        let endpoint = match settings.provider {
            AiProvider::Local => settings.local_endpoint.as_str(),
            _ => <&str>::default(),
        };
        let choice = prepared
            .selected
            .iter()
            .filter_map(|id| prepared.files.get(*id as usize))
            .map(|file| format!("{}{REVIEW_FILE_KEY_JOIN}{}", file.id, file.path))
            .collect::<Vec<_>>()
            .join(LINE_JOIN);
        let project = ask.project.to_string();
        let symbol = prepared.detail.symbol.id.get().to_string();
        let focus = serde_json::to_string(&ask.focus).unwrap_or_default();
        let language = serde_json::to_string(&ask.answer_language).unwrap_or_default();
        let hash = self.ports.digest.digest(&[
            &project,
            &symbol,
            &choice,
            provider_label(settings.provider),
            model_of(settings),
            endpoint,
            &prepared.language,
            &focus,
            &language,
            instruction,
            &prepared.payload,
            number,
        ])?;
        Ok(hash.as_str().to_owned())
    }
}

/// The lines with their numbers, counted from `first`.
fn lines_out(lines: &[String], first: u32) -> Vec<CodeLineOut> {
    lines
        .iter()
        .zip(first..)
        .map(|(text, line)| CodeLineOut {
            line,
            text: text.clone(),
        })
        .collect()
}

/// The code of one symbol, or nothing for a unit (`unit_files` says whether `sent` holds files).
fn code_out(sent: &[SentFile], unit: bool) -> Vec<CodeLineOut> {
    match sent {
        [one] if !unit && one.path.is_none() => lines_out(&one.lines, one.first_line),
        _ => Vec::new(),
    }
}

/// The set of files of a unit with what each adds to the text.
fn files_out(prepared: &Prepared) -> Vec<FileOut> {
    prepared
        .files
        .iter()
        .map(|file| FileOut {
            id: file.id,
            path: file.path.clone(),
            lines: count(file.lines.len()),
            chars: count(if file.status.can_be_sent() {
                file.block().chars().count()
            } else {
                0
            }),
            status: file.status.label(),
            reason: file.status.reason(),
            selected: prepared.selected.contains(&file.id),
        })
        .collect()
}
