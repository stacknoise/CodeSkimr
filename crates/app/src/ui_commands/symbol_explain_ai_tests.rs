//! The AI explanation of a symbol (ADR 0187): who may ask, what is sent and when nothing is.

use std::num::NonZeroU32;
use std::sync::{Arc, Mutex};

use codeskimr_application::config::{AiProvider, Config};
use codeskimr_application::error::CodedError;
use codeskimr_application::ports::{AiAnswer, AiExplainer, AiRequest, AnswerLanguage, DetailLevel};
use codeskimr_codes::{Coded, ErrorCode};
use codeskimr_domain::Principal;
use codeskimr_storage::SqliteStore;
use serde_json::json;

use super::symbol_explain_ai::{
    AiExplainInput, AiExplainOut, SymbolExplainAi, SymbolExplainAiPorts,
};
use super::symbol_explain_ports;
use super::tests::{Fixture, added, member_id};
use crate::principal;

/// A provider that records what it was asked and answers a fixed text.
#[derive(Default)]
struct Recorder {
    asked: Mutex<Vec<(String, String)>>,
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
        Ok(AiAnswer {
            text: "It adds two numbers.".to_owned(),
            model: "test-model".to_owned(),
        })
    }
}

/// The command over the fixture's database, with `edit` applied to the settings.
fn command(
    fixture: &Fixture,
    edit: impl FnOnce(&mut codeskimr_application::config::ExplainAi),
) -> (SymbolExplainAi, Arc<Recorder>) {
    let store =
        Arc::new(SqliteStore::open(&fixture.locations.database(), NonZeroU32::MIN).unwrap());
    let mut config = Config::defaults().unwrap();
    edit(&mut config.explain.ai);
    let recorder = Arc::new(Recorder::default());
    let ports = SymbolExplainAiPorts {
        explain: symbol_explain_ports(&store, &config, &fixture.locations),
        provider: Arc::clone(&recorder) as Arc<dyn AiExplainer>,
        settings: config.explain.ai.clone(),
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

fn input(project: u64, symbol: impl serde::Serialize, send: bool) -> AiExplainInput {
    AiExplainInput {
        project,
        symbol: serde_json::from_value(serde_json::to_value(symbol).unwrap()).unwrap(),
        name: None,
        level: DetailLevel::Simple,
        answer_language: AnswerLanguage::En,
        send,
    }
}

fn answer(
    command: &SymbolExplainAi,
    who: Principal,
    input: &AiExplainInput,
) -> Result<AiExplainOut, ErrorCode> {
    command.answer(who, input).map_err(|error| error.code())
}

#[test]
fn nothing_is_sent_while_the_explanation_is_switched_off() {
    let fixture = Fixture::new();
    let project = added(&fixture);
    let add = member_id(&fixture, project, "Add");
    let (command, recorder) = command(&fixture, |settings| {
        settings.provider = AiProvider::Anthropic;
    });
    let result = answer(
        &command,
        principal::browser_client(),
        &input(project, add, true),
    );
    assert_eq!(result.unwrap_err(), ErrorCode::AiExplanationSwitchedOff);
    assert!(recorder.asked.lock().unwrap().is_empty());
}

#[test]
fn without_a_provider_nothing_is_sent() {
    let fixture = Fixture::new();
    let project = added(&fixture);
    let add = member_id(&fixture, project, "Add");
    let (command, recorder) = command(&fixture, |settings| settings.enabled = true);
    let result = answer(
        &command,
        principal::browser_client(),
        &input(project, add, true),
    );
    assert_eq!(result.unwrap_err(), ErrorCode::AiProviderNotSetUp);
    assert!(recorder.asked.lock().unwrap().is_empty());
}

#[test]
fn a_preview_says_what_would_be_sent_and_sends_nothing() {
    let fixture = Fixture::new();
    let project = added(&fixture);
    let add = member_id(&fixture, project, "Add");
    let (command, recorder) = command(&fixture, switched_on);
    let shown = answer(
        &command,
        principal::browser_client(),
        &input(project, add, false),
    )
    .unwrap();
    assert!(!shown.sent && shown.text.is_none() && shown.model.is_none());
    assert_eq!((shown.provider, shown.lines), ("anthropic", 1));
    assert_eq!(shown.chars, 50);
    assert!(recorder.asked.lock().unwrap().is_empty());
}

#[test]
fn only_the_text_of_the_symbol_and_its_language_are_sent() {
    let fixture = Fixture::new();
    let project = added(&fixture);
    let add = member_id(&fixture, project, "Add");
    let (command, recorder) = command(&fixture, switched_on);
    let shown = answer(
        &command,
        principal::browser_client(),
        &input(project, add, true),
    )
    .unwrap();
    assert_eq!(shown.text.as_deref(), Some("It adds two numbers."));
    assert_eq!(shown.model.as_deref(), Some("test-model"));
    let asked = recorder.asked.lock().unwrap();
    assert_eq!(
        *asked,
        [(
            "csharp".to_owned(),
            "    public int Add(int a, int b) { return a + b; }".to_owned()
        )]
    );
}

#[test]
fn a_symbol_longer_than_the_limit_is_refused_and_not_cut() {
    let fixture = Fixture::new();
    let project = added(&fixture);
    let add = member_id(&fixture, project, "Add");
    let (command, recorder) = command(&fixture, |settings| {
        switched_on(settings);
        settings.max_chars = 10;
    });
    let result = answer(
        &command,
        principal::browser_client(),
        &input(project, add, true),
    );
    assert_eq!(result.unwrap_err(), ErrorCode::SymbolTooLongToSend);
    assert!(recorder.asked.lock().unwrap().is_empty());
}

#[test]
fn code_that_looks_like_it_holds_a_secret_is_never_sent() {
    let fixture = Fixture::new();
    let secret = "namespace Demo;\n\npublic class Calculator\n{\n    public string Key() { return \"ghp_0123456789abcdefghijklmnopqrstuvwxyz0123\"; }\n}\n";
    std::fs::write(fixture.root.path().join("app/Calculator.cs"), secret).unwrap();
    let project = added(&fixture);
    let key = member_id(&fixture, project, "Key");
    let (command, recorder) = command(&fixture, switched_on);
    let result = answer(
        &command,
        principal::browser_client(),
        &input(project, key, true),
    );
    assert_eq!(result.unwrap_err(), ErrorCode::CodeHoldsASecret);
    assert!(recorder.asked.lock().unwrap().is_empty());
}

#[test]
fn an_mcp_client_and_a_reader_do_not_hold_the_right() {
    let fixture = Fixture::new();
    let project = added(&fixture);
    let add = member_id(&fixture, project, "Add");
    let (command, recorder) = command(&fixture, switched_on);
    for caller in [
        principal::remote_client(),
        principal::reader(),
        principal::nobody(),
    ] {
        let result = answer(&command, caller, &input(project, &add, true));
        assert_eq!(result.unwrap_err(), ErrorCode::PermissionDenied);
    }
    assert!(recorder.asked.lock().unwrap().is_empty());
}

#[test]
fn over_rest_without_the_proof_of_the_ui_nobody_reaches_it() {
    let fixture = Fixture::new();
    let project = added(&fixture);
    let add = member_id(&fixture, project, "Add");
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
