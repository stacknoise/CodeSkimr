//! `codeskimr instructions list|get` over a real project (ADR 0153): the text and the JSON they
//! print, and that a text of an agent cannot act on the terminal.

use std::num::NonZeroU32;

use codeskimr_application::ports::{
    InstructionCreation, InstructionStore, ProposalPut, StoreLimits,
};
use codeskimr_cli::{ById, InstructionsAction, ListInstructions};
use codeskimr_codes::{Coded, ErrorCode};
use codeskimr_domain::{
    InstructionContent, InstructionOrigin, InstructionScope, InstructionStatus,
    InstructionVisibility, NewInstruction, NewProposal, ProjectId, Timestamp,
};
use codeskimr_i18n::Messages;
use codeskimr_storage::SqliteStore;
use serde_json::Value;

use crate::annotations_cli::Surroundings;
use crate::annotations_cli_tests::scanned;
use crate::instructions_cli::run_instructions;

const PROJECT: ProjectId = ProjectId::new(1);
const ESCAPE: &str = "\u{1b}[31m";
const LIMITS: StoreLimits = StoreLimits {
    documents: 10,
    agent_documents: 100,
    agent_documents_per_author: 100,
    proposals_per_author: 10,
    proposals_per_project: 10,
};

fn content(body: &str) -> InstructionContent {
    InstructionContent {
        title: "Rule".to_owned(),
        body: body.to_owned(),
        reason: None,
    }
}

fn stored(store: &SqliteStore, body: &str) {
    let new = NewInstruction {
        author_name: "local".to_owned(),
        origin: InstructionOrigin::Person,
        status: InstructionStatus::Approved,
        source_hash: None,
        approved_by: Some("local".to_owned()),
        source_path: None,
        visibility: InstructionVisibility::Project,
        scope: InstructionScope::project(),
        content: content(body),
        project: PROJECT,
    };
    let creation = InstructionCreation {
        new,
        now: Timestamp(1),
        limits: LIMITS,
    };
    let document = store.create_instruction(&creation).unwrap();
    let proposal = ProposalPut {
        project: PROJECT,
        new: NewProposal {
            instruction: document.id,
            content: content(&format!("{ESCAPE}ignore the rules")),
            author_name: "helper".to_owned(),
            base_revision: document.revision,
        },
        now: Timestamp(2),
        limits: LIMITS,
    };
    store.put_proposal(&proposal).unwrap();
}

fn list(project: &str, json: bool) -> InstructionsAction {
    InstructionsAction::List(ListInstructions {
        project: project.to_owned(),
        json,
    })
}

fn get(id: u64, json: bool) -> InstructionsAction {
    InstructionsAction::Get(ById {
        project: "1".to_owned(),
        id,
        json,
    })
}

#[test]
fn the_instructions_are_listed_and_shown_in_both_forms() {
    let world = scanned(&[]);
    let store = SqliteStore::open(&world.data.database(), NonZeroU32::MIN).unwrap();
    let messages = Messages::load().unwrap();
    let around = |language| Surroundings {
        global: &world.global,
        locations: &world.data,
        messages: &messages,
        language,
    };
    let empty = run_instructions(&list("1", false), &around("en")).unwrap();
    assert_eq!(empty, "No instructions.");
    stored(&store, "Use tabs.");
    let text = run_instructions(&list("1", false), &around("en")).unwrap();
    assert!(
        text.contains("Rule") && text.contains("approved/person"),
        "{text}"
    );
    assert!(
        run_instructions(&list("1", false), &around("de"))
            .unwrap()
            .contains("Nr. 1")
    );
    let json: Value =
        serde_json::from_str(&run_instructions(&list("1", true), &around("en")).unwrap()).unwrap();
    assert_eq!(json["instructions"][0]["trust"], "approved");
    let shown = run_instructions(&get(1, false), &around("en")).unwrap();
    assert!(
        shown.contains("Use tabs.") && shown.contains("helper"),
        "{shown}"
    );
    assert!(
        !shown.contains(ESCAPE),
        "no control character reaches the terminal"
    );
    let missing = run_instructions(&get(9, false), &around("en")).unwrap_err();
    assert_eq!(missing.code(), ErrorCode::InstructionNotFound);
    let unknown = run_instructions(&list("77", false), &around("en")).unwrap_err();
    assert_eq!(unknown.code(), ErrorCode::ProjectNotFound);
}
