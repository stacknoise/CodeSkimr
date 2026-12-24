//! The commands of the explanations that agents write (ADR 0292): only a person sets the setting
//! and deletes a text (the proof of the UI is needed whoever calls), the setting reads as `off`
//! until it is set, and a text is shown with its state against the newest snapshot.

use std::num::NonZeroU32;
use std::sync::Arc;

use codeskimr_application::ports::{
    AgentExplanationToKeep, CandidateQuery, ExplanationState, KeepOutcome,
};
use codeskimr_domain::{ProjectId, Timestamp};
use codeskimr_screens::explain_agents::{
    ExplainAgentPorts, ExplainAgentSettingIn, ExplainAgentSymbol,
};
use codeskimr_storage::SqliteStore;
use serde_json::{Value, json};

use crate::architecture_ui_tests::{DENIED, NO_PROOF};
use crate::principal;
use crate::ui_commands::tests::Fixture;

const MAX_ROWS: u32 = 10;
const NOW: i64 = 1_700_000_000;

fn symbol_call(project: u64) -> Value {
    json!({ "project": project, "symbol": 1 })
}

fn ports(fixture: &Fixture) -> ExplainAgentPorts {
    let store =
        Arc::new(SqliteStore::open(&fixture.locations.database(), NonZeroU32::MIN).unwrap());
    ExplainAgentPorts {
        settings: store.clone(),
        store: store.clone(),
        projects: store.clone(),
        index: store,
    }
}

/// The first symbol of the newest snapshot that can be explained.
fn first_symbol(ports: &ExplainAgentPorts, project: ProjectId) -> u64 {
    let snapshot = ports.index.latest_snapshot(project).unwrap().unwrap().id;
    let query = CandidateQuery {
        project,
        snapshot,
        states: &[
            ExplanationState::Missing,
            ExplanationState::Outdated,
            ExplanationState::Current,
        ],
        path_prefix: None,
        kinds: &[],
        include_tests: true,
        limit: 1,
        offset: 0,
    };
    ports.store.candidates(&query).unwrap().items[0].symbol
}

fn keep_text(ports: &ExplainAgentPorts, project: ProjectId, symbol: u64, hash: Option<&str>) {
    let snapshot = ports.index.latest_snapshot(project).unwrap().unwrap().id;
    let mut target = ports.store.target(snapshot, symbol).unwrap().unwrap();
    if let Some(hash) = hash {
        hash.clone_into(&mut target.content_hash);
    }
    let keep = AgentExplanationToKeep {
        project,
        snapshot,
        target: &target,
        text: "Adds two numbers.",
        change_note: Some("New."),
        client_name: "Demo Agent",
        revision: Some("abc123"),
        now: Timestamp(NOW),
        max_rows: MAX_ROWS,
    };
    assert_eq!(ports.store.keep(&keep).unwrap(), KeepOutcome::Written);
}

#[test]
fn nobody_sets_the_setting_or_deletes_a_text_without_the_proof_of_the_ui() {
    let fixture = Fixture::installed(None);
    let project = fixture.scanned();
    let set = json!({ "project": project, "agent_write": "on" });
    for caller in [
        principal::resolve,
        principal::remote_client,
        principal::browser_client,
        principal::nobody,
    ] {
        let calls = [
            ("explain_agents.settings_set", set.clone()),
            ("explain_agents.delete", symbol_call(project)),
        ];
        for (id, input) in calls {
            let answer = fixture.call_as(caller(), id, input);
            assert_eq!(answer, Err(NO_PROOF), "{id}");
        }
    }
}

#[test]
fn the_setting_reads_as_off_with_the_counters_until_a_person_sets_it() {
    let fixture = Fixture::installed(None);
    let project = fixture.scanned();
    let shown = fixture
        .call("explain_agents.settings_get", json!({ "project": project }))
        .unwrap();
    assert_eq!(shown["agent_write"], "off");
    assert_eq!(shown["kept"], 0);
    assert!(shown["counts"]["missing"].as_u64().unwrap() > 0);
    assert_eq!(shown["counts"]["outdated"], 0);
    let ports = ports(&fixture);
    let input = ExplainAgentSettingIn {
        project,
        agent_write: "on".to_owned(),
    };
    assert_eq!(ports.changed(&input).unwrap().agent_write, "on");
    let bad = ExplainAgentSettingIn {
        project,
        agent_write: "maybe".to_owned(),
    };
    assert!(ports.changed(&bad).is_err());
    assert_eq!(ports.shown(project).unwrap().agent_write, "on");
}

#[test]
fn reading_needs_the_right_to_read_and_an_unknown_project_is_refused() {
    let fixture = Fixture::installed(None);
    let project = fixture.scanned();
    for id in ["explain_agents.settings_get", "explain_agents.get"] {
        let input = json!({ "project": project, "symbol": 1 });
        let nobody = fixture.call_as(principal::nobody(), id, input.clone());
        assert_eq!(nobody, Err(DENIED), "{id}");
        assert!(fixture.call_as(principal::reader(), id, input).is_ok());
    }
    let unknown = fixture.call("explain_agents.get", json!({ "project": 999, "symbol": 1 }));
    assert_eq!(unknown, Err("PRJ-201"));
}

#[test]
fn a_kept_text_is_shown_with_its_origin_and_state_and_a_person_can_delete_it() {
    let fixture = Fixture::installed(None);
    let project = ProjectId::new(fixture.scanned());
    let ports = ports(&fixture);
    let symbol = first_symbol(&ports, project);
    let ask = ExplainAgentSymbol {
        project: project.get(),
        symbol,
    };
    assert!(ports.text(ask).unwrap().explanation.is_none());
    keep_text(&ports, project, symbol, None);
    let shown = ports.text(ask).unwrap().explanation.unwrap();
    assert_eq!(
        (
            shown.client_name.as_str(),
            shown.state,
            shown.written.as_str()
        ),
        ("Demo Agent", "current", "2023-11-14")
    );
    assert_eq!(shown.revision.as_deref(), Some("abc123"));
    assert_eq!(ports.shown(project.get()).unwrap().kept, 1);
    assert!(ports.removed(ask).unwrap().deleted);
    assert!(!ports.removed(ask).unwrap().deleted);
    assert!(ports.text(ask).unwrap().explanation.is_none());
}

#[test]
fn a_text_written_for_other_code_is_shown_as_outdated() {
    let fixture = Fixture::installed(None);
    let project = ProjectId::new(fixture.scanned());
    let ports = ports(&fixture);
    let symbol = first_symbol(&ports, project);
    keep_text(&ports, project, symbol, Some("an-older-hash"));
    let ask = ExplainAgentSymbol {
        project: project.get(),
        symbol,
    };
    let shown = ports.text(ask).unwrap().explanation.unwrap();
    assert_eq!(shown.state, "outdated");
    assert_eq!(
        ports.shown(project.get()).unwrap().counts.unwrap().outdated,
        1
    );
}

mod over_http {
    //! The positive way through the real server: the registry, the proof of the UI and the right
    //! to manage together let a person set the setting and delete a text.

    use serde_json::{Value, json};

    use crate::consts::URL_SCHEME;
    use crate::security_http_tests::{bearer, command_request, status};
    use crate::security_tests::{command, folders, run};

    /// The headers of a call from the UI of the same origin.
    fn proof(url: &str, token: &str) -> Vec<String> {
        let address = url.trim_start_matches(URL_SCHEME);
        vec![
            bearer(token),
            format!("Origin: {URL_SCHEME}{address}"),
            "Sec-Fetch-Site: same-origin".to_owned(),
        ]
    }

    fn as_ui(url: &str, token: &str, id: &str, body: &Value) -> String {
        command_request(url, id, &proof(url, token), body)
    }

    fn traffic(source: String) -> impl FnOnce(&str, &str) -> Vec<String> + Send + 'static {
        move |url, token| {
            let added = command(
                url,
                Some(token),
                "projects.add",
                &json!({ "source": source }),
            );
            assert!(added.contains("\"project\":1"), "{added}");
            let set = json!({ "project": 1, "agent_write": "on" });
            let plain = [bearer(token)];
            let refused = command_request(url, "explain_agents.settings_set", &plain, &set);
            assert_ne!(status(&refused), 200, "{refused}");
            let allowed = as_ui(url, token, "explain_agents.settings_set", &set);
            assert_eq!(status(&allowed), 200, "{allowed}");
            assert!(allowed.contains("\"agent_write\":\"on\""), "{allowed}");
            let read = command(
                url,
                Some(token),
                "explain_agents.settings_get",
                &json!({ "project": 1 }),
            );
            assert!(read.contains("\"agent_write\":\"on\""), "{read}");
            let symbol = json!({ "project": 1, "symbol": 1 });
            let kept = command_request(url, "explain_agents.delete", &plain, &symbol);
            assert_ne!(status(&kept), 200, "{kept}");
            let deleted = as_ui(url, token, "explain_agents.delete", &symbol);
            assert_eq!(status(&deleted), 200, "{deleted}");
            assert!(deleted.contains("\"deleted\":false"), "{deleted}");
            vec![refused, allowed, read, kept, deleted]
        }
    }

    #[test]
    fn a_person_with_the_proof_sets_the_setting_and_deletes_a_text() {
        let folders = folders();
        let outcome = run(&folders, traffic(folders.project.display().to_string()));
        assert_eq!(outcome.answers.len(), 5);
    }
}
