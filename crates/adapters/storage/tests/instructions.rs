//! Instructions for agents and their proposals in the project database (ADR 0153).
#![cfg(test)]

#[cfg(test)]
mod common;

use std::num::NonZeroU32;

use codeskimr_application::ports::{
    Decision, DecisionResult, InstructionCreation, InstructionSettings, InstructionStore,
    ProposalPut, Replacement, StoreLimits,
};
use codeskimr_codes::{Coded, DETAIL_HELD, DETAIL_LIMIT};
use codeskimr_domain::{
    AgentWrite, Approval, Instruction, InstructionContent, InstructionId, InstructionOrigin,
    InstructionScope, InstructionStatus, InstructionVisibility, NewInstruction, NewProposal,
    ProjectId, Proposal, ProposalId, ScopeKind, Timestamp,
};
use codeskimr_storage::{ProjectDb, SqliteStore};
use common::{PROJECT, code_of, project, registered_store};

const LIMITS: StoreLimits = StoreLimits {
    documents: 3,
    agent_documents: 100,
    agent_documents_per_author: 100,
    proposals_per_author: 2,
    proposals_per_project: 3,
};
const NOW: Timestamp = Timestamp(100);

fn content(body: &str) -> InstructionContent {
    InstructionContent {
        title: "Title".to_owned(),
        body: body.to_owned(),
        reason: Some("because".to_owned()),
    }
}

fn creation(body: &str, status: InstructionStatus, author: &str) -> InstructionCreation {
    InstructionCreation {
        new: NewInstruction {
            project: PROJECT,
            content: content(body),
            scope: InstructionScope::new(ScopeKind::Folder, "src").unwrap(),
            visibility: InstructionVisibility::Project,
            status,
            origin: InstructionOrigin::Agent,
            author_name: author.to_owned(),
            source_path: None,
            source_hash: None,
            approved_by: None,
        },
        now: NOW,
        limits: LIMITS,
    }
}

fn approved(store: &ProjectDb, body: &str) -> Instruction {
    store
        .create_instruction(&creation(body, InstructionStatus::Approved, "tester"))
        .unwrap()
}

fn propose(store: &ProjectDb, of: &Instruction, author: &str, body: &str) -> Proposal {
    store
        .put_proposal(&ProposalPut {
            project: PROJECT,
            new: NewProposal {
                instruction: of.id,
                content: content(body),
                author_name: author.to_owned(),
                base_revision: of.revision,
            },
            now: NOW,
            limits: LIMITS,
        })
        .unwrap()
}

fn decision(of: &Instruction, proposal: Option<&Proposal>, revision: u64) -> Decision {
    Decision {
        project: PROJECT,
        id: of.id,
        proposal: proposal.map(|found| found.id),
        revision,
        approved_by: Some("owner".to_owned()),
        now: Timestamp(200),
    }
}

fn replacement(of: &Instruction, base_revision: u64, body: &str) -> Replacement {
    Replacement {
        project: PROJECT,
        id: of.id,
        base_revision,
        content: content(body),
        scope: None,
        visibility: InstructionVisibility::Project,
        status: InstructionStatus::Approved,
        origin: InstructionOrigin::Person,
        author_name: "owner".to_owned(),
        approved_by: Some("owner".to_owned()),
        now: Timestamp(200),
    }
}

#[test]
fn a_document_is_stored_and_listed_with_all_its_fields() {
    let store = registered_store();
    let stored = approved(&store, "text");
    assert_eq!(stored.revision, 1);
    let listed = store.list_instructions(PROJECT).unwrap();
    assert_eq!(listed.len(), 1);
    assert_eq!(listed[0], stored);
    assert_eq!(listed[0].scope.name, "src");
    assert_eq!(listed[0].content.reason.as_deref(), Some("because"));
    assert_eq!(listed[0].created, NOW);
}

#[test]
fn replacing_counts_the_revision_and_rejects_open_proposals_as_outdated() {
    let store = registered_store();
    let stored = approved(&store, "one");
    propose(&store, &stored, "a", "p1");
    propose(&store, &stored, "b", "p2");
    let changed = store
        .replace_instruction(&replacement(&stored, 1, "two"))
        .unwrap();
    assert_eq!(changed.instruction.revision, 2);
    assert_eq!(changed.instruction.content.body, "two");
    assert_eq!(changed.instruction.origin, InstructionOrigin::Person);
    assert_eq!(changed.outdated, 2);
    assert_eq!(store.list_proposals(PROJECT).unwrap(), Vec::new());
}

#[test]
fn replacing_with_an_old_revision_is_a_conflict_and_changes_nothing() {
    let store = registered_store();
    let stored = approved(&store, "one");
    let error = store
        .replace_instruction(&replacement(&stored, 7, "two"))
        .unwrap_err();
    assert_eq!(code_of(&error), "INS-301");
    assert_eq!(
        store.list_instructions(PROJECT).unwrap()[0].content.body,
        "one"
    );
}

#[test]
fn a_proposal_of_the_same_author_replaces_the_older_one() {
    let store = registered_store();
    let stored = approved(&store, "one");
    let first = propose(&store, &stored, "a", "p1");
    let second = propose(&store, &stored, "a", "p2");
    assert_eq!(second.id, first.id);
    assert_eq!(second.revision, first.revision + 1);
    assert_eq!(second.created, first.created);
    let open = store.list_proposals(PROJECT).unwrap();
    assert_eq!(open.len(), 1);
    assert_eq!(open[0].content.body, "p2");
}

#[test]
fn a_proposal_against_an_old_revision_is_a_conflict() {
    let store = registered_store();
    let stored = approved(&store, "one");
    store
        .replace_instruction(&replacement(&stored, 1, "two"))
        .unwrap();
    let error = store
        .put_proposal(&ProposalPut {
            project: PROJECT,
            new: NewProposal {
                instruction: stored.id,
                content: content("late"),
                author_name: "a".to_owned(),
                base_revision: 1,
            },
            now: NOW,
            limits: LIMITS,
        })
        .unwrap_err();
    assert_eq!(code_of(&error), "INS-301");
}

#[test]
fn approving_a_proposal_makes_it_the_text_and_outdates_the_others() {
    let store = registered_store();
    let stored = approved(&store, "one");
    let chosen = propose(&store, &stored, "a", "p1");
    propose(&store, &stored, "b", "p2");
    let changed = store
        .approve(&decision(&stored, Some(&chosen), chosen.revision))
        .unwrap();
    assert_eq!(changed.instruction.content.body, "p1");
    assert_eq!(changed.instruction.revision, 2);
    assert_eq!(changed.instruction.author_name, "a");
    assert_eq!(changed.outdated, 1);
    assert_eq!(store.list_proposals(PROJECT).unwrap(), Vec::new());
}

#[test]
fn approving_with_an_old_proposal_revision_changes_nothing() {
    let store = registered_store();
    let stored = approved(&store, "one");
    let first = propose(&store, &stored, "a", "p1");
    propose(&store, &stored, "a", "p2");
    let error = store
        .approve(&decision(&stored, Some(&first), first.revision))
        .unwrap_err();
    assert_eq!(code_of(&error), "INS-301");
    assert_eq!(
        store.list_instructions(PROJECT).unwrap()[0].content.body,
        "one"
    );
    assert_eq!(store.list_proposals(PROJECT).unwrap().len(), 1);
}

#[test]
fn approving_something_that_is_not_there_answers_not_found() {
    let store = registered_store();
    let stored = approved(&store, "one");
    let missing = Decision {
        proposal: Some(ProposalId::new(99)),
        ..decision(&stored, None, 1)
    };
    assert_eq!(code_of(&store.approve(&missing).unwrap_err()), "INS-201");
    let gone = Decision {
        id: InstructionId::new(99),
        ..decision(&stored, None, 1)
    };
    assert_eq!(code_of(&store.approve(&gone).unwrap_err()), "INS-201");
}

#[test]
fn approving_a_proposed_document_makes_it_approved() {
    let store = registered_store();
    let proposed = store
        .create_instruction(&creation("idea", InstructionStatus::Proposed, "a"))
        .unwrap();
    let changed = store
        .approve(&decision(&proposed, None, proposed.revision))
        .unwrap();
    assert_eq!(changed.instruction.status, InstructionStatus::Approved);
    assert_eq!(changed.instruction.revision, proposed.revision + 1);
    assert_eq!(changed.instruction.approved_by.as_deref(), Some("owner"));
}

#[test]
fn rejecting_a_proposal_keeps_the_text_and_rejecting_a_proposed_document_deletes_it() {
    let store = registered_store();
    let stored = approved(&store, "one");
    let proposal = propose(&store, &stored, "a", "p1");
    store
        .reject(&decision(&stored, Some(&proposal), proposal.revision))
        .unwrap();
    assert_eq!(store.list_proposals(PROJECT).unwrap(), Vec::new());
    assert_eq!(store.list_instructions(PROJECT).unwrap().len(), 1);
    let proposed = store
        .create_instruction(&creation("idea", InstructionStatus::Proposed, "a"))
        .unwrap();
    store
        .reject(&decision(&proposed, None, proposed.revision))
        .unwrap();
    assert_eq!(store.list_instructions(PROJECT).unwrap().len(), 1);
}

#[test]
fn the_waiting_decisions_are_counted_without_reading_the_documents() {
    let store = registered_store();
    assert_eq!(store.count_waiting(PROJECT).unwrap(), 0);
    let stored = approved(&store, "one");
    propose(&store, &stored, "a", "p1");
    propose(&store, &stored, "b", "p2");
    store
        .create_instruction(&creation("idea", InstructionStatus::Proposed, "a"))
        .unwrap();
    assert_eq!(store.count_waiting(PROJECT).unwrap(), 3);
    let listed = store.list_proposals(PROJECT).unwrap().len()
        + store
            .list_instructions(PROJECT)
            .unwrap()
            .iter()
            .filter(|found| found.status == InstructionStatus::Proposed)
            .count();
    assert_eq!(
        usize::try_from(store.count_waiting(PROJECT).unwrap()).unwrap(),
        listed
    );
}

#[test]
fn deleting_removes_the_document_with_its_proposals() {
    let store = registered_store();
    let stored = approved(&store, "one");
    propose(&store, &stored, "a", "p1");
    store.delete_instruction(PROJECT, stored.id).unwrap();
    assert_eq!(store.list_instructions(PROJECT).unwrap(), Vec::new());
    assert_eq!(store.list_proposals(PROJECT).unwrap(), Vec::new());
    let error = store.delete_instruction(PROJECT, stored.id).unwrap_err();
    assert_eq!(code_of(&error), "INS-201");
}

/// The names and values of the details of an error, in the order the error gives them.
fn named_details(error: &impl Coded) -> Vec<(&'static str, String)> {
    error
        .details()
        .into_iter()
        .map(|detail| (detail.name, detail.value))
        .collect()
}

#[test]
fn the_limits_are_kept_inside_the_store() {
    let store = registered_store();
    let first = approved(&store, "one");
    for number in 0..2 {
        propose(&store, &first, "a", &format!("p{number}x"));
    }
    propose(&store, &first, "b", "other");
    let over_author = store
        .create_instruction(&creation("idea", InstructionStatus::Proposed, "b"))
        .and_then(|second| {
            store.put_proposal(&ProposalPut {
                project: PROJECT,
                new: NewProposal {
                    instruction: second.id,
                    content: content("x"),
                    author_name: "c".to_owned(),
                    base_revision: second.revision,
                },
                now: NOW,
                limits: LIMITS,
            })
        });
    let error = over_author.unwrap_err();
    assert_eq!(code_of(&error), "INS-501");
    assert_eq!(
        named_details(&error),
        [
            (DETAIL_LIMIT, LIMITS.proposals_per_project.to_string()),
            (DETAIL_HELD, LIMITS.proposals_per_project.to_string())
        ],
        "the caller is told the limit that was reached and what is held"
    );
}

#[test]
fn the_limit_of_one_author_names_itself_and_what_the_author_holds() {
    let store = registered_store();
    let documents: Vec<Instruction> = (0..3).map(|_| approved(&store, "x")).collect();
    for document in &documents[..2] {
        propose(&store, document, "a", "idea");
    }
    let third = &documents[2];
    let error = store
        .put_proposal(&ProposalPut {
            project: PROJECT,
            new: NewProposal {
                instruction: third.id,
                content: content("one more"),
                author_name: "a".to_owned(),
                base_revision: third.revision,
            },
            now: NOW,
            limits: LIMITS,
        })
        .unwrap_err();
    assert_eq!(code_of(&error), "INS-501");
    assert_eq!(
        named_details(&error),
        [
            (DETAIL_LIMIT, LIMITS.proposals_per_author.to_string()),
            (DETAIL_HELD, LIMITS.proposals_per_author.to_string())
        ]
    );
}

#[test]
fn the_number_of_documents_is_limited() {
    let store = registered_store();
    for _ in 0..LIMITS.documents {
        approved(&store, "x");
    }
    let error = store
        .create_instruction(&creation("x", InstructionStatus::Approved, "tester"))
        .unwrap_err();
    assert_eq!(code_of(&error), "INS-501");
}

#[test]
fn an_unknown_project_is_not_found() {
    let store = SqliteStore::open_in_memory(NonZeroU32::MIN).unwrap();
    let error = store
        .create_instruction(&creation("x", InstructionStatus::Approved, "tester"))
        .unwrap_err();
    assert_eq!(code_of(&error), "PRJ-201");
}

#[test]
fn the_setting_is_off_until_it_is_set_and_belongs_to_the_project() {
    let store = SqliteStore::open_in_memory(NonZeroU32::MIN).unwrap();
    store.save_project(&project(1, "/work/a", &[])).unwrap();
    store.save_project(&project(2, "/work/b", &[])).unwrap();
    let (one, two) = (ProjectId::new(1), ProjectId::new(2));
    assert_eq!(store.agent_write(one).unwrap(), AgentWrite::Off);
    store.set_agent_write(one, AgentWrite::Proposal).unwrap();
    assert_eq!(store.agent_write(one).unwrap(), AgentWrite::Proposal);
    assert_eq!(store.agent_write(two).unwrap(), AgentWrite::Off);
    store.set_agent_write(one, AgentWrite::Direct).unwrap();
    assert_eq!(store.agent_write(one).unwrap(), AgentWrite::Direct);
}

#[test]
fn approving_stores_the_person_and_a_new_agent_text_has_none() {
    let store = registered_store();
    let stored = approved(&store, "direct text");
    assert_eq!(stored.approved_by, None, "an agent text has no approver");
    assert_eq!(
        stored.approval(),
        Approval::NoPerson,
        "and it is recorded as such"
    );
    let proposal = propose(&store, &stored, "a", "change");
    let changed = store
        .approve(&decision(&stored, Some(&proposal), proposal.revision))
        .unwrap();
    assert_eq!(changed.instruction.approved_by.as_deref(), Some("owner"));
    assert_eq!(changed.instruction.origin, InstructionOrigin::Agent);
    let listed = store.list_instructions(PROJECT).unwrap();
    assert_eq!(listed[0].approved_by.as_deref(), Some("owner"));
}

#[test]
fn a_replacement_stores_or_clears_the_approver() {
    let store = registered_store();
    let stored = approved(&store, "one");
    let by_person = store
        .replace_instruction(&replacement(&stored, stored.revision, "two"))
        .unwrap()
        .instruction;
    assert_eq!(by_person.approved_by.as_deref(), Some("owner"));
    let by_agent = Replacement {
        approved_by: None,
        origin: InstructionOrigin::Agent,
        ..replacement(&by_person, by_person.revision, "three")
    };
    let after = store.replace_instruction(&by_agent).unwrap().instruction;
    assert_eq!(after.approved_by, None);
}

/// A scan of the project whose naming rules are `rules`.
fn scan_with_rules(store: &ProjectDb, snapshot: u64, rules: &str) {
    use codeskimr_application::ports::SnapshotStore;
    use codeskimr_domain::ScanMode;
    let mut scan = common::data(common::header(snapshot, ScanMode::Full));
    scan.naming_rules = rules.to_owned();
    store.persist(scan).unwrap();
}

#[test]
fn an_instruction_about_a_module_follows_it_to_the_name_after_its_package() {
    let store = registered_store();
    scan_with_rules(&store, 10, "v1");
    let mut about = creation("body", InstructionStatus::Approved, "tester");
    about.new.scope = InstructionScope::new(ScopeKind::Module, "crates::domain::access").unwrap();
    let kept = store.create_instruction(&about).unwrap();
    let mut folder = creation("other", InstructionStatus::Approved, "tester");
    folder.new.scope = InstructionScope::new(ScopeKind::Folder, "crates/domain").unwrap();
    let folder = store.create_instruction(&folder).unwrap();
    scan_with_rules(&store, 11, "v1;packages=crates/domain=shop_domain");
    let scopes: Vec<_> = store
        .list_instructions(PROJECT)
        .unwrap()
        .into_iter()
        .map(|found| (found.id, found.scope.name.clone()))
        .collect();
    assert!(scopes.contains(&(kept.id, "shop_domain::access".to_owned())));
    assert!(scopes.contains(&(folder.id, "crates/domain".to_owned())));
}

#[test]
fn decisions_stay_after_the_proposal_is_gone_with_the_title_and_the_result_only() {
    let store = registered_store();
    let stored = approved(&store, "one");
    let rejected = propose(&store, &stored, "a", "secret body of the first");
    store
        .reject(&decision(&stored, Some(&rejected), rejected.revision))
        .unwrap();
    let chosen = propose(&store, &stored, "b", "second");
    store
        .approve(&decision(&stored, Some(&chosen), chosen.revision))
        .unwrap();
    let idea = store
        .create_instruction(&creation("idea", InstructionStatus::Proposed, "a"))
        .unwrap();
    store
        .approve(&decision(&idea, None, idea.revision))
        .unwrap();

    let listed = store.list_decisions(PROJECT).unwrap();

    let results: Vec<_> = listed.iter().map(|found| found.result).collect();
    assert_eq!(
        results,
        [
            DecisionResult::Approved,
            DecisionResult::Approved,
            DecisionResult::Rejected
        ]
    );
    assert!(listed.iter().all(|found| found.title == "Title"));
    assert!(listed.iter().all(|found| found.at == Timestamp(200)));
}

#[test]
fn a_decision_that_fails_leaves_no_entry_and_only_the_newest_are_kept() {
    let store = registered_store();
    let stored = approved(&store, "one");
    let proposal = propose(&store, &stored, "a", "p1");
    assert!(
        store
            .approve(&decision(&stored, Some(&proposal), proposal.revision + 1))
            .is_err()
    );
    assert_eq!(store.list_decisions(PROJECT).unwrap(), Vec::new());
    for _ in 0..55 {
        let idea = store
            .create_instruction(&creation("idea", InstructionStatus::Proposed, "a"))
            .unwrap();
        store.reject(&decision(&idea, None, idea.revision)).unwrap();
    }
    assert_eq!(store.list_decisions(PROJECT).unwrap().len(), 50);
}
