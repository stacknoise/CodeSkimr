//! The commands of the setting `architecture.agent_write` (ADR 0188): only a person sets it, the
//! proof of the UI is needed whoever calls, and it reads as `off` until it is set.

use std::num::NonZeroU32;

use codeskimr_application::ports::ArchitectureSettings;
use codeskimr_domain::{ArchitectureWrite, ProjectId};
use codeskimr_storage::SqliteStore;
use serde_json::{Value, json};

use crate::principal;
use crate::ui_commands::tests::Fixture;

pub(crate) const DENIED: &str = "AUTH-401";
pub(crate) const NO_PROOF: &str = "API-402";

fn set(project: u64, value: &str) -> Value {
    json!({ "project": project, "agent_write": value })
}

#[test]
fn nobody_sets_the_setting_without_the_proof_of_the_ui() {
    let fixture = Fixture::installed(None);
    let project = fixture.scanned();
    let answers: Vec<_> = [
        principal::resolve(),
        principal::remote_client(),
        principal::browser_client(),
        principal::nobody(),
    ]
    .into_iter()
    .map(|caller| fixture.call_as(caller, "architecture.settings_set", set(project, "full")))
    .collect();
    assert!(
        answers.iter().all(|answer| *answer == Err(NO_PROOF)),
        "{answers:?}"
    );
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

mod files {
    use std::fs;

    use codeskimr_application::architecture_edit::{ArchitectureEdit, ArchitectureEdits};
    use codeskimr_application::config::{CycleRule, ForbidRule, Rules};
    use codeskimr_application::ports::ProjectFileText;
    use codeskimr_codes::Coded;

    use super::*;
    use crate::architecture_service::ProjectFiles;
    use crate::project_roots::ProjectRoots;

    const FILE: &str = ".codeskimr.toml";

    fn edits(fixture: &Fixture, project: u64) -> (ArchitectureEdits, ProjectId) {
        let store = std::sync::Arc::new(
            SqliteStore::open(&fixture.locations.database(), NonZeroU32::MIN).unwrap(),
        );
        let id = ProjectId::new(project);
        store
            .set_architecture_write(id, ArchitectureWrite::Full)
            .unwrap();
        let files = std::sync::Arc::new(ProjectFiles::new(
            store.clone(),
            ProjectRoots::new(&fixture.locations),
        ));
        (ArchitectureEdits::new(store, files), id)
    }

    fn installed() -> (Fixture, u64) {
        let fixture = Fixture::installed(None);
        let project = fixture.scanned();
        (fixture, project)
    }

    fn rules() -> ArchitectureEdit {
        ArchitectureEdit {
            layers: None,
            rules: Some(Rules {
                cycles: CycleRule::Deny,
                forbid: vec![ForbidRule {
                    from: "app.core".to_owned(),
                    to: "app.ui".to_owned(),
                    reason: None,
                }],
                public_api: Vec::new(),
            }),
        }
    }

    #[test]
    fn a_write_replaces_only_the_rules_and_keeps_the_rest_of_the_file() {
        let fixture = Fixture::installed(None);
        let project = fixture.scanned();
        let path = fixture.root.path().join("app").join(FILE);
        fs::write(&path, "# mine\n[scan]\nheader_language = \"c\"\n").unwrap();
        let (edits, id) = edits(&fixture, project);
        let digest = edits.preview(id, &rules()).unwrap().digest;
        edits.apply(id, &rules(), &digest).unwrap();
        let text = fs::read_to_string(path).unwrap();
        assert!(
            text.starts_with("# mine\n[scan]\nheader_language = \"c\"\n"),
            "{text}"
        );
        assert!(text.contains("[[rules.forbid]]"), "{text}");
    }

    #[cfg(unix)]
    #[test]
    fn a_link_as_project_file_is_neither_read_nor_replaced() {
        let (fixture, project) = installed();
        let target = fixture.root.path().join("elsewhere.toml");
        fs::write(&target, "").unwrap();
        link_to(&target, &fixture.root.path().join("app").join(FILE));
        let (edits, id) = edits(&fixture, project);
        let code = edits.preview(id, &rules()).unwrap_err().code();
        assert_eq!(code.entry().id, "CFG-102");
        assert_eq!(fs::read_to_string(&target).unwrap(), "");
    }

    #[cfg(unix)]
    fn link_to(target: &std::path::Path, at: &std::path::Path) {
        std::os::unix::fs::symlink(target, at).unwrap();
    }

    #[test]
    fn a_file_over_the_size_limit_is_refused_and_stays() {
        let fixture = Fixture::installed(None);
        let project = fixture.scanned();
        let path = fixture.root.path().join("app").join(FILE);
        let before = format!("# {}\n", "x".repeat(1_048_600));
        fs::write(&path, &before).unwrap();
        let (edits, id) = edits(&fixture, project);
        assert!(edits.preview(id, &rules()).is_err());
        assert_eq!(fs::read_to_string(path).unwrap(), before);
    }

    #[test]
    fn an_unknown_project_has_no_file() {
        let fixture = Fixture::installed(None);
        let project = fixture.scanned();
        let (_, id) = edits(&fixture, project);
        let store = std::sync::Arc::new(
            SqliteStore::open(&fixture.locations.database(), NonZeroU32::MIN).unwrap(),
        );
        let files = ProjectFiles::new(store, ProjectRoots::new(&fixture.locations));
        assert!(files.read(ProjectId::new(4242)).is_err());
        assert_eq!(id, ProjectId::new(project));
    }
}
