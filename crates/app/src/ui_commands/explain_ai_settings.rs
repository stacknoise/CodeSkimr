//! What the user chose for the AI explanation, and the commands of the screen that sets it up
//! (ADR 0187): switch on and off, the provider, the models, the address of the local model and the
//! API key.
//!
//! The choices live in a file of the data folder (`explain-ai.json`) and count over `explain.ai`
//! of the configuration, which stays the default. The project file never reaches either of them.
//! Every command that changes something needs the proof of the UI and the right `explain_ai`
//! (ADR 0153); the status needs the right but no proof (ADR 0190), and it never carries the key.

use std::fs;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use codeskimr_application::access;
use codeskimr_application::config::{AiProvider, ExplainAi};
use codeskimr_application::error::CodedError;
use codeskimr_application::ports::CredentialStore;
use codeskimr_application::registry::{Command, CommandDescriptor, CommandId, Request, UiProof};
use codeskimr_codes::ErrorCode;
use codeskimr_domain::{CredentialId, Permission, Principal};
use codeskimr_explain_ai::{ANTHROPIC_CREDENTIAL, loopback_url};
use secrecy::{ExposeSecret, SecretString};
use serde::{Deserialize, Serialize};

use super::consts::{
    EXPLAIN_AI_CACHE_CLEAR, EXPLAIN_AI_CACHE_CLEAR_DESCRIPTION, EXPLAIN_AI_CACHE_CLEAR_TITLE,
    EXPLAIN_AI_ENDPOINT_MAX_CHARS, EXPLAIN_AI_FILE, EXPLAIN_AI_FILE_MAX_BYTES,
    EXPLAIN_AI_KEY_DELETE, EXPLAIN_AI_KEY_DELETE_DESCRIPTION, EXPLAIN_AI_KEY_DELETE_TITLE,
    EXPLAIN_AI_KEY_MAX_CHARS, EXPLAIN_AI_KEY_SET, EXPLAIN_AI_KEY_SET_DESCRIPTION,
    EXPLAIN_AI_KEY_SET_TITLE, EXPLAIN_AI_KEY_USER, EXPLAIN_AI_MODEL_MAX_CHARS, EXPLAIN_AI_SAVE,
    EXPLAIN_AI_SAVE_DESCRIPTION, EXPLAIN_AI_SAVE_TITLE, EXPLAIN_AI_STATUS,
    EXPLAIN_AI_STATUS_DESCRIPTION, EXPLAIN_AI_STATUS_TITLE, EXPLAIN_AI_TIMEOUT_MAX_SECONDS,
    EXPLAIN_AI_TIMEOUT_MIN_SECONDS, EXPLAIN_AI_TOKENS_MAX, EXPLAIN_AI_TOKENS_MIN,
};
use super::preferences::write_private;
use crate::wiring::Secrets;
use codeskimr_screens::explain_cache::AiCache;

/// The description of a command that changes the setup: it needs the right `explain_ai`.
const fn changing(
    id: &'static str,
    title_key: &'static str,
    description_key: &'static str,
) -> CommandDescriptor {
    CommandDescriptor {
        id: CommandId::new(id),
        title_key,
        description_key,
        shortcut: None,
        read_only: false,
        permission: Permission::ExplainAi,
    }
}

/// What the user chose; the part of `explain.ai` that the screen sets.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct AiChoice {
    /// Whether the source text of one symbol may be sent to the provider.
    pub enabled: bool,
    /// The provider that explains.
    pub provider: AiProvider,
    /// Model name for the API of Anthropic.
    pub anthropic_model: String,
    /// Address of the local model; only a loopback address is taken.
    pub local_endpoint: String,
    /// Model name for the local model.
    pub local_model: String,
    /// Seconds to wait for the answer of the provider. Absent: the configuration counts
    /// (`explain.ai.timeout_seconds`), so a file of an older version stays valid (ADR 0199).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub timeout_seconds: Option<u32>,
    /// Most tokens the answer may have. Absent: the configuration counts
    /// (`explain.ai.max_output_tokens`), so a file of an older version stays valid (ADR 0199).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub max_output_tokens: Option<u32>,
}

impl AiChoice {
    /// The choice that the configuration holds.
    fn of(base: &ExplainAi) -> Self {
        Self {
            enabled: base.enabled,
            provider: base.provider,
            anthropic_model: base.anthropic_model.clone(),
            local_endpoint: base.local_endpoint.clone(),
            local_model: base.local_model.clone(),
            timeout_seconds: Some(base.timeout_seconds),
            max_output_tokens: Some(base.max_output_tokens),
        }
    }

    /// Whether the texts are usable: models and the address are plain texts, and the address of the
    /// local model is a loopback address when that is the chosen provider (the adapter checks it
    /// again whenever it sends).
    fn is_valid(&self) -> bool {
        plain(&self.anthropic_model, EXPLAIN_AI_MODEL_MAX_CHARS)
            && plain(&self.local_model, EXPLAIN_AI_MODEL_MAX_CHARS)
            && plain(&self.local_endpoint, EXPLAIN_AI_ENDPOINT_MAX_CHARS)
            && self.timeout_seconds.is_none_or(|seconds| {
                (EXPLAIN_AI_TIMEOUT_MIN_SECONDS..=EXPLAIN_AI_TIMEOUT_MAX_SECONDS).contains(&seconds)
            })
            && self.max_output_tokens.is_none_or(|tokens| {
                (EXPLAIN_AI_TOKENS_MIN..=EXPLAIN_AI_TOKENS_MAX).contains(&tokens)
            })
            && (self.provider != AiProvider::Local || loopback_url(&self.local_endpoint).is_some())
    }
}

/// Whether `text` is not empty, not longer than `max` and has no control character.
fn plain(text: &str, max: usize) -> bool {
    !text.trim().is_empty() && text.chars().count() <= max && !text.chars().any(char::is_control)
}

/// The file of the choices, over the settings of the configuration.
#[derive(Debug, Clone)]
pub struct AiSettingsFile {
    path: PathBuf,
    base: ExplainAi,
}

impl AiSettingsFile {
    /// The file of the installation whose data folder is `data_dir`, over `base`.
    #[must_use]
    pub fn in_dir(data_dir: &Path, base: ExplainAi) -> Self {
        Self {
            path: data_dir.join(EXPLAIN_AI_FILE),
            base,
        }
    }

    /// The data folder that holds the file.
    fn data_dir(&self) -> &Path {
        self.path.parent().unwrap_or(&self.path)
    }

    /// The settings as they count now: the configuration with the stored choices over it. A file
    /// that is missing, too big, damaged or holds an unusable value counts as none.
    #[must_use]
    pub fn current(&self) -> ExplainAi {
        let mut settings = self.base.clone();
        if let Some(choice) = self.stored() {
            settings.enabled = choice.enabled;
            settings.provider = choice.provider;
            settings.anthropic_model = choice.anthropic_model;
            settings.local_endpoint = choice.local_endpoint;
            settings.local_model = choice.local_model;
            if let Some(seconds) = choice.timeout_seconds {
                settings.timeout_seconds = seconds;
            }
            if let Some(tokens) = choice.max_output_tokens {
                settings.max_output_tokens = tokens;
            }
        }
        settings
    }

    /// The stored choice, if there is a usable one.
    fn stored(&self) -> Option<AiChoice> {
        let meta = fs::metadata(&self.path).ok()?;
        if !meta.is_file() || meta.len() > EXPLAIN_AI_FILE_MAX_BYTES {
            return None;
        }
        let text = fs::read_to_string(&self.path).ok()?;
        serde_json::from_str::<AiChoice>(&text)
            .ok()
            .filter(AiChoice::is_valid)
    }

    /// Replaces the stored choice.
    ///
    /// # Errors
    /// `API-101` for texts that are not usable, `APP-201` if the data folder cannot be written.
    fn write(&self, choice: &AiChoice) -> Result<(), CodedError> {
        if !choice.is_valid() {
            return Err(CodedError::new(ErrorCode::RequestInvalid));
        }
        let text = serde_json::to_string(choice)
            .map_err(|_| CodedError::new(ErrorCode::DataDirUnavailable))?;
        write_private(&self.path, &text)
    }
}

/// The credential of the API key.
fn key_id() -> Result<CredentialId, CodedError> {
    CredentialId::new(ANTHROPIC_CREDENTIAL).map_err(|_| CodedError::new(ErrorCode::RequestInvalid))
}

/// The answer of `explain_ai.status`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct AiStatus {
    /// What counts now.
    #[serde(flatten)]
    pub choice: AiChoice,
    /// Whether an API key is stored. The key itself is never returned.
    pub key_stored: bool,
    /// Whether the AI explanation can be used: it is on, a provider is chosen and, for Anthropic,
    /// a key is stored.
    pub ready: bool,
    /// Most characters of source text that are sent.
    pub max_chars: u32,
    /// Number of kept answers (ADR 0190).
    pub cached_answers: u32,
    /// Number of project files that could not be read; their answers are not in `cached_answers`
    /// and "forget" did not reach them (ADR 0212).
    pub unreachable_projects: u32,
}

/// What the commands of the screen need.
pub struct AiSetup {
    pub(super) file: AiSettingsFile,
    pub(super) secrets: Arc<Secrets>,
    pub(super) cache: Arc<AiCache>,
}

impl AiSetup {
    /// Forgets the kept answers and tells how things stand then.
    pub(super) fn clear_cache(&self, principal: Principal) -> Result<AiStatus, CodedError> {
        access::require(&principal, Permission::ExplainAi)?;
        self.cache.clear()?;
        crate::explain_legacy::forget_old_cache_file(self.file.data_dir())?;
        self.status()
    }

    /// Saves the choices and tells how things stand then.
    pub(super) fn save(
        &self,
        principal: Principal,
        choice: &AiChoice,
    ) -> Result<AiStatus, CodedError> {
        access::require(&principal, Permission::ExplainAi)?;
        self.file.write(choice)?;
        self.status()
    }

    /// Stores the API key and tells how things stand then.
    pub(super) fn set_key(
        &self,
        principal: Principal,
        key: &SecretString,
    ) -> Result<AiStatus, CodedError> {
        access::require(&principal, Permission::ExplainAi)?;
        let key = key.expose_secret();
        if !plain(key, EXPLAIN_AI_KEY_MAX_CHARS) {
            return Err(CodedError::new(ErrorCode::RequestInvalid));
        }
        let credential = codeskimr_secrets::credential(EXPLAIN_AI_KEY_USER, key)?;
        self.secrets.store(&key_id()?, &credential)?;
        self.status()
    }

    /// Removes the API key and tells how things stand then.
    pub(super) fn delete_key(&self, principal: Principal) -> Result<AiStatus, CodedError> {
        access::require(&principal, Permission::ExplainAi)?;
        self.secrets.delete(&key_id()?)?;
        self.status()
    }

    /// How things stand.
    pub(super) fn status(&self) -> Result<AiStatus, CodedError> {
        let current = self.file.current();
        let key_stored = self.secrets.exists(&key_id()?)?;
        let ready = current.enabled
            && match current.provider {
                AiProvider::None => false,
                AiProvider::Anthropic => key_stored,
                AiProvider::Local => true,
            };
        let kept = self.cache.len();
        Ok(AiStatus {
            choice: AiChoice::of(&current),
            key_stored,
            ready,
            max_chars: current.max_chars,
            cached_answers: kept.answers,
            unreachable_projects: kept.unreachable,
        })
    }
}

/// Tells how the AI explanation is set up.
pub struct ExplainAiStatus {
    pub(super) setup: Arc<AiSetup>,
}

impl Command for ExplainAiStatus {
    type Input = ();
    type Output = AiStatus;

    const DESCRIPTOR: CommandDescriptor = CommandDescriptor {
        id: CommandId::new(EXPLAIN_AI_STATUS),
        title_key: EXPLAIN_AI_STATUS_TITLE,
        description_key: EXPLAIN_AI_STATUS_DESCRIPTION,
        shortcut: None,
        // Not read-only: the registry gives a reading command the right `read` and nothing else, and
        // the setup (which provider, whether a key exists) is for the owner only (ADR 0190).
        read_only: false,
        permission: Permission::ExplainAi,
    };

    fn execute(&self, request: Request<'_, Self>) -> Result<AiStatus, CodedError> {
        access::require(request.principal, Permission::ExplainAi)?;
        self.setup.status()
    }
}

/// Saves the choices.
pub struct ExplainAiSave {
    pub(super) setup: Arc<AiSetup>,
}

impl Command for ExplainAiSave {
    type Input = AiChoice;
    type Output = AiStatus;

    const DESCRIPTOR: CommandDescriptor = changing(
        EXPLAIN_AI_SAVE,
        EXPLAIN_AI_SAVE_TITLE,
        EXPLAIN_AI_SAVE_DESCRIPTION,
    );

    const UI_PROOF: UiProof = UiProof::Required;

    fn execute(&self, request: Request<'_, Self>) -> Result<AiStatus, CodedError> {
        self.setup.save(*request.principal, &request.input)
    }
}

/// The input of `explain_ai.key_set`.
#[derive(Deserialize)]
pub struct KeyInput {
    /// The API key. It travels in this request once and goes straight to the key store.
    pub key: SecretString,
}

/// Stores the API key.
pub struct ExplainAiKeySet {
    pub(super) setup: Arc<AiSetup>,
}

impl Command for ExplainAiKeySet {
    type Input = KeyInput;
    type Output = AiStatus;

    const DESCRIPTOR: CommandDescriptor = changing(
        EXPLAIN_AI_KEY_SET,
        EXPLAIN_AI_KEY_SET_TITLE,
        EXPLAIN_AI_KEY_SET_DESCRIPTION,
    );

    const UI_PROOF: UiProof = UiProof::Required;

    /// # Errors
    /// `API-101` for an empty or too long key or one with a control character; `SEC-401`,
    /// `SEC-402` or `SEC-601` from the key store.
    fn execute(&self, request: Request<'_, Self>) -> Result<AiStatus, CodedError> {
        self.setup.set_key(*request.principal, &request.input.key)
    }
}

/// Removes the API key.
pub struct ExplainAiKeyDelete {
    pub(super) setup: Arc<AiSetup>,
}

impl Command for ExplainAiKeyDelete {
    type Input = ();
    type Output = AiStatus;

    const DESCRIPTOR: CommandDescriptor = changing(
        EXPLAIN_AI_KEY_DELETE,
        EXPLAIN_AI_KEY_DELETE_TITLE,
        EXPLAIN_AI_KEY_DELETE_DESCRIPTION,
    );

    const UI_PROOF: UiProof = UiProof::Required;

    fn execute(&self, request: Request<'_, Self>) -> Result<AiStatus, CodedError> {
        self.setup.delete_key(*request.principal)
    }
}

/// Forgets the kept answers.
pub struct ExplainAiCacheClear {
    pub(super) setup: Arc<AiSetup>,
}

impl Command for ExplainAiCacheClear {
    type Input = ();
    type Output = AiStatus;

    const DESCRIPTOR: CommandDescriptor = changing(
        EXPLAIN_AI_CACHE_CLEAR,
        EXPLAIN_AI_CACHE_CLEAR_TITLE,
        EXPLAIN_AI_CACHE_CLEAR_DESCRIPTION,
    );

    const UI_PROOF: UiProof = UiProof::Required;

    fn execute(&self, request: Request<'_, Self>) -> Result<AiStatus, CodedError> {
        self.setup.clear_cache(*request.principal)
    }
}
