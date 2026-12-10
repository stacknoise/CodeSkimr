//! Tests of the command registry and its central permission check.

use codeskimr_application::error::CodedError;
use codeskimr_application::registry::{
    Command, CommandDescriptor, CommandExt, CommandId, Registry, RegistryError, Request, UiProof,
};
use codeskimr_codes::{Coded, ErrorCode};
use codeskimr_domain::{Permission, PermissionSet, Principal};

struct Double;
struct Shout;
struct Approve;
struct Write;

const fn descriptor(
    id: &'static str,
    read_only: bool,
    permission: Permission,
) -> CommandDescriptor {
    CommandDescriptor {
        id: CommandId::new(id),
        title_key: "title",
        description_key: "description",
        shortcut: None,
        read_only,
        permission,
    }
}

impl Command for Double {
    type Input = u32;
    type Output = u32;
    const DESCRIPTOR: CommandDescriptor = descriptor("b.double", true, Permission::Read);

    fn execute(&self, request: Request<'_, Self>) -> Result<u32, CodedError> {
        Ok(request.input * 2)
    }
}

impl Command for Shout {
    type Input = String;
    type Output = String;
    const DESCRIPTOR: CommandDescriptor = descriptor("a.shout", false, Permission::Scan);

    fn execute(&self, request: Request<'_, Self>) -> Result<String, CodedError> {
        Ok(request.input.to_uppercase())
    }
}

impl Command for Approve {
    type Input = u32;
    type Output = u32;
    const DESCRIPTOR: CommandDescriptor = descriptor("c.approve", false, Permission::Manage);
    const UI_PROOF: UiProof = UiProof::Required;

    fn execute(&self, request: Request<'_, Self>) -> Result<u32, CodedError> {
        Ok(request.input)
    }
}

impl Command for Write {
    type Input = u32;
    type Output = bool;
    const DESCRIPTOR: CommandDescriptor = descriptor("d.write", false, Permission::Annotate);
    const UI_PROOF: UiProof = UiProof::Optional;

    fn execute(&self, request: Request<'_, Self>) -> Result<bool, CodedError> {
        Ok(request.ui_proven)
    }
}

fn reader() -> Principal {
    Principal::limited(PermissionSet::none().with(Permission::Read))
}

#[test]
fn registered_commands_are_listed_in_id_order_and_executable_by_type() {
    let mut registry = Registry::new();
    registry.register(Double).unwrap();
    registry.register(Shout).unwrap();
    let ids: Vec<_> = registry.descriptors().map(|d| d.id.as_str()).collect();
    assert_eq!(ids, ["a.shout", "b.double"]);
    let owner = Principal::local_owner();
    assert_eq!(registry.execute::<Double>(&owner, 4).unwrap(), 8);
    assert_eq!(registry.execute::<Shout>(&owner, "a".into()).unwrap(), "A");
    assert!(
        !registry
            .descriptor(CommandId::new("a.shout"))
            .unwrap()
            .read_only
    );
    assert!(registry.descriptor(CommandId::new("none")).is_none());
}

#[test]
fn duplicate_id_is_rejected_and_changes_nothing() {
    let mut registry = Registry::new();
    registry.register(Double).unwrap();
    assert_eq!(
        registry.register(Double),
        Err(RegistryError::DuplicateId(Double::DESCRIPTOR.id))
    );
    assert_eq!(registry.descriptors().count(), 1);
    let error = registry
        .execute::<Shout>(&Principal::local_owner(), String::new())
        .unwrap_err();
    assert_eq!(error.code(), ErrorCode::UnexpectedInternalError);
}

#[test]
fn a_principal_with_the_declared_permission_may_run_the_command() {
    let mut registry = Registry::new();
    registry.register(Double).unwrap();
    assert_eq!(registry.execute::<Double>(&reader(), 5).unwrap(), 10);
}

#[test]
fn a_principal_without_the_declared_permission_is_denied_before_the_command_runs() {
    let mut registry = Registry::new();
    registry.register(Shout).unwrap();
    let error = registry
        .execute::<Shout>(&reader(), "quiet".into())
        .unwrap_err();
    assert_eq!(error.code(), ErrorCode::PermissionDenied);
    let nobody = Principal::limited(PermissionSet::none());
    let error = registry
        .execute::<Shout>(&nobody, String::new())
        .unwrap_err();
    assert_eq!(error.code(), ErrorCode::PermissionDenied);
}

#[test]
fn run_denies_a_caller_without_the_declared_permission() {
    assert_eq!(
        Shout.run(&Principal::local_owner(), "a".into()).unwrap(),
        "A"
    );
    let error = Shout.run(&reader(), "quiet".into()).unwrap_err();
    assert_eq!(error.code(), ErrorCode::PermissionDenied);
}

#[test]
fn an_unregistered_command_looks_like_a_denial_to_a_caller_without_the_permission() {
    let registry = Registry::new();
    let error = registry
        .execute::<Shout>(&reader(), String::new())
        .unwrap_err();
    assert_eq!(error.code(), ErrorCode::PermissionDenied);
}

#[test]
fn a_denial_looks_the_same_for_every_missing_permission() {
    let mut registry = Registry::new();
    registry.register(Shout).unwrap();
    let nobody = Principal::limited(PermissionSet::none());
    let source_only = Principal::limited(PermissionSet::none().with(Permission::ReadSource));
    let first = registry
        .execute::<Shout>(&nobody, String::new())
        .unwrap_err();
    let second = registry
        .execute::<Shout>(&source_only, String::new())
        .unwrap_err();
    assert_eq!(first.to_string(), second.to_string());
}

struct Mislabelled;

impl Command for Mislabelled {
    type Input = ();
    type Output = ();
    const DESCRIPTOR: CommandDescriptor = descriptor("c.mislabelled", false, Permission::Read);

    fn execute(&self, _request: Request<'_, Self>) -> Result<(), CodedError> {
        Ok(())
    }
}

#[test]
fn a_command_whose_read_only_flag_contradicts_its_permission_is_rejected() {
    let mut registry = Registry::new();
    assert_eq!(
        registry.register(Mislabelled),
        Err(RegistryError::PermissionMismatch(
            Mislabelled::DESCRIPTOR.id
        ))
    );
    assert_eq!(registry.descriptors().count(), 0);
}

#[test]
fn a_command_that_requires_the_proof_of_the_ui_is_refused_without_it_even_for_the_owner() {
    let mut registry = Registry::new();
    registry.register(Approve).unwrap();
    assert_eq!(
        registry.ui_proof(Approve::DESCRIPTOR.id),
        Some(UiProof::Required)
    );
    let owner = Principal::local_owner();
    let error = registry.execute::<Approve>(&owner, 1).unwrap_err();
    assert_eq!(error.code(), ErrorCode::HostOrOriginRejected);
    // `run` is the call of the console and of the tools: it carries no proof either.
    let error = Approve.run(&owner, 1).unwrap_err();
    assert_eq!(error.code(), ErrorCode::HostOrOriginRejected);
}

#[test]
fn the_proof_is_checked_before_the_right_so_a_denied_caller_learns_nothing_more() {
    let mut registry = Registry::new();
    registry.register(Approve).unwrap();
    let error = registry.execute::<Approve>(&reader(), 1).unwrap_err();
    assert_eq!(error.code(), ErrorCode::HostOrOriginRejected);
}

#[test]
fn a_command_with_an_optional_proof_runs_as_a_call_without_it() {
    let mut registry = Registry::new();
    registry.register(Write).unwrap();
    let owner = Principal::local_owner();
    assert!(!registry.execute::<Write>(&owner, 1).unwrap());
}
