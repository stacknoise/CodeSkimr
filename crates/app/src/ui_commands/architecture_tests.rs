//! The commands of the setting `architecture.agent_write` (ADR 0188): only a person sets it, the
//! proof of the UI is needed whoever calls, and it reads as `off` until it is set.

use std::num::NonZeroU32;

use codeskimr_application::ports::ArchitectureSettings;
use codeskimr_domain::{ArchitectureWrite, ProjectId};
use codeskimr_storage::SqliteStore;
use serde_json::{Value, json};

use super::tests::Fixture;
use crate::principal;

const DENIED: &str = "AUTH-401";
const NO_PROOF: &str = "API-402";

fn set(project: u64, value: &str) -> Value {
    json!({ "project": project, "agent_write": value })
}

#[test]
fn nobody_sets_the_setting_without_the_proof_of_the_ui() {
    let fixture = Fixture::installed(None);
    let project = fixture.scanned();
    let callers = [
        ("owner", principal::resolve()),
        ("mcp client", principal::remote_client()),
        ("browser client", principal::browser_client()),
        ("nobody", principal::nobody()),
    ];
    for (who, caller) in callers {
        let answer = fixture.call_as(caller, "architecture.settings_set", set(project, "full"));
        assert_eq!(answer, Err(NO_PROOF), "{who} sets the setting");
    }
}

#[test]
fn the_setting_reads_as_off_until_a_person_sets_it() {
    let fixture = Fixture::installed(None);
    let project = fixture.scanned();
    let read = |fixture: &Fixture| {
        fixture
            .call("architecture.settings_get", json!({ "project": project }))
            .unwrap()
    };
    assert_eq!(read(&fixture)["agent_write"], "off");
    let store = SqliteStore::open(&fixture.locations.database(), NonZeroU32::MIN).unwrap();
    store
        .set_architecture_write(ProjectId::new(project), ArchitectureWrite::Strengthen)
        .unwrap();
    assert_eq!(read(&fixture)["agent_write"], "strengthen");
}

#[test]
fn reading_the_setting_needs_the_right_to_read() {
    let fixture = Fixture::installed(None);
    let project = fixture.scanned();
    let input = || json!({ "project": project });
    let nobody = fixture.call_as(principal::nobody(), "architecture.settings_get", input());
    assert_eq!(nobody, Err(DENIED));
    let reader = fixture.call_as(principal::reader(), "architecture.settings_get", input());
    assert!(reader.is_ok());
}
