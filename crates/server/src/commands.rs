//! The commands the server offers over REST (blueprint 10.1): one route per registered command,
//! generated from the registry, with no logic of its own.

use std::collections::BTreeMap;
use std::sync::Arc;

use codeskimr_application::access;
use codeskimr_application::error::CodedError;
use codeskimr_application::registry::{
    Command, CommandDescriptor, Registry, UiProof, UiProven, require_proof,
};
use codeskimr_codes::ErrorCode;
use codeskimr_domain::{Permission, Principal};
use serde::Serialize;
use serde::de::DeserializeOwned;
use serde_json::Value;

/// Turns a JSON input into a call of one command and its output into JSON.
type Call = dyn Fn(&Principal, Option<UiProven>, Value) -> Result<Value, CodedError> + Send + Sync;

struct Route {
    descriptor: CommandDescriptor,
    ui_proof: UiProof,
    token_required: bool,
    editor_key: bool,
    call: Arc<Call>,
}

/// What a caller learns about a command it may run.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct CommandInfo {
    /// Id of the command, the last segment of its route.
    pub id: &'static str,
    /// Fluent key of the title.
    pub title_key: &'static str,
    /// Fluent key of the description.
    pub description_key: &'static str,
    /// Default shortcut, if any.
    pub shortcut: Option<&'static str>,
    /// Whether the command only reads. Only the others need the installation token.
    pub read_only: bool,
}

/// Whether command `C` is of the kind that an editor key may open (ADR 0261, decision 3): it only
/// reads, needs the right `read` and nothing more: not the token for its own sake, not the proof
/// of the UI. A command that is flagged and is not of this kind is a wiring bug.
fn may_take_editor_key<C: Command>() -> bool {
    C::DESCRIPTOR.read_only
        && C::DESCRIPTOR.permission == Permission::Read
        && !C::TOKEN_REQUIRED
        && C::UI_PROOF == UiProof::Never
}

/// The commands that are reachable over REST. Commands are added by the composition root, which
/// owns the registry; a command that is registered but not exposed here is not reachable.
pub struct CommandApi {
    registry: Arc<Registry>,
    routes: BTreeMap<&'static str, Route>,
}

impl CommandApi {
    /// An API over `registry` without any exposed command.
    #[must_use]
    pub fn new(registry: Arc<Registry>) -> Self {
        Self {
            registry,
            routes: BTreeMap::new(),
        }
    }

    /// Exposes command `C`, whose input and output have a JSON form.
    ///
    /// # Errors
    /// `APP-901` if `C` is not registered or is exposed twice (wiring bugs).
    pub fn expose<C>(&mut self) -> Result<(), CodedError>
    where
        C: Command,
        C::Input: DeserializeOwned,
        C::Output: Serialize,
    {
        let descriptor = C::DESCRIPTOR;
        let wiring_bug = || CodedError::new(ErrorCode::UnexpectedInternalError);
        if self.registry.descriptor(descriptor.id).is_none()
            || self.routes.contains_key(descriptor.id.as_str())
            || (C::EDITOR_KEY && !may_take_editor_key::<C>())
        {
            return Err(wiring_bug());
        }
        let registry = Arc::clone(&self.registry);
        let call = move |principal: &Principal, proof: Option<UiProven>, input: Value| {
            let input = serde_json::from_value(input)
                .map_err(|_| CodedError::new(ErrorCode::RequestInvalid))?;
            let output = registry.execute_proven::<C>(principal, proof, input)?;
            serde_json::to_value(output).map_err(|_| wiring_bug())
        };
        self.routes.insert(
            descriptor.id.as_str(),
            Route {
                descriptor,
                ui_proof: C::UI_PROOF,
                token_required: C::TOKEN_REQUIRED,
                editor_key: C::EDITOR_KEY,
                call: Arc::new(call),
            },
        );
        Ok(())
    }

    /// The exposed commands that `principal` may run, in id order.
    #[must_use]
    pub fn list(&self, principal: &Principal) -> Vec<CommandInfo> {
        self.routes
            .values()
            .map(|route| &route.descriptor)
            .filter(|descriptor| principal.holds(descriptor.permission))
            .map(|descriptor| CommandInfo {
                id: descriptor.id.as_str(),
                title_key: descriptor.title_key,
                description_key: descriptor.description_key,
                shortcut: descriptor.shortcut,
                read_only: descriptor.read_only,
            })
            .collect()
    }

    /// The descriptor of the exposed command `id`.
    #[must_use]
    pub fn descriptor(&self, id: &str) -> Option<&CommandDescriptor> {
        self.routes.get(id).map(|route| &route.descriptor)
    }

    /// Whether the exposed command `id` asks for the installation token although it only reads.
    #[must_use]
    pub fn token_required(&self, id: &str) -> bool {
        self.routes
            .get(id)
            .is_some_and(|route| route.token_required)
    }

    /// Whether a paired editor may call the exposed command `id` with its key (ADR 0261).
    #[must_use]
    pub fn editor_key(&self, id: &str) -> bool {
        self.routes.get(id).is_some_and(|route| route.editor_key)
    }

    /// Whether the exposed command `id` needs, or can use, the proof of the UI.
    #[must_use]
    pub fn ui_proof(&self, id: &str) -> Option<UiProof> {
        self.routes.get(id).map(|route| route.ui_proof)
    }

    /// Runs command `id` for `principal` without the proof of the UI: a command that requires
    /// it is refused. See [`CommandApi::run_with`].
    ///
    /// # Errors
    /// As [`CommandApi::run_with`].
    pub async fn run(
        self: &Arc<Self>,
        principal: Principal,
        id: &str,
        input: Value,
    ) -> Result<Value, CodedError> {
        self.run_with(principal, None, id, input).await
    }

    /// Runs command `id` for `principal`. The proof of the UI, if the command requires it, and
    /// the permission are checked, in this order, before the input is read, so
    /// a caller without it learns nothing about the input either.
    ///
    /// The command runs on a thread of the blocking pool: commands are synchronous and may take
    /// long, and must never hold up the async runtime.
    ///
    /// # Errors
    /// - `API-201` if no such command is exposed.
    /// - `API-402` if the command requires the proof of the UI and the call has none.
    /// - `AUTH-401` if the principal lacks the permission.
    /// - `API-101` if the input does not fit the command.
    /// - `APP-901` if the command panicked, otherwise the code of the command's own failure.
    pub async fn run_with(
        self: &Arc<Self>,
        principal: Principal,
        proof: Option<UiProven>,
        id: &str,
        input: Value,
    ) -> Result<Value, CodedError> {
        let route = self
            .routes
            .get(id)
            .ok_or_else(|| CodedError::new(ErrorCode::CommandNotFound))?;
        require_proof(route.ui_proof, proof)?;
        access::require(&principal, route.descriptor.permission)?;
        let call = Arc::clone(&route.call);
        tokio::task::spawn_blocking(move || call(&principal, proof, input))
            .await
            .map_err(|_| CodedError::new(ErrorCode::UnexpectedInternalError))?
    }
}
