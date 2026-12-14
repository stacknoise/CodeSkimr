//! The commands of the sign-in with the device flow: start it, see where it stands, stop it
//! (ADR 0124, gap C of ADR 0092).
//!
//! The page asks for the code and shows it; the user approves it at the platform; the app polls
//! the platform itself and stores the token in the keystore. No answer carries a token.

use codeskimr_shared::HTTPS_PREFIX;
use std::sync::Arc;

use codeskimr_application::access;
use codeskimr_application::error::CodedError;
use codeskimr_application::registry::{Command, CommandDescriptor, CommandId, Request};
use codeskimr_domain::Permission;
use codeskimr_secrets::Provider;
use serde::Deserialize;

use super::consts::{
    CREDENTIALS_LOGIN_CANCEL, CREDENTIALS_LOGIN_CANCEL_DESCRIPTION, CREDENTIALS_LOGIN_CANCEL_TITLE,
    CREDENTIALS_LOGIN_LIST, CREDENTIALS_LOGIN_LIST_DESCRIPTION, CREDENTIALS_LOGIN_LIST_TITLE,
    CREDENTIALS_LOGIN_START, CREDENTIALS_LOGIN_START_DESCRIPTION, CREDENTIALS_LOGIN_START_TITLE,
};
use super::credentials::{CredentialDone, DeleteInput, invalid, usable};
use crate::login_jobs::{LoginJobs, LoginRequest, LoginRow};
use crate::wiring::Secrets;

/// The platforms of the sign-in.
#[derive(Debug, Clone, Copy, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum LoginProvider {
    /// GitHub or GitHub Enterprise Server.
    GitHub,
    /// GitLab or a self-managed GitLab.
    GitLab,
}

impl From<LoginProvider> for Provider {
    fn from(provider: LoginProvider) -> Self {
        match provider {
            LoginProvider::GitHub => Self::GitHub,
            LoginProvider::GitLab => Self::GitLab,
        }
    }
}

/// The input of `credentials.login_start`.
#[derive(Debug, Clone, Deserialize)]
pub struct LoginStartInput {
    /// Name to store the credential under.
    pub id: String,
    /// The platform.
    pub provider: LoginProvider,
    /// The application id of the OAuth app; it is public.
    pub client_id: String,
    /// The address of a self-managed installation; empty or left out for the public platform.
    pub host: Option<String>,
}

/// The request of an input: a usable name, a client id and, if given, an HTTPS host.
fn request_of(input: &LoginStartInput) -> Result<LoginRequest, CodedError> {
    let id = usable(&input.id)?;
    let client_id = input.client_id.trim();
    let host = input
        .host
        .as_deref()
        .map(str::trim)
        .filter(|host| !host.is_empty());
    if client_id.is_empty() || host.is_some_and(|host| !host.starts_with(HTTPS_PREFIX)) {
        return Err(invalid());
    }
    let provider = Provider::from(input.provider);
    let flow = provider.flow(client_id, host).map_err(|_| invalid())?;
    Ok(LoginRequest {
        id,
        provider,
        client_id: client_id.to_owned(),
        host: host.map(str::to_owned),
        flow,
    })
}

/// Starts a sign-in and answers with its code once the platform has given it.
pub struct StartLogin {
    pub(super) secrets: Arc<Secrets>,
    pub(super) logins: Arc<LoginJobs>,
}

impl Command for StartLogin {
    type Input = LoginStartInput;
    type Output = LoginRow;

    const DESCRIPTOR: CommandDescriptor = CommandDescriptor {
        id: CommandId::new(CREDENTIALS_LOGIN_START),
        title_key: CREDENTIALS_LOGIN_START_TITLE,
        description_key: CREDENTIALS_LOGIN_START_DESCRIPTION,
        shortcut: None,
        read_only: false,
        permission: Permission::RegisterProject,
    };

    /// # Errors
    /// `API-101` for the name of the installation token, an invalid name, an empty client id, a
    /// host that is not an HTTPS address, a name that already has a sign-in waiting or too many
    /// waiting sign-ins; `NET-601` if the platform gives no code.
    fn execute(&self, request: Request<'_, Self>) -> Result<LoginRow, CodedError> {
        access::require(request.principal, Permission::RegisterProject)?;
        self.logins
            .start(&self.secrets, request_of(&request.input)?)
    }
}

/// Lists the sign-ins of this process: the waiting ones and the ones that just ended.
pub struct ListLogins {
    pub(super) logins: Arc<LoginJobs>,
}

impl Command for ListLogins {
    type Input = ();
    type Output = Vec<LoginRow>;

    const DESCRIPTOR: CommandDescriptor = CommandDescriptor {
        id: CommandId::new(CREDENTIALS_LOGIN_LIST),
        title_key: CREDENTIALS_LOGIN_LIST_TITLE,
        description_key: CREDENTIALS_LOGIN_LIST_DESCRIPTION,
        shortcut: None,
        read_only: true,
        permission: Permission::ReadSource,
    };

    fn execute(&self, request: Request<'_, Self>) -> Result<Vec<LoginRow>, CodedError> {
        access::require(request.principal, Permission::ReadSource)?;
        Ok(self.logins.rows())
    }
}

/// Stops a waiting sign-in, or removes an ended one from the list.
pub struct CancelLogin {
    pub(super) logins: Arc<LoginJobs>,
}

impl Command for CancelLogin {
    type Input = DeleteInput;
    type Output = CredentialDone;

    const DESCRIPTOR: CommandDescriptor = CommandDescriptor {
        id: CommandId::new(CREDENTIALS_LOGIN_CANCEL),
        title_key: CREDENTIALS_LOGIN_CANCEL_TITLE,
        description_key: CREDENTIALS_LOGIN_CANCEL_DESCRIPTION,
        shortcut: None,
        read_only: false,
        permission: Permission::RegisterProject,
    };

    /// # Errors
    /// `API-101` for an invalid name.
    fn execute(&self, request: Request<'_, Self>) -> Result<CredentialDone, CodedError> {
        access::require(request.principal, Permission::RegisterProject)?;
        let id = usable(&request.input.id)?;
        self.logins.cancel(id.as_str());
        Ok(CredentialDone { id: id.to_string() })
    }
}
