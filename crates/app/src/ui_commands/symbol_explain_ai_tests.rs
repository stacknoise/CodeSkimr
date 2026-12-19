//! The AI explanation of a symbol (ADR 0187): who may ask, what is sent and when nothing is.

use std::num::NonZeroU32;
use std::sync::{Arc, Mutex};

use codeskimr_application::config::{AiProvider, Config};
use codeskimr_application::error::CodedError;
use codeskimr_application::ports::{
    AiAnswer, AiExplainer, AiOutput, AiRequest, AnswerHit, AnswerLanguage, AnswerQuery,
    AnswerToKeep, DetailLevel, ExplainAnswerStore, KeptAnswers,
};
use codeskimr_codes::{Coded, ErrorCode};
use codeskimr_domain::{Principal, ProjectId};
use codeskimr_storage::SqliteStore;
use serde_json::json;

use codeskimr_application::activity::Activity;
use codeskimr_application::events::EventBus;

use super::symbol_explain_ai::{
    AiExplainInput, AiExplainOut, SymbolExplainAi, SymbolExplainAiPorts,
};
use super::symbol_explain_ports;
use super::tests::{Fixture, added, member_id};
use crate::principal;
use codeskimr_screens::explain_cache::AiCache;
use codeskimr_screens::explain_inflight::AiInflight;

/// A provider that records what it was asked and answers a fixed text.
#[derive(Default)]
struct Recorder {
    asked: Mutex<Vec<(String, String)>>,
    /// Whether the answers stop at the token limit.
    cut_off: bool,
}

/// The answer of a model for the pseudocode: one entry for the first line it was shown and one for
/// lines that do not exist.
fn pseudocode_answer(code: &str) -> String {
    let first: u32 = code.split(": ").next().unwrap().parse().unwrap();
    json!([
        {"first_line": first, "last_line": first, "text": "add the two numbers"},
        {"first_line": 900_000, "last_line": 900_001, "text": "a line that is not there"},
    ])
    .to_string()
}

impl AiExplainer for Recorder {
    fn explain(
        &self,
        _settings: &codeskimr_application::config::ExplainAi,
        request: &AiRequest<'_>,
    ) -> Result<AiAnswer, CodedError> {
        self.asked
            .lock()
            .unwrap()
            .push((request.language.to_owned(), request.code.to_owned()));
        let text = match request.output {
            AiOutput::Explanation => "It adds two numbers.".to_owned(),
            AiOutput::Pseudocode => pseudocode_answer(request.code),
        };
        Ok(AiAnswer {
            text,
            model: "test-model".to_owned(),
            cut_off: self.cut_off,
        })
    }
}

/// The command over the fixture's database, with `edit` applied to the settings.
fn command(
    fixture: &Fixture,
    edit: impl FnOnce(&mut codeskimr_application::config::ExplainAi),
) -> (SymbolExplainAi, Arc<Recorder>) {
    built(fixture, edit, (false, None))
}

/// The same, with the list of jobs of the server that the request shows in.
fn command_listed(
    fixture: &Fixture,
    edit: impl FnOnce(&mut codeskimr_application::config::ExplainAi),
    activity: Option<Activity>,
) -> (SymbolExplainAi, Arc<Recorder>) {
    built(fixture, edit, (false, activity))
}

/// The command whose provider always stops at the token limit.
fn command_cut_off(fixture: &Fixture) -> (SymbolExplainAi, Arc<Recorder>) {
    built(fixture, switched_on, (true, None))
}

/// The command, whether its provider stops at the token limit, and the list of jobs it shows in.
fn built(
    fixture: &Fixture,
    edit: impl FnOnce(&mut codeskimr_application::config::ExplainAi),
    (cut_off, activity): (bool, Option<Activity>),
) -> (SymbolExplainAi, Arc<Recorder>) {
    built_over(fixture, edit, (cut_off, activity), |store| store)
}

/// The same, with the kept answers read through what `wrap` makes of the store.
fn built_over(
    fixture: &Fixture,
    edit: impl FnOnce(&mut codeskimr_application::config::ExplainAi),
    (cut_off, activity): (bool, Option<Activity>),
    wrap: impl FnOnce(Arc<SqliteStore>) -> Arc<dyn ExplainAnswerStore>,
) -> (SymbolExplainAi, Arc<Recorder>) {
    let store =
        Arc::new(SqliteStore::open(&fixture.locations.database(), NonZeroU32::MIN).unwrap());
    let mut config = Config::defaults().unwrap();
    edit(&mut config.explain.ai);
    let recorder = Arc::new(Recorder {
        cut_off,
        ..Recorder::default()
    });
    let ports = SymbolExplainAiPorts {
        explain: symbol_explain_ports(&store, &config, &fixture.locations),
        provider: Arc::clone(&recorder) as Arc<dyn AiExplainer>,
        settings: {
            let settings = config.explain.ai.clone();
            Arc::new(move || settings.clone())
        },
        digest: Arc::new(codeskimr_parsing::Blake3Digest),
        cache: Arc::new(AiCache::new(wrap(Arc::clone(&store)))),
        inflight: Arc::new(AiInflight::default()),
        activity,
    };
    (
        SymbolExplainAi {
            ports: Arc::new(ports),
        },
        recorder,
    )
}

fn switched_on(settings: &mut codeskimr_application::config::ExplainAi) {
    settings.enabled = true;
    settings.provider = AiProvider::Anthropic;
}

fn input(
    project: u64,
    symbol: &serde_json::Value,
    (send, confirm): (bool, Option<String>),
) -> AiExplainInput {
    AiExplainInput {
        project,
        symbol: serde_json::from_value(symbol.clone()).unwrap(),
        name: None,
        output: AiOutput::Explanation,
        level: DetailLevel::Simple,
        answer_language: AnswerLanguage::En,
        send,
        confirm,
        refresh: false,
    }
}

/// A project of the fixture and the id of its method `Add`.
fn project_with_add(fixture: &Fixture) -> (u64, serde_json::Value) {
    let project = added(fixture);
    let add = member_id(fixture, project, "Add");
    (project, add)
}

/// The command asked by the page in the browser. A call that sends first asks for the preview
/// and confirms its digest, as the screen does.
fn ask(
    command: &SymbolExplainAi,
    place: (u64, &serde_json::Value),
    send: bool,
) -> Result<AiExplainOut, ErrorCode> {
    let who = principal::browser_client();
    let confirm = if send {
        Some(asked_by(command, who, place, (false, None))?.digest)
    } else {
        None
    };
    asked_by(command, who, place, (send, confirm))
}

/// The command asked by `who` with `(send, confirm)` as they are.
fn asked_by(
    command: &SymbolExplainAi,
    who: Principal,
    (project, symbol): (u64, &serde_json::Value),
    how: (bool, Option<String>),
) -> Result<AiExplainOut, ErrorCode> {
    command
        .answer(who, &input(project, symbol, how))
        .map_err(|error| error.code())
}

/// What the recording provider was asked.
fn asked(recorder: &Recorder) -> Vec<(String, String)> {
    recorder.asked.lock().unwrap().clone()
}

/// Checks that the provider was never asked.
fn nothing_was_sent(recorder: &Recorder) {
    assert_eq!(asked(recorder).len(), 0);
}

#[test]
fn nothing_is_sent_while_the_explanation_is_switched_off() {
    let fixture = Fixture::new();
    let (project, add) = project_with_add(&fixture);
    let (command, recorder) = command(&fixture, |settings| {
        settings.provider = AiProvider::Anthropic;
    });
    let result = ask(&command, (project, &add), true);
    assert_eq!(result.unwrap_err(), ErrorCode::AiExplanationSwitchedOff);
    nothing_was_sent(&recorder);
}

#[test]
fn without_a_provider_nothing_is_sent() {
    let fixture = Fixture::new();
    let (project, add) = project_with_add(&fixture);
    let (command, recorder) = command(&fixture, |settings| settings.enabled = true);
    let result = ask(&command, (project, &add), true);
    assert_eq!(result.unwrap_err(), ErrorCode::AiProviderNotSetUp);
    nothing_was_sent(&recorder);
}

#[test]
fn a_preview_says_what_would_be_sent_and_sends_nothing() {
    let fixture = Fixture::new();
    let (project, add) = project_with_add(&fixture);
    let (command, recorder) = command(&fixture, switched_on);
    let shown = ask(&command, (project, &add), false).unwrap();
    assert!(!shown.sent && shown.text.is_none() && shown.model.is_none());
    assert_eq!(
        (shown.provider, shown.lines, shown.chars),
        ("anthropic", 1, 50)
    );
    nothing_was_sent(&recorder);
}

#[test]
fn only_the_text_of_the_symbol_and_its_language_are_sent() {
    let fixture = Fixture::new();
    let (project, add) = project_with_add(&fixture);
    let (command, recorder) = command(&fixture, switched_on);
    let shown = ask(&command, (project, &add), true).unwrap();
    assert_eq!(shown.text.as_deref(), Some("It adds two numbers."));
    assert_eq!(shown.model.as_deref(), Some("test-model"));
    let code = "    public int Add(int a, int b) { return a + b; }";
    assert_eq!(asked(&recorder), [("csharp".to_owned(), code.to_owned())]);
}

#[test]
fn a_symbol_longer_than_the_limit_is_refused_and_not_cut() {
    let fixture = Fixture::new();
    let (project, add) = project_with_add(&fixture);
    let (command, recorder) = command(&fixture, |settings| {
        switched_on(settings);
        settings.max_chars = 10;
    });
    let result = ask(&command, (project, &add), true);
    assert_eq!(result.unwrap_err(), ErrorCode::SymbolTooLongToSend);
    nothing_was_sent(&recorder);
}

#[test]
fn code_that_looks_like_it_holds_a_secret_is_never_sent() {
    let fixture = Fixture::new();
    let secret = "namespace Demo;\n\npublic class Calculator\n{\n    public string Key() { return \"ghp_0123456789abcdefghijklmnopqrstuvwxyz0123\"; }\n}\n";
    std::fs::write(fixture.root.path().join("app/Calculator.cs"), secret).unwrap();
    let project = added(&fixture);
    let key = member_id(&fixture, project, "Key");
    let (command, recorder) = command(&fixture, switched_on);
    let result = ask(&command, (project, &key), true);
    assert_eq!(result.unwrap_err(), ErrorCode::CodeHoldsASecret);
    nothing_was_sent(&recorder);
}

#[test]
fn a_secret_in_the_name_of_a_child_stops_the_overview_of_its_namespace() {
    let fixture = Fixture::new();
    let text =
        "namespace Demo;\n\npublic class ghp_0123456789abcdefghijklmnopqrstuvwxyz0123\n{\n}\n";
    std::fs::write(fixture.root.path().join("app/Calculator.cs"), text).unwrap();
    let project = added(&fixture);
    let (command, recorder) = command(&fixture, switched_on);
    let error = command
        .answer(
            principal::browser_client(),
            &namespace_input(project, (false, None)),
        )
        .unwrap_err();
    assert_eq!(error.code(), ErrorCode::CodeHoldsASecret);
    nothing_was_sent(&recorder);
}

#[test]
fn an_mcp_client_and_a_reader_do_not_hold_the_right() {
    let fixture = Fixture::new();
    let (project, add) = project_with_add(&fixture);
    let (command, recorder) = command(&fixture, switched_on);
    for caller in [
        principal::remote_client(),
        principal::reader(),
        principal::nobody(),
    ] {
        let result = asked_by(&command, caller, (project, &add), (true, None));
        assert_eq!(result.unwrap_err(), ErrorCode::PermissionDenied);
    }
    nothing_was_sent(&recorder);
}

#[test]
fn over_rest_without_the_proof_of_the_ui_nobody_reaches_it() {
    let fixture = Fixture::new();
    let (project, add) = project_with_add(&fixture);
    let call = json!({ "project": project, "symbol": add, "send": true });
    for caller in [
        principal::resolve(),
        principal::browser_client(),
        principal::remote_client(),
    ] {
        let result = fixture.call_as(caller, "symbols.explain_ai", call.clone());
        assert_eq!(result.unwrap_err(), "API-402");
    }
}

#[test]
fn a_text_is_sent_only_after_the_preview_that_names_it() {
    let fixture = Fixture::new();
    let (project, add) = project_with_add(&fixture);
    let (command, recorder) = command(&fixture, switched_on);
    let who = principal::browser_client();
    let place = (project, &add);
    for confirm in [None, Some("not-the-digest".to_owned())] {
        let result = asked_by(&command, who, place, (true, confirm));
        assert_eq!(result.unwrap_err(), ErrorCode::AiPreviewNotConfirmed);
    }
    nothing_was_sent(&recorder);
    let digest = asked_by(&command, who, place, (false, None))
        .unwrap()
        .digest;
    asked_by(&command, who, place, (true, Some(digest))).unwrap();
    assert_eq!(asked(&recorder).len(), 1);
}

#[test]
fn the_digest_of_the_preview_follows_the_text() {
    let fixture = Fixture::new();
    let (project, add) = project_with_add(&fixture);
    let (command, _recorder) = command(&fixture, switched_on);
    let before = ask(&command, (project, &add), false).unwrap().digest;
    std::fs::write(
        fixture.root.path().join("app/Calculator.cs"),
        "namespace Demo;\n\npublic class Calculator\n{\n    public int Add(int a, int b) { return a - b; }\n}\n",
    )
    .unwrap();
    let after = ask(&command, (project, &add), false).unwrap().digest;
    assert_ne!(before, after);
}

/// A fixture with a project and a command that is switched on.
fn switched_on_project() -> (
    Fixture,
    (u64, serde_json::Value),
    (SymbolExplainAi, Arc<Recorder>),
) {
    let fixture = Fixture::new();
    let place = project_with_add(&fixture);
    let made = command(&fixture, switched_on);
    (fixture, place, made)
}

/// Sends the symbol again, with `edit` applied to the input.
fn ask_again(
    command: &SymbolExplainAi,
    (project, symbol): (u64, &serde_json::Value),
    edit: impl FnOnce(&mut AiExplainInput),
) -> AiExplainOut {
    let who = principal::browser_client();
    let mut call = input(project, symbol, (false, None));
    edit(&mut call);
    let preview = command.answer(who, &call).unwrap();
    call.send = true;
    call.confirm = Some(preview.digest);
    command.answer(who, &call).unwrap()
}

#[test]
fn the_same_text_is_answered_from_the_cache_without_a_request() {
    let (_fixture, (project, add), (command, recorder)) = switched_on_project();
    let first = ask(&command, (project, &add), true).unwrap();
    assert!(first.sent && !first.cached);
    let second = ask(&command, (project, &add), true).unwrap();
    assert!(!second.sent && second.cached);
    assert_eq!(second.text, first.text);
    assert_eq!(second.model, first.model);
    assert_eq!(asked(&recorder).len(), 1);
}

#[test]
fn a_refresh_asks_again_and_keeps_the_new_answer() {
    let (_fixture, (project, add), (command, recorder)) = switched_on_project();
    ask(&command, (project, &add), true).unwrap();
    let again = ask_again(&command, (project, &add), |call| call.refresh = true);
    assert!(again.sent && !again.cached);
    assert_eq!(asked(&recorder).len(), 2);
    assert!(ask(&command, (project, &add), true).unwrap().cached);
    assert_eq!(asked(&recorder).len(), 2);
}

#[test]
fn another_level_or_language_is_not_answered_from_the_cache() {
    let (_fixture, (project, add), (command, recorder)) = switched_on_project();
    ask(&command, (project, &add), true).unwrap();
    let precise = ask_again(&command, (project, &add), |call| {
        call.level = DetailLevel::Precise;
    });
    let german = ask_again(&command, (project, &add), |call| {
        call.answer_language = AnswerLanguage::De;
    });
    assert!(precise.sent && german.sent);
    assert_eq!(asked(&recorder).len(), 3);
}

#[test]
fn a_changed_text_is_not_answered_from_the_cache() {
    let (fixture, (project, add), (command, recorder)) = switched_on_project();
    ask(&command, (project, &add), true).unwrap();
    std::fs::write(
        fixture.root.path().join("app/Calculator.cs"),
        "namespace Demo;\n\npublic class Calculator\n{\n    public int Add(int a, int b) { return a - b; }\n}\n",
    )
    .unwrap();
    let after = ask(&command, (project, &add), true).unwrap();
    assert!(after.sent && !after.cached);
    assert_eq!(asked(&recorder).len(), 2);
}

#[test]
fn the_cache_is_not_read_while_the_explanation_is_switched_off() {
    let fixture = Fixture::new();
    let (project, add) = project_with_add(&fixture);
    let (on, _recorder) = command(&fixture, switched_on);
    ask(&on, (project, &add), true).unwrap();
    let (off, _recorder) = command(&fixture, |settings| {
        settings.provider = AiProvider::Anthropic;
    });
    let result = ask(&off, (project, &add), true);
    assert_eq!(result.unwrap_err(), ErrorCode::AiExplanationSwitchedOff);
}

#[test]
fn the_preview_shows_a_kept_answer_at_once_and_sends_nothing() {
    let (_fixture, (project, add), (command, recorder)) = switched_on_project();
    ask(&command, (project, &add), true).unwrap();
    let shown = ask(&command, (project, &add), false).unwrap();
    assert!(shown.cached && !shown.sent);
    assert_eq!(shown.text.as_deref(), Some("It adds two numbers."));
    assert_eq!(asked(&recorder).len(), 1);
}

#[test]
fn a_request_that_runs_is_not_started_a_second_time_and_the_preview_says_since_when() {
    let (_fixture, (project, add), (command, recorder)) = switched_on_project();
    let who = principal::browser_client();
    let place = (project, &add);
    let preview = asked_by(&command, who, place, (false, None)).unwrap();
    let key = command
        .cache_key(&preview, &input(project, &add, (false, None)))
        .unwrap();
    let running = command.ports.inflight.begin(&key, 42).unwrap();
    command.ports.inflight.set_partial(&key, "It adds");
    let again = asked_by(&command, who, place, (false, None)).unwrap();
    assert_eq!(again.running_since_ms, Some(42));
    assert_eq!(again.partial_text.as_deref(), Some("It adds"));
    let refused = asked_by(&command, who, place, (true, Some(preview.digest.clone()))).unwrap();
    assert_eq!(refused.running_since_ms, Some(42));
    assert!(!refused.sent && refused.text.is_none());
    nothing_was_sent(&recorder);
    drop(running);
    let sent = asked_by(&command, who, place, (true, Some(preview.digest))).unwrap();
    assert!(sent.sent && sent.running_since_ms.is_none() && sent.partial_text.is_none());
}

#[test]
fn a_request_shows_in_the_list_of_jobs_and_is_closed_when_it_ends() {
    let fixture = Fixture::new();
    let (project, add) = project_with_add(&fixture);
    let activity = Activity::new(EventBus::new(), crate::job_mirror::now_ms);
    let (command, _recorder) = command_listed(&fixture, switched_on, Some(activity.clone()));
    ask(&command, (project, &add), true).unwrap();
    let rows = activity.list();
    assert_eq!(rows.len(), 1);
    assert_eq!(rows[0].kind.label(), "ai_explain");
    assert_eq!(rows[0].status.label(), "finished");
    assert_eq!(rows[0].project.get(), project);
}

#[test]
fn an_answer_that_was_cut_off_is_shown_as_such_and_never_kept() {
    let fixture = Fixture::new();
    let (project, add) = project_with_add(&fixture);
    let (command, recorder) = command_cut_off(&fixture);
    let first = ask(&command, (project, &add), true).unwrap();
    assert!(first.cut_off && first.sent && !first.cached);
    let second = ask(&command, (project, &add), true).unwrap();
    assert!(second.sent && !second.cached, "a part is not kept");
    assert_eq!(asked(&recorder).len(), 2);
    let preview = ask(&command, (project, &add), false).unwrap();
    assert!(
        !preview.cached && preview.text.is_none(),
        "no part is shown as kept"
    );
}

/// Sends the symbol as pseudocode and returns the answer.
fn ask_pseudocode(
    command: &SymbolExplainAi,
    (project, symbol): (u64, &serde_json::Value),
) -> AiExplainOut {
    ask_again(command, (project, symbol), |call| {
        call.output = AiOutput::Pseudocode;
    })
}

#[test]
fn pseudocode_sends_the_numbered_lines_and_links_only_lines_of_the_symbol() {
    let (_fixture, (project, add), (command, recorder)) = switched_on_project();
    let out = ask_pseudocode(&command, (project, &add));
    assert_eq!(out.output, "pseudocode");
    let sent = asked(&recorder);
    let (_, code) = sent.last().unwrap();
    let first_line: u32 = code.split(": ").next().unwrap().parse().unwrap();
    assert!(code.lines().all(|line| line.contains(": ")));
    let lines = out.pseudocode.unwrap();
    assert_eq!(lines.len(), 2);
    assert_eq!(lines[0].first_line, Some(first_line));
    assert_eq!(lines[1].first_line, None);
    assert_eq!(lines[1].last_line, None);
    assert_eq!(lines[1].text, "a line that is not there");
}

#[test]
fn the_output_is_part_of_the_key_of_the_kept_answer() {
    let (_fixture, (project, add), (command, recorder)) = switched_on_project();
    let explanation = ask(&command, (project, &add), true).unwrap();
    assert!(explanation.sent && explanation.pseudocode.is_none());
    let pseudo = ask_pseudocode(&command, (project, &add));
    assert!(pseudo.sent && !pseudo.cached);
    assert_eq!(asked(&recorder).len(), 2);
    let again = ask_pseudocode(&command, (project, &add));
    assert!(again.cached && !again.sent);
    assert_eq!(again.pseudocode, pseudo.pseudocode);
    assert_eq!(asked(&recorder).len(), 2);
}

#[test]
fn the_explanation_is_the_default_output() {
    let call: AiExplainInput = serde_json::from_value(json!({"project": 1, "symbol": 2})).unwrap();
    assert_eq!(call.output, AiOutput::Explanation);
}

/// The quick search of the page in the browser, asking for the kept explanations too.
fn search_explanations(
    fixture: &Fixture,
    who: Principal,
    project: u64,
    query: &str,
) -> serde_json::Value {
    fixture
        .call_as(
            who,
            "search.query",
            json!({
                "project": project,
                "query": query,
                "explanations": true,
                "explanation_language": "en",
            }),
        )
        .unwrap()
}

#[test]
fn a_kept_explanation_is_found_in_the_search_and_marked_outdated_after_the_code_changed() {
    let (fixture, (project, add), (command, _recorder)) = switched_on_project();
    ask(&command, (project, &add), true).unwrap();
    let found = search_explanations(&fixture, principal::browser_client(), project, "numbers");
    let hits = found["explanations"].as_array().unwrap();
    assert_eq!(hits.len(), 1);
    assert_eq!(hits[0]["output"], "explanation");
    assert_eq!(hits[0]["language"], "en");
    assert_eq!(hits[0]["outdated"], false);
    assert!(hits[0]["target"]["id"].is_u64());
    assert!(hits[0]["snippet"].as_str().unwrap().contains("numbers"));
    change_the_code(&fixture);
    let again = search_explanations(&fixture, principal::browser_client(), project, "numbers");
    assert_eq!(again["explanations"][0]["outdated"], true);
}

#[test]
fn a_caller_without_the_right_gets_the_answer_of_a_search_that_did_not_ask() {
    let (fixture, (project, add), (command, _recorder)) = switched_on_project();
    ask(&command, (project, &add), true).unwrap();
    for who in [principal::remote_client(), principal::reader()] {
        let asked = search_explanations(&fixture, who, project, "numbers");
        let plain = fixture
            .call_as(
                who,
                "search.query",
                json!({ "project": project, "query": "numbers" }),
            )
            .unwrap();
        assert_eq!(
            asked, plain,
            "the answer tells nothing about kept explanations"
        );
        assert!(asked.get("explanations").is_none());
    }
}

#[test]
fn the_search_finds_only_the_language_of_the_app() {
    let (fixture, (project, add), (command, _recorder)) = switched_on_project();
    ask(&command, (project, &add), true).unwrap();
    let german = fixture
        .call_as(
            principal::browser_client(),
            "search.query",
            json!({ "project": project, "query": "numbers", "explanations": true, "explanation_language": "de" }),
        )
        .unwrap();
    assert!(german.get("explanations").is_none());
}

#[test]
fn a_type_is_sent_whole_and_a_long_one_as_an_outline_that_the_preview_names() {
    let (fixture, (project, _), (command, recorder)) = switched_on_project();
    let class = super::tests::type_id(&fixture, project);
    let whole = ask(&command, (project, &class), false).unwrap();
    assert!(whole.text_form == "whole" && whole.lines > 2);
    let (command, recorder_short) = command_with_limit(&fixture, whole.chars - 1);
    let short = ask(&command, (project, &class), true).unwrap();
    assert!(short.text_form == "outline" && short.sent);
    assert_eq!(short.lines, 2, "{short:?}");
    let sent = asked(&recorder_short);
    let (_, code) = sent.last().unwrap();
    assert_eq!(
        code,
        "public class Calculator\n    public int Add(int a, int b) { return a + b; }"
    );
    nothing_was_sent(&recorder);
}

/// The command with `max_chars` as the limit.
fn command_with_limit(fixture: &Fixture, limit: u32) -> (SymbolExplainAi, Arc<Recorder>) {
    command(fixture, |settings| {
        switched_on(settings);
        settings.max_chars = limit;
    })
}

#[test]
fn an_outline_that_is_still_too_long_is_refused() {
    let (fixture, (project, _), _) = switched_on_project();
    let class = super::tests::type_id(&fixture, project);
    let (command, recorder) = command_with_limit(&fixture, 10);
    let result = ask(&command, (project, &class), true);
    assert_eq!(result.unwrap_err(), ErrorCode::SymbolTooLongToSend);
    nothing_was_sent(&recorder);
}

#[test]
fn a_type_has_no_pseudocode() {
    let (fixture, (project, _), (command, recorder)) = switched_on_project();
    let class = super::tests::type_id(&fixture, project);
    let who = principal::browser_client();
    let mut call = input(project, &class, (false, None));
    call.output = AiOutput::Pseudocode;
    let error = command.answer(who, &call).unwrap_err();
    assert_eq!(error.code(), ErrorCode::SymbolHasNoBody);
    nothing_was_sent(&recorder);
}

#[test]
fn the_digest_of_a_type_differs_from_that_of_its_method() {
    let (fixture, (project, add), (command, _)) = switched_on_project();
    let class = super::tests::type_id(&fixture, project);
    let method = ask(&command, (project, &add), false).unwrap();
    let ty = ask(&command, (project, &class), false).unwrap();
    assert_ne!(method.digest, ty.digest);
}

/// The kept answers of the store, except that the next reads of the first `hidden` calls find
/// nothing: the answer of another request that ends only after the first read.
struct LateStore {
    inner: Arc<SqliteStore>,
    hidden: Mutex<u32>,
}

impl ExplainAnswerStore for LateStore {
    fn kept_answer(&self, project: ProjectId, key: &str) -> Result<Option<AiAnswer>, CodedError> {
        let hide = {
            let mut left = self.hidden.lock().unwrap();
            let hide = *left > 0;
            *left = left.saturating_sub(1);
            hide
        };
        if hide {
            return Ok(None);
        }
        self.inner.kept_answer(project, key)
    }
    fn keep_answer(&self, keep: &AnswerToKeep<'_>) -> Result<(), CodedError> {
        self.inner.keep_answer(keep)
    }
    fn search_answers(&self, query: &AnswerQuery<'_>) -> Result<Vec<AnswerHit>, CodedError> {
        self.inner.search_answers(query)
    }
    fn kept_explanations(
        &self,
        project: ProjectId,
    ) -> Result<Vec<codeskimr_application::ports::KeptExplanation>, CodedError> {
        self.inner.kept_explanations(project)
    }
    fn count_answers(&self, project: ProjectId) -> Result<u32, CodedError> {
        self.inner.count_answers(project)
    }
    fn forget_answers(&self, project: ProjectId) -> Result<(), CodedError> {
        self.inner.forget_answers(project)
    }
    fn count_all_answers(&self) -> Result<KeptAnswers, CodedError> {
        self.inner.count_all_answers()
    }
    fn forget_all_answers(&self) -> Result<u32, CodedError> {
        self.inner.forget_all_answers()
    }
}

#[test]
fn an_answer_kept_after_the_first_read_is_found_before_the_request_goes_out() {
    let fixture = Fixture::new();
    let place = project_with_add(&fixture);
    let late = Arc::new(Mutex::new(None));
    let (command, recorder) = built_over(&fixture, switched_on, (false, None), |store| {
        let wrapped = Arc::new(LateStore {
            inner: store,
            hidden: Mutex::new(0),
        });
        *late.lock().unwrap() = Some(Arc::clone(&wrapped));
        wrapped
    });
    let late = late.lock().unwrap().clone().unwrap();
    ask(&command, (place.0, &place.1), true).unwrap();
    assert_eq!(asked(&recorder).len(), 1);
    // The preview reads the cache as it is; the first read of the call that sends finds nothing,
    // as if the answer arrived only after it.
    let who = principal::browser_client();
    let mut call = input(place.0, &place.1, (false, None));
    let preview = command.answer(who, &call).unwrap();
    call.send = true;
    call.confirm = Some(preview.digest);
    *late.hidden.lock().unwrap() = 1;
    let answer = command.answer(who, &call).unwrap();
    assert!(answer.cached && !answer.sent);
    assert_eq!(asked(&recorder).len(), 1, "the text is not sent twice");
}

/// Changes the code of the symbol `Add`, so an explanation that was kept for it is outdated.
fn change_the_code(fixture: &Fixture) {
    let file = fixture.root.path().join("app/Calculator.cs");
    let changed = std::fs::read_to_string(&file)
        .unwrap()
        .replace("a + b", "b + a + 0");
    std::fs::write(&file, changed).unwrap();
}

/// A project whose symbol `Add` has a kept explanation, with the page for the export.
fn kept_for_export() -> (Fixture, u64, serde_json::Value) {
    let fixture = Fixture::installed(Some(super::export_tests::PAGE));
    let (project, add) = project_with_add(&fixture);
    let (command, _recorder) = command(&fixture, switched_on);
    ask(&command, (project, &add), true).unwrap();
    (fixture, project, add)
}

/// The explanations of the HTML export of `project`, asked as `who`.
fn exported_explanations(fixture: &Fixture, who: Principal, project: u64) -> serde_json::Value {
    let out = fixture
        .call_as(who, "export.html", json!({ "project": project }))
        .unwrap();
    let html = out["html"].as_str().unwrap();
    let start =
        html.find("type=\"application/json\">").unwrap() + "type=\"application/json\">".len();
    let length = html[start..].find("</script>").unwrap();
    let data: serde_json::Value = serde_json::from_str(&html[start..start + length]).unwrap();
    data["explanations"].clone()
}

#[test]
fn the_export_carries_a_current_explanation_only_for_a_caller_with_the_right() {
    let (fixture, project, add) = kept_for_export();
    let with = exported_explanations(&fixture, principal::browser_client(), project);
    let texts = with[add.to_string()]
        .as_array()
        .expect("the symbol has a text");
    assert_eq!(texts[0]["level"], "simple");
    assert!(texts[0].get("digest").is_none() && texts[0].get("path").is_none());
    let without = exported_explanations(&fixture, principal::remote_client(), project);
    assert!(
        without.as_object().unwrap().is_empty(),
        "no right, no explanations"
    );
}

#[test]
fn the_export_leaves_out_an_explanation_of_changed_code() {
    let (fixture, project, _) = kept_for_export();
    change_the_code(&fixture);
    let left = exported_explanations(&fixture, principal::browser_client(), project);
    assert!(left.as_object().unwrap().is_empty());
}

/// The input that names the namespace `Demo` of the fixture.
fn namespace_input(project: u64, (send, confirm): (bool, Option<String>)) -> AiExplainInput {
    AiExplainInput {
        name: Some("Demo".to_owned()),
        ..input(project, &serde_json::Value::Null, (send, confirm))
    }
}

#[test]
fn a_namespace_is_sent_as_an_overview_of_its_children_and_never_as_code() {
    let (_fixture, (project, _), (command, recorder)) = switched_on_project();
    let who = principal::browser_client();
    let preview = command
        .answer(who, &namespace_input(project, (false, None)))
        .unwrap();
    assert_eq!(preview.text_form, "overview");
    let children = preview.children.unwrap();
    assert_eq!(
        (children.shown, children.total, children.left_out),
        (1, 1, 0)
    );
    let sent = command
        .answer(who, &namespace_input(project, (true, Some(preview.digest))))
        .unwrap();
    assert!(sent.sent);
    let asked = asked(&recorder);
    let (_, code) = asked.last().unwrap();
    assert_eq!(code, "Demo:\n- class Calculator");
    assert!(!code.contains("return"), "{code}");
}

#[test]
fn a_namespace_has_no_pseudocode_and_an_overview_that_is_too_long_is_refused() {
    let (fixture, (project, _), (command, recorder)) = switched_on_project();
    let who = principal::browser_client();
    let mut call = namespace_input(project, (false, None));
    call.output = AiOutput::Pseudocode;
    assert_eq!(
        command.answer(who, &call).unwrap_err().code(),
        ErrorCode::SymbolHasNoBody
    );
    let (short, _) = command_with_limit(&fixture, 5);
    let error = short
        .answer(who, &namespace_input(project, (false, None)))
        .unwrap_err();
    assert_eq!(error.code(), ErrorCode::SymbolTooLongToSend);
    nothing_was_sent(&recorder);
}

#[test]
fn the_digest_of_a_namespace_differs_from_that_of_a_type() {
    let (fixture, (project, _), (command, _)) = switched_on_project();
    let class = super::tests::type_id(&fixture, project);
    let who = principal::browser_client();
    let module = command
        .answer(who, &namespace_input(project, (false, None)))
        .unwrap();
    let ty = ask(&command, (project, &class), false).unwrap();
    assert_ne!(module.digest, ty.digest);
}
