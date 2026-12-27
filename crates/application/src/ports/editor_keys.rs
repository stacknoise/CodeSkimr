//! The keys of the paired editors and the state of the pairing (ADR 0261; adapter:
//! `codeskimr_storage`, the catalog).
//!
//! A key is a secret that only the editor holds. The catalog keeps nothing but its BLAKE3 digest,
//! so a copy of the catalog opens nothing. The digests are 32 bytes; this port never sees a key.

use codeskimr_domain::Timestamp;

use crate::consts::{EDITOR_KEY_DIGEST_LEN, EDITOR_KIND_VISUAL_STUDIO, EDITOR_KIND_VSCODE};
use crate::error::CodedError;

/// The BLAKE3 digest of an editor key.
pub type EditorKeyDigest = [u8; EDITOR_KEY_DIGEST_LEN];

/// The number of a paired editor, the same one the list shows and `editors.revoke` takes.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct EditorKeyId(pub u64);

/// Which editor a key was given to.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum EditorKind {
    /// Visual Studio Code.
    VsCode,
    /// Visual Studio.
    VisualStudio,
}

impl EditorKind {
    /// The label of the pairing request and of the catalog.
    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::VsCode => EDITOR_KIND_VSCODE,
            Self::VisualStudio => EDITOR_KIND_VISUAL_STUDIO,
        }
    }

    /// The kind a label names; only the fixed list is known.
    #[must_use]
    pub fn from_label(label: &str) -> Option<Self> {
        [Self::VsCode, Self::VisualStudio]
            .into_iter()
            .find(|kind| kind.label() == label)
    }
}

/// A key that is to be stored: its digest and what the list shows about the editor.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NewEditorKey {
    /// The digest of the key; the key itself is never stored.
    pub digest: EditorKeyDigest,
    /// The name the editor gave itself, 1 to 64 printable characters.
    pub name: String,
    /// Which editor it is.
    pub kind: EditorKind,
    /// The computer the editor runs on, as the editor says.
    pub host: String,
    /// When the key was made, in seconds.
    pub created: Timestamp,
}

/// A key that is valid now: the digest to compare a request with, and the number to name it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LiveEditorKey {
    /// The number of the key.
    pub id: EditorKeyId,
    /// The digest of the key.
    pub digest: EditorKeyDigest,
}

/// A paired editor as the list shows it. It holds no digest.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EditorKeyInfo {
    /// The number of the key.
    pub id: EditorKeyId,
    /// The name the editor gave itself.
    pub name: String,
    /// Which editor it is.
    pub kind: EditorKind,
    /// The computer the editor runs on.
    pub host: String,
    /// When the key was made.
    pub created: Timestamp,
    /// When the key was used last, to the minute; `None` if it was never used.
    pub last_used: Option<Timestamp>,
}

/// What the pairing route remembers about wrong codes, so that a restart does not end a pause.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PairingState {
    /// Wrong codes since `window_start`.
    pub wrong_tries: u32,
    /// When the first wrong code of the running window came, in seconds.
    pub window_start: Timestamp,
    /// The pairing answers nothing but a pause notice until this time, in seconds.
    pub paused_until: Timestamp,
}

impl PairingState {
    /// The state of an installation that never saw a wrong code.
    #[must_use]
    pub const fn quiet() -> Self {
        Self {
            wrong_tries: 0,
            window_start: Timestamp(0),
            paused_until: Timestamp(0),
        }
    }
}

/// The keys of the editors and the state of the pairing, kept in the catalog.
pub trait EditorKeyStore: Send + Sync {
    /// Stores a key, unless `max_live` keys are valid already. The count and the write are one
    /// step, so two pairings at once cannot go over the limit.
    ///
    /// # Errors
    /// `EDT-501` if `max_live` keys are valid, otherwise a failure of the storage.
    fn add(&self, key: &NewEditorKey, max_live: u32) -> Result<EditorKeyId, CodedError>;

    /// The digests of all keys that are valid now, read from the catalog every time: a key that
    /// was revoked is gone with the next request.
    ///
    /// # Errors
    /// A failure of the storage.
    fn live_keys(&self) -> Result<Vec<LiveEditorKey>, CodedError>;

    /// Notes that key `id` was used at `now`, unless it was noted less than `min_gap_seconds`
    /// ago, so a busy editor causes at most one write a minute.
    ///
    /// # Errors
    /// A failure of the storage.
    fn touch(
        &self,
        id: EditorKeyId,
        now: Timestamp,
        min_gap_seconds: i64,
    ) -> Result<(), CodedError>;

    /// The editors that are paired now, oldest first.
    ///
    /// # Errors
    /// A failure of the storage.
    fn list(&self) -> Result<Vec<EditorKeyInfo>, CodedError>;

    /// Revokes key `id` at `now`. Revoking is final.
    ///
    /// # Errors
    /// `EDT-202` if no valid key has this number, otherwise a failure of the storage.
    fn revoke(&self, id: EditorKeyId, now: Timestamp) -> Result<(), CodedError>;

    /// What the pairing remembers about wrong codes.
    ///
    /// # Errors
    /// A failure of the storage.
    fn pairing_state(&self) -> Result<PairingState, CodedError>;

    /// Remembers the state of the pairing.
    ///
    /// # Errors
    /// A failure of the storage.
    fn save_pairing_state(&self, state: &PairingState) -> Result<(), CodedError>;
}

/// A pairing code that was just made, and how long it is valid. The code is wiped from memory
/// when this is dropped, and the `Debug` text does not show it.
#[derive(Clone, PartialEq, Eq)]
pub struct StartedPairing {
    /// The code to type in the editor.
    pub code: zeroize::Zeroizing<String>,
    /// Seconds the code is valid.
    pub expires_in_seconds: i64,
}

impl std::fmt::Debug for StartedPairing {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct(stringify!(StartedPairing))
            .field("expires_in_seconds", &self.expires_in_seconds)
            .finish_non_exhaustive()
    }
}

/// The desk that makes pairing codes (adapter: `codeskimr_server`).
pub trait PairingStarter: Send + Sync {
    /// Makes a pairing code and voids the one before.
    ///
    /// # Errors
    /// `EDT-201` during the pause, `EDT-501` if too many editors are connected, otherwise a
    /// failure of the storage.
    fn start(&self) -> Result<StartedPairing, CodedError>;
}
