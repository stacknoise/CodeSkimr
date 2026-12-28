//! Tests of the text that a sub project inherits from its main project (ADR 0269).

use std::sync::Arc;

use codeskimr_domain::{
    AgentWrite, InstructionContent, InstructionScope, InstructionStatus, InstructionVisibility,
    Place, ProjectId, ScopeKind, Timestamp,
};

use super::memory::{MemoryInstructions, PlacedGroups};
use super::{HandoutAsk, InstructionService, Saved, WriteRequest, Writer};
use crate::ports::{Clock, TextRedactor};
use codeskimr_codes::ErrorCode;

const MAIN: ProjectId = ProjectId::new(1);
const SUB: ProjectId = ProjectId::new(2);
const ALONE: ProjectId = ProjectId::new(3);

struct Fixed;

impl Clock for Fixed {
    fn now(&self) -> Timestamp {
        Timestamp(1000)
    }
}

struct Keep;

impl TextRedactor for Keep {
    fn redact(&self, text: &str) -> String {
        text.to_owned()
    }
}

fn service(with_groups: bool) -> InstructionService {
    service_over(&Arc::new(MemoryInstructions::default()), with_groups)
}

/// A service over `store`; two services over one store see the same documents.
fn service_over(store: &Arc<MemoryInstructions>, with_groups: bool) -> InstructionService {
    let store = store.clone();
    let service = InstructionService::new((store.clone(), store), Arc::new(Keep), Arc::new(Fixed));
    if with_groups {
        service.with_groups(Arc::new(PlacedGroups {
            sub: SUB,
            main: MAIN,
        }))
    } else {
        service
    }
}

fn put(
    service: &InstructionService,
    project: ProjectId,
    scope: Option<(ScopeKind, &str)>,
    body: &str,
) {
    let request = WriteRequest {
        id: None,
        content: InstructionContent {
            title: "t".to_owned(),
            body: body.to_owned(),
            reason: None,
        },
        scope: scope.map(|(kind, name)| InstructionScope::new(kind, name).unwrap()),
        visibility: InstructionVisibility::Project,
        base_revision: None,
    };
    service
        .write(project, &Writer::Person("owner".to_owned()), request)
        .unwrap();
}

fn ask(budget: usize, limit: usize) -> HandoutAsk {
    HandoutAsk {
        budget,
        limit,
        include_unreviewed: true,
    }
}

/// What the agent `a` is handed for the sub project, with room for everything.
fn handed_for_sub(service: &InstructionService) -> super::Handed {
    service
        .handout(SUB, "a", (&Place::default(), ask(usize::MAX, usize::MAX)))
        .unwrap()
}

fn bodies(list: &[codeskimr_domain::Instruction]) -> Vec<&str> {
    list.iter()
        .map(|found| found.content.body.as_str())
        .collect()
}

#[test]
fn a_sub_project_is_handed_the_approved_text_of_its_main_project_after_its_own() {
    let service = service(true);
    put(&service, MAIN, None, "for all");
    put(&service, SUB, None, "for backend");
    let handed = handed_for_sub(&service);
    assert_eq!(bodies(&handed.approved), ["for backend"]);
    assert_eq!(handed.inherited.from, Some(MAIN));
    assert_eq!(bodies(&handed.inherited.approved), ["for all"]);
    assert_eq!(handed.inherited.total, 1);
}

#[test]
fn only_the_text_for_the_whole_main_project_is_inherited() {
    let service = service(true);
    put(
        &service,
        MAIN,
        Some((ScopeKind::Folder, "backend")),
        "a folder",
    );
    put(&service, MAIN, None, "for all");
    let place = Place {
        path: Some("backend/x.rs"),
        ..Place::default()
    };
    let handed = service
        .handout(SUB, "a", (&place, ask(usize::MAX, usize::MAX)))
        .unwrap();
    assert_eq!(bodies(&handed.inherited.approved), ["for all"]);
}

#[test]
fn nothing_unreviewed_is_inherited_not_even_for_the_asking_caller() {
    let service = service(true);
    service.set_agent_write(MAIN, AgentWrite::Proposal).unwrap();
    let proposal = request("proposal of an agent", InstructionVisibility::Project);
    service.write(MAIN, &agent(), proposal).unwrap();
    let handed = handed_for_sub(&service);
    assert_eq!(handed.inherited.approved, Vec::new());
    assert_eq!(handed.unreviewed, Vec::new());
}

#[test]
fn a_project_without_a_main_project_and_a_service_without_groups_inherit_nothing() {
    let with = service(true);
    put(&with, MAIN, None, "for all");
    put(&with, ALONE, None, "mine");
    let handed = with
        .handout(ALONE, "a", (&Place::default(), ask(usize::MAX, usize::MAX)))
        .unwrap();
    assert_eq!(handed.inherited.from, None);
    assert_eq!(bodies(&handed.approved), ["mine"]);
    let without = service(false);
    put(&without, MAIN, None, "for all");
    let handed = without
        .handout(SUB, "a", (&Place::default(), ask(usize::MAX, usize::MAX)))
        .unwrap();
    assert_eq!(handed.inherited.from, None);
}

#[test]
fn inherited_text_takes_at_most_a_third_of_the_room_and_the_own_text_gets_the_rest() {
    let service = service(true);
    for body in ["aaaaaaaaaa", "bbbbbbbbbb", "cccccccccc"] {
        put(&service, MAIN, None, body);
    }
    put(&service, SUB, None, "own");
    let handed = service
        .handout(SUB, "a", (&Place::default(), ask(30, 3)))
        .unwrap();
    assert_eq!(handed.inherited.approved.len(), 1);
    assert_eq!(handed.inherited.total, 3);
    assert!(handed.inherited.cut);
    assert_eq!(bodies(&handed.approved), ["own"]);
}

#[test]
fn the_own_text_always_keeps_at_least_one_document_of_a_small_limit() {
    let service = service(true);
    put(&service, MAIN, None, "for all");
    put(&service, SUB, None, "own");
    for (limit, inherited, own) in [(1, 0, 1), (2, 1, 1)] {
        let handed = service
            .handout(SUB, "a", (&Place::default(), ask(usize::MAX, limit)))
            .unwrap();
        assert_eq!(
            (handed.inherited.approved.len(), handed.approved.len()),
            (inherited, own),
            "limit {limit}"
        );
    }
}

fn request(body: &str, visibility: InstructionVisibility) -> WriteRequest {
    WriteRequest {
        id: None,
        content: InstructionContent {
            title: "t".to_owned(),
            body: body.to_owned(),
            reason: None,
        },
        scope: None,
        visibility,
        base_revision: None,
    }
}

fn agent() -> Writer {
    Writer::Agent("a".to_owned())
}

fn code_of<T: std::fmt::Debug>(result: Result<T, crate::error::CodedError>) -> ErrorCode {
    codeskimr_codes::Coded::code(&result.unwrap_err())
}

#[test]
fn an_agent_writes_for_all_sub_projects_only_as_a_proposal_even_under_direct() {
    let service = service(true);
    service.set_agent_write(MAIN, AgentWrite::Direct).unwrap();
    let (stored_in, written) = service
        .write_for_sub_projects(
            SUB,
            &agent(),
            request("for all", InstructionVisibility::Project),
        )
        .unwrap();
    assert_eq!(stored_in, MAIN);
    assert!(matches!(written.saved, Saved::Document(ref found)
        if found.status == InstructionStatus::Proposed));
    let handed = handed_for_sub(&service);
    assert_eq!(handed.inherited.approved, Vec::new());
}

#[test]
fn a_direct_write_to_a_main_project_is_a_proposal_too_but_not_in_a_plain_project() {
    let service = service(true);
    service.set_agent_write(MAIN, AgentWrite::Direct).unwrap();
    service.set_agent_write(ALONE, AgentWrite::Direct).unwrap();
    let status = |project| {
        let written = service
            .write(
                project,
                &agent(),
                request("x", InstructionVisibility::Project),
            )
            .unwrap();
        match written.saved {
            Saved::Document(found)
            | Saved::Proposal {
                instruction: found, ..
            } => found.status,
        }
    };
    assert_eq!(status(MAIN), InstructionStatus::Proposed);
    assert_eq!(status(ALONE), InstructionStatus::Approved);
}

#[test]
fn the_setting_of_the_main_project_decides_not_the_one_of_the_sub_project() {
    let service = service(true);
    service.set_agent_write(SUB, AgentWrite::Direct).unwrap();
    service.set_agent_write(MAIN, AgentWrite::Off).unwrap();
    let result = service.write_for_sub_projects(
        SUB,
        &agent(),
        request("for all", InstructionVisibility::Project),
    );
    assert_eq!(code_of(result), ErrorCode::InstructionNotAllowed);
    service.set_agent_write(SUB, AgentWrite::Off).unwrap();
    service.set_agent_write(MAIN, AgentWrite::Proposal).unwrap();
    let allowed = service.write_for_sub_projects(
        SUB,
        &agent(),
        request("for all", InstructionVisibility::Project),
    );
    assert!(allowed.is_ok());
}

#[test]
fn an_agent_never_replaces_approved_text_of_a_main_project_even_under_direct() {
    let service = service(true);
    let owner = Writer::Person("owner".to_owned());
    let (_, first) = service
        .write_for_sub_projects(SUB, &owner, request("rule", InstructionVisibility::Project))
        .unwrap();
    let Saved::Document(stored) = first.saved else {
        unreachable!("a person stores a document")
    };
    service.set_agent_write(MAIN, AgentWrite::Direct).unwrap();
    let change = WriteRequest {
        id: Some(stored.id),
        base_revision: Some(stored.revision),
        ..request("changed by an agent", InstructionVisibility::Project)
    };
    let (_, written) = service
        .write_for_sub_projects(SUB, &agent(), change)
        .unwrap();
    assert!(matches!(written.saved, Saved::Proposal { .. }));
    assert_eq!(
        bodies(&handed_for_sub(&service).inherited.approved),
        ["rule"]
    );
}

#[test]
fn only_text_for_the_whole_project_and_all_agents_can_be_written_for_sub_projects() {
    let service = service(true);
    service.set_agent_write(MAIN, AgentWrite::Proposal).unwrap();
    let own = request("x", InstructionVisibility::Own);
    let folder = WriteRequest {
        scope: Some(InstructionScope::new(ScopeKind::Folder, "src").unwrap()),
        ..request("x", InstructionVisibility::Project)
    };
    for refused in [own, folder] {
        let result = service.write_for_sub_projects(SUB, &agent(), refused);
        assert_eq!(code_of(result), ErrorCode::InstructionNoMainProject);
    }
    let alone = service.write_for_sub_projects(
        ALONE,
        &agent(),
        request("x", InstructionVisibility::Project),
    );
    assert_eq!(code_of(alone), ErrorCode::InstructionNoMainProject);
}

#[test]
fn a_person_writes_for_all_sub_projects_approved_text_that_they_inherit() {
    let service = service(true);
    let owner = Writer::Person("owner".to_owned());
    service
        .write_for_sub_projects(
            SUB,
            &owner,
            request("for all", InstructionVisibility::Project),
        )
        .unwrap();
    let handed = handed_for_sub(&service);
    assert_eq!(bodies(&handed.inherited.approved), ["for all"]);
}

#[test]
fn text_that_an_agent_approved_under_direct_before_the_project_had_sub_projects_is_not_inherited() {
    let store = Arc::new(MemoryInstructions::default());
    let alone = service_over(&store, false);
    alone.set_agent_write(MAIN, AgentWrite::Direct).unwrap();
    alone
        .write(
            MAIN,
            &agent(),
            request("by an agent", InstructionVisibility::Project),
        )
        .unwrap();
    let grouped = service_over(&store, true);
    assert_eq!(handed_for_sub(&grouped).inherited.approved, Vec::new());
    put(&grouped, MAIN, None, "by a person");
    let inherited = handed_for_sub(&grouped).inherited;
    assert_eq!(bodies(&inherited.approved), ["by a person"]);
    assert_eq!(inherited.total, 1);
}

#[test]
fn a_change_of_a_folder_text_of_the_main_project_is_not_a_text_for_all_sub_projects() {
    let service = service(true);
    let owner = Writer::Person("owner".to_owned());
    put(&service, MAIN, Some((ScopeKind::Folder, "src")), "a folder");
    let stored = service.list(MAIN, super::Viewer::Person, super::ListFilter::default());
    let id = stored.unwrap()[0].id;
    let change = WriteRequest {
        id: Some(id),
        base_revision: Some(1),
        ..request("x", InstructionVisibility::Project)
    };
    for writer in [&agent(), &owner] {
        let result = service.write_for_sub_projects(SUB, writer, change.clone());
        assert_eq!(code_of(result), ErrorCode::InstructionNoMainProject);
    }
}

#[test]
fn an_export_holds_the_own_text_of_one_level_never_the_inherited_or_that_of_another_level() {
    let service = service(true);
    put(&service, MAIN, None, "alpha rule");
    put(&service, SUB, None, "beta rule");
    let sub = service.export(SUB).unwrap();
    assert_eq!(sub.documents, 1);
    assert!(sub.text.contains("beta rule"));
    assert!(!sub.text.contains("alpha rule"));
    let main = service.export(MAIN).unwrap();
    assert_eq!(main.documents, 1);
    assert!(main.text.contains("alpha rule"));
    assert!(!main.text.contains("beta rule"));
}
