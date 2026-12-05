//! Asks an AI provider to explain the code of one symbol (ADR 0158 step 6, ADR 0187).
//!
//! This is the only adapter that sends source text out of the machine. It sends the text of one
//! symbol and the name of its language, never a path, a project name or other files. A remote
//! provider needs an API key from the key store; a local model is only reached through a loopback
//! address. Redirects are not followed, and no answer text or key is ever put into an error.

mod anthropic;
mod consts;
mod endpoint;
mod http;
mod local;
mod prompt;

use std::sync::Arc;

use codeskimr_application::config::{AiProvider, ExplainAi};
use codeskimr_application::error::CodedError;
use codeskimr_application::ports::{AiAnswer, AiExplainer, AiRequest, AuthError, CredentialStore};
use codeskimr_codes::ErrorCode;
use codeskimr_domain::CredentialId;

pub use consts::ANTHROPIC_CREDENTIAL;
pub use endpoint::loopback_url;

/// The providers, with the store that holds the API key.
#[derive(Debug)]
pub struct AiProviders<S> {
    credentials: Arc<S>,
    anthropic_host: Option<String>,
}

impl<S: CredentialStore> AiProviders<S> {
    /// The providers that read their API key from `credentials`.
    #[must_use]
    pub const fn new(credentials: Arc<S>) -> Self {
        Self {
            credentials,
            anthropic_host: None,
        }
    }

    /// The same providers, with another host for the API of Anthropic (for tests against a stub).
    #[must_use]
    pub fn with_anthropic_host(mut self, host: &str) -> Self {
        self.anthropic_host = Some(host.to_owned());
        self
    }

    /// Asks Anthropic with the key from the store.
    fn ask_anthropic(
        &self,
        settings: &ExplainAi,
        request: &AiRequest<'_>,
    ) -> Result<AiAnswer, CodedError> {
        let id = CredentialId::new(ANTHROPIC_CREDENTIAL)
            .map_err(|_| CodedError::new(ErrorCode::AiProviderNotSetUp))?;
        let host = self.anthropic_host.as_deref();
        self.credentials
            .with_credential(&id, |credential| {
                Ok(anthropic::ask(
                    settings,
                    request,
                    credential.expose_secret(),
                    host,
                ))
            })
            .map_err(missing_key)?
    }
}

/// A key that is not stored is "not set up"; any other trouble keeps its own code.
fn missing_key(error: AuthError) -> CodedError {
    match error {
        AuthError::NotFound => CodedError::new(ErrorCode::AiProviderNotSetUp),
        other => CodedError::from(other),
    }
}

impl<S: CredentialStore> AiExplainer for AiProviders<S> {
    fn explain(
        &self,
        settings: &ExplainAi,
        request: &AiRequest<'_>,
    ) -> Result<AiAnswer, CodedError> {
        match settings.provider {
            AiProvider::None => Err(CodedError::new(ErrorCode::AiProviderNotSetUp)),
            AiProvider::Anthropic => self.ask_anthropic(settings, request),
            AiProvider::Local => local::ask(settings, request),
        }
    }
}
