//! The commands behind the list **Verbundene Editoren** and the button **Editor verbinden** of the
//! settings (ADR 0261, decision 4): `editors.pairing_start`, `editors.list` and `editors.revoke`.
//!
//! All three are commands of the UI only (`UiProof::Required`) and need the right `manage`: the
//! registry refuses them without the proof before it looks at the right, so MCP, the console and a
//! REST call from another program never reach them, and an editor key is no credential for them
//! (the route accepts it only for commands that carry `EDITOR_KEY`, and these do not). They show
//! no key: the list holds numbers, names and times, and the code of a pairing is shown once.

use std::sync::Arc;

use codeskimr_application::error::CodedError;
use codeskimr_application::ports::{
    Clock, EditorKeyId, EditorKeyInfo, EditorKeyStore, PairingStarter,
};
use codeskimr_application::registry::{Command, CommandDescriptor, CommandId, Request, UiProof};
use codeskimr_domain::Permission;
use serde::{Deserialize, Serialize};
use zeroize::Zeroizing;

use crate::consts::{
    EDITORS_LIST, EDITORS_LIST_DESCRIPTION, EDITORS_LIST_TITLE, EDITORS_PAIRING_START,
    EDITORS_PAIRING_START_DESCRIPTION, EDITORS_PAIRING_START_TITLE, EDITORS_REVOKE,
    EDITORS_REVOKE_DESCRIPTION, EDITORS_REVOKE_TITLE, EDITORS_SCHEMA,
};

/// What the three commands work through: the keys of the catalog, the clock and the desk of the
/// pairing that the route of the server shares.
pub struct EditorPorts {
    /// The keys of the catalog.
    pub store: Arc<dyn EditorKeyStore>,
    /// The clock of the revoke.
    pub clock: Arc<dyn Clock>,
    /// The desk that makes the codes.
    pub desk: Arc<dyn PairingStarter>,
}

/// The descriptor of a command of the editors: it asks for `manage`; the proof is set on the type.
const fn descriptor(id: &'static str, keys: (&'static str, &'static str)) -> CommandDescriptor {
    CommandDescriptor {
        id: CommandId::new(id),
        title_key: keys.0,
        description_key: keys.1,
        shortcut: None,
        read_only: false,
        permission: Permission::Manage,
    }
}

/// The answer of `editors.pairing_start`. The code is wiped from memory when the answer is dropped
/// and the `Debug` text does not show it.
#[derive(Serialize)]
pub struct PairingOut {
    /// The version of this answer.
    pub schema: u32,
    /// The code to type in the editor, 8 characters.
    #[serde(serialize_with = "serialize_code")]
    pub code: Zeroizing<String>,
    /// Seconds the code is valid.
    pub expires_in_seconds: i64,
}

fn serialize_code<S: serde::Serializer>(
    code: &Zeroizing<String>,
    serializer: S,
) -> Result<S::Ok, S::Error> {
    serializer.serialize_str(code)
}

impl std::fmt::Debug for PairingOut {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct(stringify!(PairingOut))
            .field("schema", &self.schema)
            .field("expires_in_seconds", &self.expires_in_seconds)
            .finish_non_exhaustive()
    }
}

/// Makes a pairing code and voids the one before.
pub struct EditorsPairingStart {
    /// What the command works through.
    pub ports: Arc<EditorPorts>,
}

impl Command for EditorsPairingStart {
    type Input = ();
    type Output = PairingOut;

    const DESCRIPTOR: CommandDescriptor = descriptor(
        EDITORS_PAIRING_START,
        (
            EDITORS_PAIRING_START_TITLE,
            EDITORS_PAIRING_START_DESCRIPTION,
        ),
    );
    const UI_PROOF: UiProof = UiProof::Required;

    /// # Errors
    /// `EDT-201` during the pause, `EDT-501` if 16 editors are connected, otherwise a failure of
    /// the storage.
    fn execute(&self, _request: Request<'_, Self>) -> Result<PairingOut, CodedError> {
        let started = self.ports.desk.start()?;
        Ok(PairingOut {
            schema: EDITORS_SCHEMA,
            code: started.code,
            expires_in_seconds: started.expires_in_seconds,
        })
    }
}

/// One connected editor in the list.
#[derive(Debug, Serialize)]
pub struct EditorOut {
    /// The number that `editors.revoke` takes.
    pub id: u64,
    /// The name the editor gave itself.
    pub name: String,
    /// `vscode` or `visualstudio`.
    pub kind: &'static str,
    /// The computer the editor runs on.
    pub host: String,
    /// When it was paired, in seconds since 1970.
    pub created: i64,
    /// When it was used last, to the minute; `null` if never.
    pub last_used: Option<i64>,
}

impl From<EditorKeyInfo> for EditorOut {
    fn from(info: EditorKeyInfo) -> Self {
        Self {
            id: info.id.0,
            name: info.name,
            kind: info.kind.label(),
            host: info.host,
            created: info.created.0,
            last_used: info.last_used.map(|time| time.0),
        }
    }
}

/// The answer of `editors.list`.
#[derive(Debug, Serialize)]
pub struct EditorsOut {
    /// The version of this answer.
    pub schema: u32,
    /// The connected editors, oldest first.
    pub editors: Vec<EditorOut>,
}

/// Lists the connected editors.
pub struct EditorsList {
    /// What the command works through.
    pub ports: Arc<EditorPorts>,
}

impl Command for EditorsList {
    type Input = ();
    type Output = EditorsOut;

    const DESCRIPTOR: CommandDescriptor =
        descriptor(EDITORS_LIST, (EDITORS_LIST_TITLE, EDITORS_LIST_DESCRIPTION));
    const UI_PROOF: UiProof = UiProof::Required;

    /// # Errors
    /// A failure of the storage.
    fn execute(&self, _request: Request<'_, Self>) -> Result<EditorsOut, CodedError> {
        editors_of(&self.ports)
    }
}

/// The connected editors, oldest first.
fn editors_of(ports: &EditorPorts) -> Result<EditorsOut, CodedError> {
    Ok(EditorsOut {
        schema: EDITORS_SCHEMA,
        editors: ports
            .store
            .list()?
            .into_iter()
            .map(EditorOut::from)
            .collect(),
    })
}

/// The input of `editors.revoke`.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RevokeInput {
    /// The number of the editor, from the list.
    pub id: u64,
}

/// Takes the key of an editor back.
pub struct EditorsRevoke {
    /// What the command works through.
    pub ports: Arc<EditorPorts>,
}

impl Command for EditorsRevoke {
    type Input = RevokeInput;
    type Output = EditorsOut;

    const DESCRIPTOR: CommandDescriptor = descriptor(
        EDITORS_REVOKE,
        (EDITORS_REVOKE_TITLE, EDITORS_REVOKE_DESCRIPTION),
    );
    const UI_PROOF: UiProof = UiProof::Required;

    /// Revokes the key and answers with the list as it is then.
    ///
    /// # Errors
    /// `EDT-202` if no connected editor has this number, otherwise a failure of the storage.
    fn execute(&self, request: Request<'_, Self>) -> Result<EditorsOut, CodedError> {
        let ports = &self.ports;
        ports
            .store
            .revoke(EditorKeyId(request.input.id), ports.clock.now())?;
        editors_of(ports)
    }
}
