//! The AI code review (ADR 0257): who may ask, what is sent and what is not, what a start needs,
//! and that nothing of it stays anywhere but in memory.

use std::fs;
use std::io::Write;
use std::num::NonZeroU32;
use std::path::Path;
use std::sync::{Arc, Condvar, Mutex};
use std::time::{Duration, Instant};

use codeskimr_application::activity::Activity;
use codeskimr_application::config::{AiProvider, Config};
use codeskimr_application::error::CodedError;
use codeskimr_application::events::EventBus;
use codeskimr_application::ports::{AiAnswer, AiExplainer, AiRequest, ExplainAi, ReviewFocus};
use codeskimr_application::registry::{Command, UiProof};
use codeskimr_codes::{Coded, ErrorCode};
use codeskimr_domain::{JobKind, JobStatus, Principal};
use codeskimr_storage::SqliteStore;
use serde_json::json;

use codeskimr_screens::explain_inflight::AiInflight;
use codeskimr_screens::review_ai::{
    ReviewAi, ReviewAsk, ReviewGetOut, ReviewPreviewInput, ReviewPreviewOut, ReviewRef,
    ReviewStartInput, SymbolReviewAiCancel, SymbolReviewAiGet, SymbolReviewAiPreview,
    SymbolReviewAiStart,
};

use crate::job_mirror::now_ms;
use crate::principal;
use crate::ui_commands::tests::{Fixture, added, member_id};
use crate::ui_commands::{review_ai_ports, symbol_explain_ports};

/// The token that the secret check must catch.
const TOKEN: &str = "ghp_0123456789abcdefghijklmnopqrstuvwxyz0123";
/// A line that only the answer of the model holds; it must be found nowhere on disk.
const ANSWER_MARK: &str = "ANSWER-MARK-8812";
/// A line that only the code holds; it must be found nowhere on disk.
const CODE_MARK: &str = "CODE-MARK-4471";

/// One request the provider got.
#[derive(Debug, Clone)]
struct Asked {
    language: String,
    code: String,
    focus: Option<ReviewFocus>,
    max_output_tokens: u32,
}

/// A provider that records what it was asked and answers one fixed text, after the gate is open.
struct Provider {
    asked: Mutex<Vec<Asked>>,
    answer: Mutex<Result<String, ErrorCode>>,
    gate: Arc<(Mutex<bool>, Condvar)>,
}

impl Provider {
    fn new(answer: Result<String, ErrorCode>, open: bool) -> Arc<Self> {
        Arc::new(Self {
            asked: Mutex::new(Vec::new()),
            answer: Mutex::new(answer),
            gate: Arc::new((Mutex::new(open), Condvar::new())),
        })
    }

    fn open(&self) {
        *self.gate.0.lock().unwrap() = true;
        self.gate.1.notify_all();
    }

    fn asked(&self) -> Vec<Asked> {
        self.asked.lock().unwrap().clone()
    }
}

impl AiExplainer for Provider {
    fn instruction(&self, request: &AiRequest<'_>) -> String {
        format!("review instruction for {:?}", request.review)
    }

    fn explain(
        &self,
        settings: &ExplainAi,
        request: &AiRequest<'_>,
    ) -> Result<AiAnswer, CodedError> {
        self.asked.lock().unwrap().push(Asked {
            language: request.language.to_owned(),
            code: request.code.to_owned(),
            focus: request.review,
            max_output_tokens: settings.max_output_tokens,
        });
        let (lock, signal) = &*self.gate;
        let mut open = lock.lock().unwrap();
        while !*open {
            open = signal.wait(open).unwrap();
        }
        match self.answer.lock().unwrap().clone() {
            Ok(text) => Ok(AiAnswer {
                text,
                model: "review-model".to_owned(),
                cut_off: false,
            }),
            Err(code) => Err(CodedError::new(code)),
        }
    }
}

/// The findings of a model: one about the first line of Calculator.cs.
fn findings_answer() -> String {
    json!([
        {"severity": "high", "title": "Overflow", "text": ANSWER_MARK, "file": "Calculator.cs",
         "first_line": 5, "last_line": 5},
        {"severity": "low", "title": "Outside", "text": "no such place", "file": "../../etc/passwd",
         "first_line": 1, "last_line": 2}
    ])
    .to_string()
}

/// The pieces of one test.
struct Review {
    fixture: Fixture,
    command: ReviewAi,
    provider: Arc<Provider>,
    activity: Activity,
    /// The settings as the program holds them now; a test may change them after the preview.
    settings: Arc<Mutex<ExplainAi>>,
}

/// More files for the unit `Demo`: a second class, a generated one, one with a sensitive name,
/// one with a secret in it, and one that holds a mark.
fn more_files(fixture: &Fixture) {
    let dir = fixture.root.path().join("app");
    let class = |name: &str, body: &str| {
        format!("namespace Demo;\n\npublic class {name}\n{{\n    {body}\n}}\n")
    };
    let files = [
        ("Extra.cs", class("Extra", &format!("// {CODE_MARK}"))),
        ("Thing.g.cs", class("Thing", "// generated")),
        (
            "Credentials.cs",
            class("Credentials", "// the file name alone is enough"),
        ),
        (
            "Leak.cs",
            class("Leak", &format!("string key = \"{TOKEN}\";")),
        ),
    ];
    for (name, text) in files {
        fs::write(dir.join(name), text).unwrap();
    }
}

fn review_with(
    fixture: Fixture,
    edit: impl FnOnce(&mut ExplainAi),
    provider: Arc<Provider>,
) -> Review {
    let store =
        Arc::new(SqliteStore::open(&fixture.locations.database(), NonZeroU32::MIN).unwrap());
    let mut config = Config::defaults().unwrap();
    config.explain.ai.enabled = true;
    config.explain.ai.provider = AiProvider::Anthropic;
    edit(&mut config.explain.ai);
    let settings = Arc::new(Mutex::new(config.explain.ai.clone()));
    let current = Arc::clone(&settings);
    let activity = Activity::new(EventBus::new(), now_ms);
    let ports = review_ai_ports(
        symbol_explain_ports(&store, &config, &fixture.locations),
        (
            Arc::clone(&provider) as Arc<dyn AiExplainer>,
            Arc::new(move || current.lock().unwrap().clone()),
            Arc::new(AiInflight::default()),
        ),
        Some(activity.clone()),
    );
    Review {
        fixture,
        command: ReviewAi::new(Arc::new(ports)),
        provider,
        activity,
        settings,
    }
}

fn ask_for(project: u64, name: &str) -> ReviewAsk {
    ReviewAsk {
        project,
        symbol: None,
        name: Some(name.to_owned()),
        focus: ReviewFocus::General,
        answer_language: codeskimr_application::ports::AnswerLanguage::En,
        files: None,
    }
}

fn who() -> Principal {
    principal::browser_client()
}

impl Review {
    fn preview(&self, ask: &ReviewAsk) -> Result<ReviewPreviewOut, ErrorCode> {
        let input = ReviewPreviewInput {
            ask: ask.clone(),
            view_file: None,
        };
        self.command.preview(who(), &input).map_err(|e| e.code())
    }

    fn start(&self, ask: &ReviewAsk, digest: &str, confirm: Option<u32>) -> Result<u64, ErrorCode> {
        let input = ReviewStartInput {
            ask: ask.clone(),
            digest: digest.to_owned(),
            confirm_files: confirm,
        };
        self.command
            .start(who(), &input)
            .map(|out| out.id)
            .map_err(|e| e.code())
    }

    /// Previews and starts with what the preview says, as the page does.
    fn run(&self, ask: &ReviewAsk) -> Result<u64, ErrorCode> {
        let shown = self.preview(ask)?;
        self.start(ask, &shown.digest, shown.confirm_needed_files)
    }

    fn get(&self, project: u64, id: u64) -> Result<ReviewGetOut, ErrorCode> {
        self.command
            .get(who(), &ReviewRef { project, id })
            .map_err(|e| e.code())
    }

    /// Waits until the review has left the state `running`.
    fn finished(&self, project: u64, id: u64) -> Result<ReviewGetOut, ErrorCode> {
        let until = Instant::now() + Duration::from_secs(20);
        loop {
            match self.get(project, id) {
                Ok(out) if out.state == "running" && Instant::now() < until => {
                    std::thread::sleep(Duration::from_millis(20));
                }
                other => return other,
            }
        }
    }
}

/// A review of the function `Add`, with the settings edited by `edit`.
fn single_with(edit: impl FnOnce(&mut ExplainAi), provider: Arc<Provider>) -> (Review, u64, u64) {
    let fixture = Fixture::new();
    let project = added(&fixture);
    let add = member_id(&fixture, project, "Add").as_u64().unwrap();
    (review_with(fixture, edit, provider), project, add)
}

fn single() -> (Review, u64, u64) {
    single_with(|_| (), Provider::new(Ok(findings_answer()), true))
}

fn unit() -> (Review, u64) {
    let fixture = Fixture::new();
    more_files(&fixture);
    let project = added(&fixture);
    (
        review_with(fixture, |_| (), Provider::new(Ok(findings_answer()), true)),
        project,
    )
}

fn by_symbol(project: u64, symbol: u64) -> ReviewAsk {
    ReviewAsk {
        name: None,
        symbol: Some(symbol),
        ..ask_for(project, "")
    }
}

#[test]
fn a_symbol_is_sent_whole_with_line_numbers_and_without_a_path() {
    let (review, project, add) = single();
    let ask = by_symbol(project, add);
    let shown = review.preview(&ask).unwrap();
    assert!(!shown.unit && shown.files.is_empty() && shown.key_check == "clean");
    assert_eq!(shown.code[0].line, 5);
    assert!(shown.code[0].text.contains("public int Add"));
    let id = review.start(&ask, &shown.digest, None).unwrap();
    let done = review.finished(project, id).unwrap();
    assert_eq!(done.state, "done");
    let asked = review.provider.asked();
    assert_eq!(asked.len(), 1);
    assert_eq!(asked[0].language, "csharp");
    assert_eq!(
        asked[0].code,
        "5:     public int Add(int a, int b) { return a + b; }"
    );
    assert_eq!(asked[0].focus, Some(ReviewFocus::General));
    let root = review.fixture.root.path().to_string_lossy().into_owned();
    assert!(!asked[0].code.contains(&root) && !asked[0].code.contains("Calculator.cs"));
}

#[test]
fn the_limits_of_the_review_count_and_not_those_of_the_explanation() {
    let fixture = Fixture::new();
    let project = added(&fixture);
    let add = member_id(&fixture, project, "Add").as_u64().unwrap();
    let provider = Provider::new(Ok("[]".to_owned()), true);
    let review = review_with(
        fixture,
        |settings| {
            settings.max_chars = 1;
            settings.max_output_tokens = 7;
            settings.review_max_output_tokens = 9_999;
        },
        provider,
    );
    let ask = by_symbol(project, add);
    let id = review.run(&ask).unwrap();
    assert_eq!(review.finished(project, id).unwrap().state, "done");
    assert_eq!(review.provider.asked()[0].max_output_tokens, 9_999);
}

#[test]
fn a_finding_is_linked_only_where_the_code_was_sent() {
    let (review, project, add) = single();
    let id = review.run(&by_symbol(project, add)).unwrap();
    let done = review.finished(project, id).unwrap();
    assert_eq!(done.model.as_deref(), Some("review-model"));
    assert_eq!(done.findings.len(), 2);
    assert_eq!(done.findings[0].severity, "high");
    assert_eq!(
        (done.findings[0].first_line, done.findings[0].last_line),
        (Some(5), Some(5))
    );
    assert_eq!(done.findings[1].first_line, None);
    assert_eq!(done.findings[1].file, None);
    assert_eq!(done.code[0].line, 5);
}

#[test]
fn a_unit_sends_its_ticked_files_each_with_a_relative_header() {
    let (review, project) = unit();
    let ask = ask_for(project, "Demo");
    let shown = review.preview(&ask).unwrap();
    assert!(shown.unit && shown.code.is_empty());
    let status = |path: &str| {
        let file = shown.files.iter().find(|file| file.path == path).unwrap();
        (file.status, file.reason, file.selected)
    };
    assert_eq!(status("Calculator.cs"), ("included", None, true));
    assert_eq!(status("Extra.cs"), ("included", None, true));
    assert_eq!(status("Thing.g.cs"), ("generated", None, false));
    assert_eq!(status("Credentials.cs"), ("left_out", Some("name"), false));
    assert_eq!(status("Leak.cs"), ("left_out", Some("content"), false));
    assert_eq!(shown.confirm_needed_files, Some(2));
    let id = review.start(&ask, &shown.digest, Some(2)).unwrap();
    assert_eq!(review.finished(project, id).unwrap().state, "done");
    let sent = review.provider.asked()[0].code.clone();
    assert!(sent.starts_with("File: Calculator.cs\n1: namespace Demo;"));
    assert!(sent.contains("\n\nFile: Extra.cs\n"));
    for absent in [TOKEN, "Thing", "Credentials", "Leak", "the file name alone"] {
        assert!(!sent.contains(absent), "{absent}");
    }
    let root = review.fixture.root.path().to_string_lossy().into_owned();
    assert!(!sent.contains(&root));
}

#[test]
fn a_file_that_looks_generated_can_be_ticked_and_then_it_is_sent() {
    let (review, project) = unit();
    let mut ask = ask_for(project, "Demo");
    let shown = review.preview(&ask).unwrap();
    let generated = shown
        .files
        .iter()
        .find(|file| file.path == "Thing.g.cs")
        .unwrap()
        .id;
    ask.files = Some(vec![generated]);
    let again = review.preview(&ask).unwrap();
    assert_eq!(again.confirm_needed_files, Some(1));
    review.start(&ask, &again.digest, Some(1)).unwrap();
    let id = review.finished(project, 1).unwrap().id;
    assert!(review.get(project, id).is_ok());
    assert!(
        review.provider.asked()[0]
            .code
            .starts_with("File: Thing.g.cs")
    );
}

#[test]
fn a_file_that_the_server_did_not_offer_or_that_is_left_out_is_never_read() {
    let (review, project) = unit();
    let shown = review.preview(&ask_for(project, "Demo")).unwrap();
    let left_out: Vec<u32> = shown
        .files
        .iter()
        .filter(|file| file.status == "left_out")
        .map(|file| file.id)
        .collect();
    assert_eq!(left_out.len(), 2);
    for files in [
        vec![9_999],
        vec![left_out[0]],
        vec![0, left_out[1]],
        vec![u32::MAX],
    ] {
        let mut ask = ask_for(project, "Demo");
        ask.files = Some(files);
        assert_eq!(
            review.preview(&ask).unwrap_err(),
            ErrorCode::ToolArgumentsInvalid
        );
    }
    let mut view = ReviewPreviewInput {
        ask: ask_for(project, "Demo"),
        view_file: Some(left_out[0]),
    };
    let error = review.command.preview(who(), &view).unwrap_err();
    assert_eq!(error.code(), ErrorCode::ToolArgumentsInvalid);
    view.view_file = Some(0);
    let text = review
        .command
        .preview(who(), &view)
        .unwrap()
        .file_text
        .unwrap();
    assert_eq!(text[0].text, "namespace Demo;");
    assert!(review.provider.asked().is_empty());
}

#[test]
fn a_link_that_leads_out_of_the_root_never_becomes_a_member_that_is_sent() {
    let fixture = Fixture::new();
    more_files(&fixture);
    let project = added(&fixture);
    let outside = tempfile::tempdir().unwrap();
    let secret = outside.path().join("outside.cs");
    fs::write(&secret, "// text outside of the project\n").unwrap();
    let target = fixture.root.path().join("app/Extra.cs");
    fs::remove_file(&target).unwrap();
    make_link(&secret, &target);
    let review = review_with(fixture, |_| (), Provider::new(Ok("[]".to_owned()), true));
    let shown = review.preview(&ask_for(project, "Demo")).unwrap();
    let extra = shown
        .files
        .iter()
        .find(|file| file.path == "Extra.cs")
        .unwrap();
    assert_eq!(
        (extra.status, extra.reason),
        ("left_out", Some("unreadable"))
    );
    let id = review
        .start(
            &ask_for(project, "Demo"),
            &shown.digest,
            Some(shown.confirm_needed_files.unwrap()),
        )
        .unwrap();
    review.finished(project, id).unwrap();
    assert!(
        !review.provider.asked()[0]
            .code
            .contains("outside of the project")
    );
}

#[cfg(unix)]
fn make_link(target: &Path, link: &Path) {
    std::os::unix::fs::symlink(target, link).unwrap();
}

#[cfg(windows)]
fn make_link(target: &Path, link: &Path) {
    if std::os::windows::fs::symlink_file(target, link).is_err() {
        fs::copy(target, link).unwrap();
    }
}

#[test]
fn a_text_above_the_limit_is_refused_and_not_cut() {
    let fixture = Fixture::new();
    more_files(&fixture);
    let project = added(&fixture);
    let review = review_with(
        fixture,
        |s| s.review_max_chars = 60,
        Provider::new(Ok("[]".to_owned()), true),
    );
    let error = review.preview(&ask_for(project, "Demo")).unwrap_err();
    assert_eq!(error, ErrorCode::ReviewTooLongToSend);
    let mut one = ask_for(project, "Demo");
    one.files = Some(vec![]);
    assert!(
        review.preview(&one).is_ok(),
        "deselecting files makes the text smaller"
    );
    assert!(review.provider.asked().is_empty());
    let (single, project, add) = single_with_limit(10);
    let refused = single.preview(&by_symbol(project, add)).unwrap_err();
    assert_eq!(refused, ErrorCode::ReviewTooLongToSend);
}

fn single_with_limit(limit: u32) -> (Review, u64, u64) {
    single_with(
        |s| s.review_max_chars = limit,
        Provider::new(Ok("[]".to_owned()), true),
    )
}

#[test]
fn a_symbol_that_looks_like_a_secret_is_refused_as_before() {
    let fixture = Fixture::new();
    let leak = format!(
        "namespace Demo;\n\npublic class Calculator\n{{\n    public string Key() {{ return \"{TOKEN}\"; }}\n}}\n"
    );
    fs::write(fixture.root.path().join("app/Calculator.cs"), leak).unwrap();
    let project = added(&fixture);
    let key = member_id(&fixture, project, "Key").as_u64().unwrap();
    let review = review_with(fixture, |_| (), Provider::new(Ok("[]".to_owned()), true));
    assert_eq!(
        review.preview(&by_symbol(project, key)).unwrap_err(),
        ErrorCode::CodeHoldsASecret
    );
    assert!(review.provider.asked().is_empty());
}

#[test]
fn a_start_needs_the_digest_of_a_preview_and_uses_it_up() {
    let (review, project, add) = single();
    let ask = by_symbol(project, add);
    for digest in ["", "not-a-digest"] {
        assert_eq!(
            review.start(&ask, digest, None).unwrap_err(),
            ErrorCode::AiPreviewNotConfirmed
        );
    }
    let shown = review.preview(&ask).unwrap();
    let id = review.start(&ask, &shown.digest, None).unwrap();
    review.finished(project, id).unwrap();
    assert_eq!(
        review.start(&ask, &shown.digest, None).unwrap_err(),
        ErrorCode::AiPreviewNotConfirmed,
        "the digest is used up by one start"
    );
    assert_eq!(review.provider.asked().len(), 1);
    let other = review.preview(&ask).unwrap();
    assert_ne!(
        other.digest, shown.digest,
        "two previews of the same text differ"
    );
}

#[test]
fn the_digest_is_bound_to_the_focus_the_choice_of_files_and_the_text() {
    let (review, project) = unit();
    let ask = ask_for(project, "Demo");
    let shown = review.preview(&ask).unwrap();
    let mut other_focus = ask.clone();
    other_focus.focus = ReviewFocus::Performance;
    let mut other_files = ask.clone();
    other_files.files = Some(vec![0]);
    for changed in [&other_focus, &other_files] {
        let error = review.start(changed, &shown.digest, Some(2)).unwrap_err();
        assert_eq!(error, ErrorCode::AiPreviewNotConfirmed);
    }
    fs::write(
        review.fixture.root.path().join("app/Extra.cs"),
        "namespace Demo;\n\npublic class Extra {}\n",
    )
    .unwrap();
    let fresh = review.preview(&ask).unwrap();
    fs::write(
        review.fixture.root.path().join("app/Extra.cs"),
        "namespace Demo;\n\npublic class Extra { int x; }\n",
    )
    .unwrap();
    let error = review.start(&ask, &fresh.digest, Some(2)).unwrap_err();
    assert_eq!(
        error,
        ErrorCode::AiPreviewNotConfirmed,
        "a file that changed since the preview"
    );
    assert!(review.provider.asked().is_empty());
}

#[test]
fn a_unit_needs_the_confirmation_of_its_number_of_files() {
    let (review, project) = unit();
    let ask = ask_for(project, "Demo");
    for confirm in [None, Some(1), Some(3)] {
        let shown = review.preview(&ask).unwrap();
        let error = review.start(&ask, &shown.digest, confirm).unwrap_err();
        assert_eq!(error, ErrorCode::AiPreviewNotConfirmed, "{confirm:?}");
    }
    let mut nothing = ask_for(project, "Demo");
    nothing.files = Some(Vec::new());
    let shown = review.preview(&nothing).unwrap();
    assert_eq!(
        review.start(&nothing, &shown.digest, Some(0)).unwrap_err(),
        ErrorCode::ToolArgumentsInvalid
    );
    assert!(review.provider.asked().is_empty());
}

#[test]
fn a_digest_is_bound_to_the_model_that_the_preview_named() {
    let (review, project, add) = single();
    let ask = by_symbol(project, add);
    let shown = review.preview(&ask).unwrap();
    review.settings.lock().unwrap().anthropic_model = "another-model".to_owned();
    assert_eq!(
        review.start(&ask, &shown.digest, None).unwrap_err(),
        ErrorCode::AiPreviewNotConfirmed
    );
    assert!(review.provider.asked().is_empty());
}

#[test]
fn only_the_browser_holds_the_right_to_the_four_commands() {
    let (review, project, add) = single();
    let ask = by_symbol(project, add);
    for caller in [
        principal::remote_client(),
        principal::reader(),
        principal::nobody(),
    ] {
        let preview = ReviewPreviewInput {
            ask: ask.clone(),
            view_file: None,
        };
        let start = ReviewStartInput {
            ask: ask.clone(),
            digest: String::new(),
            confirm_files: None,
        };
        let reference = ReviewRef { project, id: 1 };
        assert_eq!(
            review.command.preview(caller, &preview).unwrap_err().code(),
            ErrorCode::PermissionDenied
        );
        assert_eq!(
            review.command.start(caller, &start).unwrap_err().code(),
            ErrorCode::PermissionDenied
        );
        assert_eq!(
            review.command.get(caller, &reference).unwrap_err().code(),
            ErrorCode::PermissionDenied
        );
        assert_eq!(
            review
                .command
                .cancel(caller, &reference)
                .unwrap_err()
                .code(),
            ErrorCode::PermissionDenied
        );
    }
    assert!(review.provider.asked().is_empty());
}

#[test]
fn every_command_of_the_review_wants_the_proof_of_the_ui_and_none_is_read_only() {
    let proofs = [
        <SymbolReviewAiPreview as Command>::UI_PROOF,
        <SymbolReviewAiStart as Command>::UI_PROOF,
        <SymbolReviewAiGet as Command>::UI_PROOF,
        <SymbolReviewAiCancel as Command>::UI_PROOF,
    ];
    let read_only = [
        <SymbolReviewAiPreview as Command>::DESCRIPTOR.read_only,
        <SymbolReviewAiStart as Command>::DESCRIPTOR.read_only,
        <SymbolReviewAiGet as Command>::DESCRIPTOR.read_only,
        <SymbolReviewAiCancel as Command>::DESCRIPTOR.read_only,
    ];
    assert!(proofs.iter().all(|proof| *proof == UiProof::Required));
    assert!(read_only.iter().all(|flag| !flag));
}

#[test]
fn nothing_is_sent_while_the_switch_is_off_or_no_provider_is_chosen() {
    for (enabled, provider, expected) in [
        (
            false,
            AiProvider::Anthropic,
            ErrorCode::AiExplanationSwitchedOff,
        ),
        (true, AiProvider::None, ErrorCode::AiProviderNotSetUp),
    ] {
        let fixture = Fixture::new();
        let project = added(&fixture);
        let add = member_id(&fixture, project, "Add").as_u64().unwrap();
        let review = review_with(
            fixture,
            move |settings| {
                settings.enabled = enabled;
                settings.provider = provider;
            },
            Provider::new(Ok("[]".to_owned()), true),
        );
        assert_eq!(
            review.preview(&by_symbol(project, add)).unwrap_err(),
            expected
        );
        assert!(review.provider.asked().is_empty());
    }
}

#[test]
fn a_review_that_is_gone_or_belongs_to_another_project_is_not_in_memory() {
    let (review, project, add) = single();
    let id = review.run(&by_symbol(project, add)).unwrap();
    review.finished(project, id).unwrap();
    assert_eq!(
        review.get(project + 1, id).unwrap_err(),
        ErrorCode::ReviewNotInMemory
    );
    assert_eq!(
        review.get(project, id + 100).unwrap_err(),
        ErrorCode::ReviewNotInMemory
    );
    let cancel = review.command.cancel(
        who(),
        &ReviewRef {
            project,
            id: id + 100,
        },
    );
    assert_eq!(cancel.unwrap_err().code(), ErrorCode::ReviewNotInMemory);
}

#[test]
fn a_review_that_runs_shows_in_the_job_list_with_its_symbol_and_number() {
    let (review, project, add) = single_with(|_| (), Provider::new(Ok(findings_answer()), false));
    let ask = by_symbol(project, add);
    let id = review.run(&ask).unwrap();
    let rows = review.activity.list();
    assert_eq!(rows.len(), 1);
    assert_eq!(
        (rows[0].kind, rows[0].status),
        (JobKind::AiReview, JobStatus::Running)
    );
    let tag = rows[0].review.clone().unwrap();
    let named = (tag.review, tag.symbol.as_str(), tag.symbol_kind.as_str());
    assert_eq!(named, (id, "Demo.Calculator.Add", "method"));
    assert_eq!(tag.findings, None);
    assert_eq!(review.get(project, id).unwrap().state, "running");
    assert_eq!(review.preview(&ask).unwrap().running_id, Some(id));
    review.provider.open();
    review.finished(project, id).unwrap();
}

#[test]
fn a_review_that_is_stopped_stays_stopped_when_the_answer_comes_late() {
    let (review, project, add) = single_with(|_| (), Provider::new(Ok(findings_answer()), false));
    let id = review.run(&by_symbol(project, add)).unwrap();
    let reference = ReviewRef { project, id };
    assert!(review.command.cancel(who(), &reference).unwrap().cancelled);
    assert_eq!(review.get(project, id).unwrap().state, "cancelled");
    wait_for(|| review.activity.list()[0].status == JobStatus::Cancelled);
    review.provider.open();
    std::thread::sleep(Duration::from_millis(300));
    let kept = review.get(project, id).unwrap();
    assert!(kept.findings.is_empty(), "a late answer is dropped");
    assert_eq!(kept.state, "cancelled");
    assert!(!review.command.cancel(who(), &reference).unwrap().cancelled);
}

#[test]
fn the_stop_of_the_job_list_stops_the_review_too() {
    let (review, project, add) = single_with(|_| (), Provider::new(Ok("[]".to_owned()), false));
    let id = review.run(&by_symbol(project, add)).unwrap();
    let row = review.activity.list()[0].id;
    assert!(review.activity.cancel(row));
    wait_for(|| review.get(project, id).map(|out| out.state) == Ok("cancelled"));
    wait_for(|| review.activity.list()[0].status == JobStatus::Cancelled);
    review.provider.open();
}

fn wait_for(mut done: impl FnMut() -> bool) {
    let until = Instant::now() + Duration::from_secs(20);
    while !done() {
        assert!(Instant::now() < until, "timed out");
        std::thread::sleep(Duration::from_millis(20));
    }
}

#[test]
fn a_finished_review_tells_the_number_of_its_findings_in_the_job_list() {
    let (review, project, add) = single();
    let id = review.run(&by_symbol(project, add)).unwrap();
    review.finished(project, id).unwrap();
    wait_for(|| review.activity.list()[0].status == JobStatus::Finished);
    let tag = review.activity.list()[0].review.clone().unwrap();
    assert_eq!((tag.review, tag.findings), (id, Some(2)));
}

#[test]
fn an_answer_that_is_not_a_list_fails_the_review_without_the_text_of_the_answer() {
    let fixture = Fixture::new();
    let project = added(&fixture);
    let add = member_id(&fixture, project, "Add").as_u64().unwrap();
    let raw = format!("I refuse to answer as a list. {ANSWER_MARK}");
    let review = review_with(fixture, |_| (), Provider::new(Ok(raw), true));
    let id = review.run(&by_symbol(project, add)).unwrap();
    let error = review.command.get(who(), &ReviewRef { project, id });
    let error = wait_failed(&review, project, id, error);
    assert_eq!(error.code(), ErrorCode::AiProviderRefused);
    let shown = format!("{error:?} {error}");
    assert!(!shown.contains(ANSWER_MARK) && !shown.contains(CODE_MARK));
    wait_for(|| review.activity.list()[0].status == JobStatus::Failed);
    assert_eq!(
        review.activity.list()[0].code,
        Some(ErrorCode::AiProviderRefused)
    );
}

/// The error that `get` ends with for a review that fails.
fn wait_failed(
    review: &Review,
    project: u64,
    id: u64,
    first: Result<ReviewGetOut, CodedError>,
) -> CodedError {
    let mut seen = first;
    wait_for(|| {
        seen = review.command.get(who(), &ReviewRef { project, id });
        seen.is_err()
    });
    seen.unwrap_err()
}

#[test]
fn a_provider_that_fails_gives_its_code_and_nothing_else() {
    let (review, project, add) = single_with(
        |_| (),
        Provider::new(Err(ErrorCode::AiProviderUnreachable), true),
    );
    let id = review.run(&by_symbol(project, add)).unwrap();
    let error = wait_failed(
        &review,
        project,
        id,
        review.command.get(who(), &ReviewRef { project, id }),
    );
    assert_eq!(error.code(), ErrorCode::AiProviderUnreachable);
}

#[test]
fn nothing_of_a_review_stays_on_disk_whether_it_is_done_failed_or_stopped() {
    let marks = [CODE_MARK, ANSWER_MARK];
    for how in ["done", "failed", "stopped"] {
        let fixture = Fixture::new();
        more_files(&fixture);
        let project = added(&fixture);
        let answer = match how {
            "failed" => format!("not a list {ANSWER_MARK}"),
            _ => json!([{"severity": "low", "title": "t", "text": ANSWER_MARK, "file": null, "first_line": 1, "last_line": 1}]).to_string(),
        };
        let review = review_with(fixture, |_| (), Provider::new(Ok(answer), how != "stopped"));
        let ask = ask_for(project, "Demo");
        let id = review.run(&ask).unwrap();
        if how == "stopped" {
            review
                .command
                .cancel(who(), &ReviewRef { project, id })
                .unwrap();
            review.provider.open();
            std::thread::sleep(Duration::from_millis(300));
        } else {
            wait_for(|| {
                review
                    .command
                    .get(who(), &ReviewRef { project, id })
                    .map_or(true, |o| o.state != "running")
            });
        }
        assert!(
            review.provider.asked()[0].code.contains(CODE_MARK),
            "the mark was sent"
        );
        let data = &review.fixture.locations.data_dir;
        let found = files_holding(data, &marks);
        assert!(found.is_empty(), "{how}: found in {found:?}");
        let source = files_holding(review.fixture.root.path(), &[ANSWER_MARK]);
        assert!(source.is_empty(), "{how}: the answer is in {source:?}");
    }
}

/// The files below `dir` that hold one of the `marks`.
fn files_holding(dir: &Path, marks: &[&str]) -> Vec<String> {
    let mut found = Vec::new();
    let Ok(entries) = fs::read_dir(dir) else {
        return found;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        if path.is_dir() {
            found.extend(files_holding(&path, marks));
        } else if let Ok(bytes) = fs::read(&path) {
            let text = String::from_utf8_lossy(&bytes);
            let source_file = path.to_string_lossy().ends_with("Extra.cs");
            if !source_file && marks.iter().any(|mark| text.contains(mark)) {
                found.push(path.to_string_lossy().into_owned());
            }
        }
    }
    found
}

/// A writer that keeps what the log writes.
#[derive(Clone, Default)]
struct Sink(Arc<Mutex<Vec<u8>>>);

impl Write for Sink {
    fn write(&mut self, bytes: &[u8]) -> std::io::Result<usize> {
        self.0.lock().unwrap().extend_from_slice(bytes);
        Ok(bytes.len())
    }

    fn flush(&mut self) -> std::io::Result<()> {
        Ok(())
    }
}

/// Keeps two dispatchers alive for the rest of the process. As long as only one dispatcher was
/// ever made, `tracing` works out the interest of a callsite that is hit for the first time from
/// the default of the calling thread alone. A parallel test that hits the callsite without a
/// subscriber then caches "never" for all threads, after the test below has asked for the
/// interests, and its log line is lost (#1953). With two dispatchers every first hit asks all.
fn keep_two_dispatchers() {
    static KEPT: std::sync::OnceLock<[tracing::Dispatch; 2]> = std::sync::OnceLock::new();
    KEPT.get_or_init(|| {
        [(), ()].map(|()| tracing::Dispatch::new(tracing::subscriber::NoSubscriber::default()))
    });
}

#[test]
fn a_start_writes_one_log_line_with_numbers_and_never_the_text_or_a_path() {
    let fixture = Fixture::new();
    more_files(&fixture);
    let project = added(&fixture);
    let review = review_with(fixture, |_| (), Provider::new(Ok("[]".to_owned()), true));
    let sink = Sink::default();
    let subscriber = tracing_subscriber::fmt()
        .with_writer({
            let sink = sink.clone();
            move || sink.clone()
        })
        .with_ansi(false)
        .finish();
    let ask = ask_for(project, "Demo");
    keep_two_dispatchers();
    let started = tracing::subscriber::with_default(subscriber, || {
        // Another test may have hit the callsite while no subscriber listened, which the global
        // cache of interests remembers as "never"; ask for the interests of this subscriber again.
        tracing::callsite::rebuild_interest_cache();
        review.run(&ask)
    });
    review.finished(project, started.unwrap()).unwrap();
    let all = String::from_utf8(sink.0.lock().unwrap().clone()).unwrap();
    let sent: Vec<&str> = all
        .lines()
        .filter(|line| line.contains("ai_review_sent"))
        .collect();
    assert_eq!(sent.len(), 1, "{all}");
    let log = sent.join("\n");
    assert!(log.contains("ai_review_sent") && log.contains("files=2") && log.contains("anthropic"));
    for absent in [CODE_MARK, TOKEN, "Calculator", "Extra.cs", "/app"] {
        assert!(!log.contains(absent), "{absent}: {log}");
    }
}
