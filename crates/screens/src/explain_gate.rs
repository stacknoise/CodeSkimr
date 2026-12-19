//! What the AI explanation and the AI code review (ADR 0257) check before they read a symbol: the
//! right, the switch and the provider.

use codeskimr_application::access;
use codeskimr_application::config::{AiProvider, ExplainAi};
use codeskimr_application::error::CodedError;
use codeskimr_codes::ErrorCode;
use codeskimr_domain::{Permission, Principal};

use crate::consts::{PROVIDER_ANTHROPIC, PROVIDER_LOCAL, PROVIDER_NONE};

/// The settings that count now, after the right, the switch and the provider are checked.
///
/// # Errors
///
/// `PermissionDenied` without the right `explain_ai`, `XPL-401` if the explanation is switched
/// off and `XPL-402` if no provider is set up.
pub fn settings_in_use(
    principal: Principal,
    current: &(dyn Fn() -> ExplainAi + Send + Sync),
) -> Result<ExplainAi, CodedError> {
    access::require(&principal, Permission::ExplainAi)?;
    let settings = current();
    if !settings.enabled {
        return Err(CodedError::new(ErrorCode::AiExplanationSwitchedOff));
    }
    if settings.provider == AiProvider::None {
        return Err(CodedError::new(ErrorCode::AiProviderNotSetUp));
    }
    Ok(settings)
}

/// The word that names the provider in the answer.
#[must_use]
pub const fn provider_label(provider: AiProvider) -> &'static str {
    match provider {
        AiProvider::Anthropic => PROVIDER_ANTHROPIC,
        AiProvider::Local => PROVIDER_LOCAL,
        AiProvider::None => PROVIDER_NONE,
    }
}
