//! Tests of the types of the instructions for agents (ADR 0153): scopes, trust and labels.

use std::str::FromStr;

use codeskimr_domain::{
    AgentWrite, Instruction, InstructionContent, InstructionId, InstructionOrigin,
    InstructionScope, InstructionStatus, InstructionVisibility, ModelError, Place, ProjectId,
    ScopeKind, Timestamp, Trust,
};

fn document(status: InstructionStatus, visibility: InstructionVisibility) -> Instruction {
    Instruction {
        id: InstructionId::new(1),
        project: ProjectId::new(1),
        content: InstructionContent {
            title: "Title".to_owned(),
            body: "Body".to_owned(),
            reason: None,
        },
        scope: InstructionScope::project(),
        visibility,
        status,
        origin: InstructionOrigin::Agent,
        author_name: "tester".to_owned(),
        source_path: None,
        source_hash: None,
        approved_by: None,
        approval_recorded: true,
        created: Timestamp(1),
        updated: Timestamp(1),
        revision: 1,
    }
}

#[test]
fn labels_round_trip() {
    for kind in ScopeKind::ALL {
        assert_eq!(ScopeKind::from_str(kind.label()), Ok(*kind));
    }
    for value in AgentWrite::ALL {
        assert_eq!(AgentWrite::from_str(value.label()), Ok(*value));
    }
    for trust in Trust::ALL {
        assert_eq!(Trust::from_str(trust.label()), Ok(*trust));
    }
    assert_eq!(
        AgentWrite::from_str("everything"),
        Err(ModelError::UnknownLabel)
    );
}

#[test]
fn a_project_scope_has_no_name_and_the_others_need_one() {
    assert!(InstructionScope::new(ScopeKind::Project, "").is_ok());
    assert_eq!(
        InstructionScope::new(ScopeKind::Project, "src"),
        Err(ModelError::Inconsistent)
    );
    assert_eq!(
        InstructionScope::new(ScopeKind::Folder, "  "),
        Err(ModelError::Inconsistent)
    );
}

#[test]
fn a_folder_covers_what_lies_below_it_and_not_a_neighbour() {
    let scope = InstructionScope::new(ScopeKind::Folder, "src/core").unwrap();
    let at = |path| Place {
        path: Some(path),
        ..Place::default()
    };
    assert!(scope.covers(&at("src/core")));
    assert!(scope.covers(&at("src/core/a.rs")));
    assert!(!scope.covers(&at("src/core2/a.rs")));
    assert!(!scope.covers(&Place::default()));
}

#[test]
fn a_module_and_a_symbol_cover_their_members() {
    let module = InstructionScope::new(ScopeKind::Module, "app.billing").unwrap();
    let symbol = InstructionScope::new(ScopeKind::Symbol, "app.billing.Invoice").unwrap();
    let place = Place {
        symbol: Some("app.billing.Invoice.total"),
        module: Some("app.billing"),
        path: None,
    };
    assert!(module.covers(&place));
    assert!(symbol.covers(&place));
    let other = Place {
        symbol: Some("app.billing.InvoiceLine"),
        module: Some("app.billingx"),
        path: None,
    };
    assert!(!module.covers(&other));
    assert!(!symbol.covers(&other));
    assert!(InstructionScope::project().covers(&Place::default()));
}

#[test]
fn only_approved_project_text_is_trusted() {
    use InstructionStatus::{Approved, Proposed};
    use InstructionVisibility::{Own, Project};
    assert_eq!(document(Approved, Project).trust(), Trust::Approved);
    assert_eq!(document(Approved, Own).trust(), Trust::UnreviewedOwn);
    assert_eq!(
        document(Proposed, Project).trust(),
        Trust::UnreviewedProposal
    );
    assert_eq!(document(Proposed, Own).trust(), Trust::UnreviewedProposal);
}

#[test]
fn a_text_is_approved_by_a_person_only_with_a_name() {
    let mut found = document(InstructionStatus::Approved, InstructionVisibility::Project);
    assert!(!found.approved_by_person(), "none means not known");
    found.approved_by = Some("local".to_owned());
    assert!(found.approved_by_person());
}

#[test]
fn what_is_known_about_the_approval_never_turns_unknown_into_a_person() {
    use codeskimr_domain::Approval;
    let mut found = document(InstructionStatus::Approved, InstructionVisibility::Project);
    assert_eq!(found.approval(), Approval::NoPerson);
    found.approval_recorded = false;
    assert_eq!(
        found.approval(),
        Approval::Unknown,
        "stored before the field"
    );
    found.approved_by = Some("local".to_owned());
    assert_eq!(found.approval(), Approval::Person);
}
