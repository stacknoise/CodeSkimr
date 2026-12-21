//! Tests of the text that a sub project inherits from its main project (ADR 0269).

use std::sync::Arc;

use codeskimr_domain::{
    AgentWrite, InstructionContent, InstructionScope, InstructionVisibility, Place, Placement,
    Project, ProjectId, ProjectName, ProjectSource, RelativePath, ScopeKind, Timestamp,
};

use super::memory::MemoryInstructions;
use super::{HandoutAsk, InstructionService, WriteRequest, Writer};
use crate::error::CodedError;
use crate::ports::{
    Clock, ProjectGroup, ProjectGroups, SubFolders, SubProjectRequest, TextRedactor,
};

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

/// `SUB` lies below `MAIN`; every other project has no main project.
struct Placed;

impl ProjectGroups for Placed {
    fn placement(&self, id: ProjectId) -> Result<Option<Placement>, CodedError> {
        Ok((id == SUB).then(|| Placement {
            parent: Some(MAIN),
            path: RelativePath::new("backend").unwrap(),
        }))
    }

    fn sub_projects(&self, _: ProjectId) -> Result<SubFolders, CodedError> {
        Ok(Vec::new())
    }

    fn clone_paths(&self, _: &ProjectSource) -> Result<Vec<RelativePath>, CodedError> {
        Ok(Vec::new())
    }

    fn groups(&self) -> Result<crate::ports::GroupList, CodedError> {
        Ok(Vec::new())
    }

    fn add_group(
        &self,
        _: ProjectName,
        _: ProjectSource,
        _: &[SubProjectRequest],
    ) -> Result<ProjectGroup, CodedError> {
        Ok(unused())
    }

    fn add_sub_projects(
        &self,
        _: ProjectId,
        _: &[SubProjectRequest],
    ) -> Result<Vec<Project>, CodedError> {
        Ok(Vec::new())
    }
}

fn unused() -> ProjectGroup {
    unreachable!("the tests only read placements")
}

fn service(with_groups: bool) -> InstructionService {
    let store = Arc::new(MemoryInstructions::default());
    let service = InstructionService::new((store.clone(), store), Arc::new(Keep), Arc::new(Fixed));
    if with_groups {
        service.with_groups(Arc::new(Placed))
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
    let handed = service
        .handout(SUB, "a", (&Place::default(), ask(usize::MAX, usize::MAX)))
        .unwrap();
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
    let store_writer = Writer::Agent("a".to_owned());
    service.set_agent_write(MAIN, AgentWrite::Proposal).unwrap();
    let request = WriteRequest {
        id: None,
        content: InstructionContent {
            title: "t".to_owned(),
            body: "proposal of an agent".to_owned(),
            reason: None,
        },
        scope: None,
        visibility: InstructionVisibility::Project,
        base_revision: None,
    };
    service.write(MAIN, &store_writer, request).unwrap();
    let handed = service
        .handout(SUB, "a", (&Place::default(), ask(usize::MAX, usize::MAX)))
        .unwrap();
    assert!(handed.inherited.approved.is_empty());
    assert!(handed.unreviewed.is_empty());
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
