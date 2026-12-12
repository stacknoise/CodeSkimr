//! `edit_architecture` (ADR 0188) against a project file in memory: a preview writes nothing, a
//! write needs the digest of its preview, the setting of the project decides, and nothing else in
//! the file changes.

#[cfg(test)]
mod common;

use codeskimr_application::instructions::memory::MemoryInstructions;
use codeskimr_codes::{Coded, ErrorCode};
use codeskimr_domain::{ArchitectureWrite, Permission, PermissionSet, Principal};
use codeskimr_mcp::{EditArchitectureArgs, ForbidArg, LayerArg, RulesEditArg, Tools};
use common::{
    ARCHITECTURE_FILE, FakeAnnotations, architecture_service, instruction_service,
    tools_architecture,
};
use serde_json::Value;

#[cfg(test)]
fn world(mode: ArchitectureWrite) -> (Tools, std::sync::Arc<common::MemoryArchitecture>) {
    let (edits, memory) = architecture_service(mode);
    let service = instruction_service(&std::sync::Arc::new(MemoryInstructions::default()));
    (
        tools_architecture(FakeAnnotations::default(), service, edits),
        memory,
    )
}

#[cfg(test)]
fn args(apply: bool, digest: Option<&str>) -> EditArchitectureArgs {
    EditArchitectureArgs {
        project: None,
        layers: None,
        rules: Some(RulesEditArg {
            cycles: true,
            forbid: vec![ForbidArg {
                from: "app.core".to_owned(),
                to: "app.ui".to_owned(),
                reason: Some("core is below ui".to_owned()),
            }],
            public_api: Vec::new(),
        }),
        apply: Some(apply),
        digest: digest.map(str::to_owned),
    }
}

#[cfg(test)]
fn owner() -> Principal {
    Principal::local_owner()
}

#[cfg(test)]
fn code_of(result: Result<Value, codeskimr_mcp::McpError>) -> ErrorCode {
    result.unwrap_err().code()
}

#[test]
fn the_default_setting_refuses_the_tool_and_the_file_stays() {
    let (tools, memory) = world(ArchitectureWrite::Off);
    assert_eq!(
        code_of(tools.edit_architecture(&owner(), &args(false, None))),
        ErrorCode::ArchitectureWriteNotAllowed
    );
    assert_eq!(
        code_of(tools.edit_architecture(&owner(), &args(true, Some("x")))),
        ErrorCode::ArchitectureWriteNotAllowed
    );
    assert_eq!(*memory.file.lock().unwrap(), ARCHITECTURE_FILE);
}

#[test]
fn a_preview_writes_nothing_and_an_apply_writes_exactly_the_preview() {
    let (tools, memory) = world(ArchitectureWrite::Strengthen);
    let preview = tools
        .edit_architecture(&owner(), &args(false, None))
        .unwrap();
    assert_eq!(preview["applied"], false);
    assert_eq!(preview["weakens"], false);
    assert_eq!(*memory.file.lock().unwrap(), ARCHITECTURE_FILE);
    let digest = preview["digest"].as_str().unwrap().to_owned();
    let done = tools
        .edit_architecture(&owner(), &args(true, Some(&digest)))
        .unwrap();
    assert_eq!(done["applied"], true);
    let text = memory.file.lock().unwrap().clone();
    assert!(text.starts_with("# notes of the team\n"));
    assert!(text.contains("[[rules.forbid]]") && text.contains("core is below ui"));
}

#[test]
fn apply_without_the_digest_or_with_a_wrong_one_writes_nothing() {
    let (tools, memory) = world(ArchitectureWrite::Full);
    for given in [None, Some("wrong")] {
        let seen = tools.edit_architecture(&owner(), &args(true, given));
        assert_eq!(code_of(seen), ErrorCode::ArchitecturePreviewMismatch);
    }
    assert_eq!(*memory.file.lock().unwrap(), ARCHITECTURE_FILE);
}

#[test]
fn strengthen_refuses_what_loosens_and_marks_it_in_the_preview() {
    let (tools, memory) = world(ArchitectureWrite::Strengthen);
    let mut loosen = args(false, None);
    loosen.rules.as_mut().unwrap().cycles = false;
    let preview = tools.edit_architecture(&owner(), &loosen).unwrap();
    assert_eq!(preview["weakens"], true);
    let digest = preview["digest"].as_str().unwrap().to_owned();
    loosen.apply = Some(true);
    loosen.digest = Some(digest);
    assert_eq!(
        code_of(tools.edit_architecture(&owner(), &loosen)),
        ErrorCode::ArchitectureWeakeningNotAllowed
    );
    assert_eq!(*memory.file.lock().unwrap(), ARCHITECTURE_FILE);
}

#[test]
fn layers_are_written_and_the_rest_of_the_file_stays() {
    let (tools, memory) = world(ArchitectureWrite::Strengthen);
    let layers = vec![
        LayerArg {
            name: "ui".to_owned(),
            namespaces: vec!["app.ui".to_owned()],
            may_use: Some(vec!["core".to_owned()]),
        },
        LayerArg {
            name: "core".to_owned(),
            namespaces: vec!["app.core".to_owned()],
            may_use: Some(Vec::new()),
        },
    ];
    let edit = EditArchitectureArgs {
        project: None,
        layers: Some(layers),
        rules: None,
        apply: None,
        digest: None,
    };
    let preview = tools.edit_architecture(&owner(), &edit).unwrap();
    assert_eq!(preview["weakens"], false);
    let mut apply = edit.clone();
    apply.apply = Some(true);
    apply.digest = preview["digest"].as_str().map(str::to_owned);
    tools.edit_architecture(&owner(), &apply).unwrap();
    let text = memory.file.lock().unwrap().clone();
    assert!(text.contains("may_use") && text.contains("cycles = \"deny\""));
}

#[test]
fn a_caller_without_the_annotate_right_is_refused() {
    let (tools, _) = world(ArchitectureWrite::Full);
    let reader = Principal::limited(PermissionSet::none().with(Permission::Read));
    let seen = tools.edit_architecture(&reader, &args(false, None));
    assert!(seen.is_err());
}
