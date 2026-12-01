//! The command registry (blueprint section 10.1): every user-facing action is registered once and
//! feeds the quick search, keyboard shortcuts, CLI, REST and MCP.
//!
//! The registry stores the descriptor of each command, which the generators read, and the typed
//! handler, which the driving adapters fetch by command type. Turning wire formats into `Input`
//! and `Output` is the job of each adapter.
//!
//! Handlers are not handed out. Every call goes through [`Registry::execute`], which checks the
//! permission the command declares before it runs, so no surface can skip the check.

mod command;
mod error;

pub use command::{
    Command, CommandDescriptor, CommandExt, CommandId, Request, UiProof, UiProven, require_proof,
};
pub use error::RegistryError;

use std::any::Any;
use std::collections::BTreeMap;
use std::sync::Arc;

use codeskimr_codes::ErrorCode;
use codeskimr_domain::{Permission, Principal};

use crate::access;
use crate::error::CodedError;

struct Entry {
    descriptor: CommandDescriptor,
    ui_proof: UiProof,
    handler: Arc<dyn Any + Send + Sync>,
}

/// Holds all commands, ordered by id.
#[derive(Default)]
pub struct Registry {
    entries: BTreeMap<CommandId, Entry>,
}

impl Registry {
    /// Creates an empty registry.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Registers a command under the id of its descriptor.
    ///
    /// # Errors
    /// `RegistryError::DuplicateId` if the id is taken, `RegistryError::PermissionMismatch` if
    /// `read_only` and the declared permission contradict each other; nothing changes then.
    pub fn register<C: Command>(&mut self, command: C) -> Result<(), RegistryError> {
        let descriptor = C::DESCRIPTOR;
        let reads = matches!(
            descriptor.permission,
            Permission::Read | Permission::ReadSource
        );
        if descriptor.read_only != reads {
            return Err(RegistryError::PermissionMismatch(descriptor.id));
        }
        if self.entries.contains_key(&descriptor.id) {
            return Err(RegistryError::DuplicateId(descriptor.id));
        }
        let handler: Arc<dyn Any + Send + Sync> = Arc::new(command);
        self.entries.insert(
            descriptor.id,
            Entry {
                descriptor,
                ui_proof: C::UI_PROOF,
                handler,
            },
        );
        Ok(())
    }

    /// All descriptors in id order, for generating menus, CLI, REST and MCP.
    pub fn descriptors(&self) -> impl Iterator<Item = &CommandDescriptor> {
        self.entries.values().map(|entry| &entry.descriptor)
    }

    /// The descriptor registered under `id`.
    #[must_use]
    pub fn descriptor(&self, id: CommandId) -> Option<&CommandDescriptor> {
        self.entries.get(&id).map(|entry| &entry.descriptor)
    }

    /// Whether the command registered under `id` needs the proof of the UI.
    #[must_use]
    pub fn ui_proof(&self, id: CommandId) -> Option<UiProof> {
        self.entries.get(&id).map(|entry| entry.ui_proof)
    }

    /// Runs command `C` for `principal`, after checking the permission it declares. The call has
    /// no proof of the UI: a command that requires it is refused. The console and the MCP server
    /// run commands only this way.
    ///
    /// # Errors
    /// `API-402` for a command that requires the proof of the UI, `AUTH-401` if the principal
    /// lacks the permission, `APP-901` if `C` is not registered (a wiring bug), otherwise the code
    /// of the command's own failure.
    pub fn execute<C: Command>(
        &self,
        principal: &Principal,
        input: C::Input,
    ) -> Result<C::Output, CodedError> {
        self.execute_proven::<C>(principal, None, input)
    }

    /// Like [`Registry::execute`], for the caller that has the proof of the UI (ADR 0153): only the
    /// REST route of the server. The proof is checked before the permission.
    ///
    /// # Errors
    /// As [`Registry::execute`].
    pub fn execute_proven<C: Command>(
        &self,
        principal: &Principal,
        proof: Option<UiProven>,
        input: C::Input,
    ) -> Result<C::Output, CodedError> {
        // The proof comes first, then the permission, so that a caller without them cannot tell a
        // registered command from an unregistered one.
        require_proof(C::UI_PROOF, proof)?;
        access::require(principal, C::DESCRIPTOR.permission)?;
        let command = self
            .entries
            .get(&C::DESCRIPTOR.id)
            .and_then(|entry| entry.handler.downcast_ref::<C>())
            .ok_or_else(|| CodedError::new(ErrorCode::UnexpectedInternalError))?;
        command.execute(Request::new(principal, proof, input))
    }
}
