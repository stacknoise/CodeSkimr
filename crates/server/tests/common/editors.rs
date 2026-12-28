//! Doubles for the tests of editor keys: a catalog in memory that counts what is asked of it, a
//! clock that moves when told, and commands that carry (or must not carry) the editor key flag.

use std::sync::atomic::{AtomicBool, AtomicI64, AtomicUsize, Ordering};
use std::sync::{Arc, Mutex, PoisonError};

use codeskimr_application::error::CodedError;
use codeskimr_application::events::EventBus;
use codeskimr_application::ports::{
    Clock, EditorKeyId, EditorKeyInfo, EditorKeyStore, LiveEditorKey, NewEditorKey, PairingState,
};
use codeskimr_application::registry::{
    Command, CommandDescriptor, CommandId, Registry, Request, UiProof,
};
use codeskimr_codes::ErrorCode;
use codeskimr_domain::{Permission, Timestamp};
use codeskimr_server::{CommandApi, EditorKeys, InstallationToken, PairingDesk, Server};

use super::{Reply, Running, TOKEN, owner, ui_options};

/// The start of the clock: a day in 2026.
pub const START: i64 = 1_800_000_000;

/// A clock that moves only when a test says so.
#[derive(Default)]
pub struct TestClock(AtomicI64);

impl TestClock {
    pub fn new() -> Arc<Self> {
        let clock = Arc::new(Self::default());
        clock.0.store(START, Ordering::SeqCst);
        clock
    }

    pub fn advance(&self, seconds: i64) {
        self.0.fetch_add(seconds, Ordering::SeqCst);
    }
}

impl Clock for TestClock {
    fn now(&self) -> Timestamp {
        Timestamp(self.0.load(Ordering::SeqCst))
    }
}

struct Row {
    id: u64,
    key: NewEditorKey,
    last_used: Option<i64>,
    revoked: bool,
}

/// The catalog of the editor keys, in memory. It remembers every digest it was given, so a test
/// can look at what a catalog would hold.
#[derive(Default)]
pub struct MemoryKeys {
    rows: Mutex<Vec<Row>>,
    pairing: Mutex<Option<PairingState>>,
    pub touches: AtomicUsize,
    pub saves: AtomicUsize,
    /// While set, `add` fails like a storage that cannot be written.
    pub fail_add: AtomicBool,
    /// While set, `save_pairing_state` waits at it before it returns, so a test can look at what
    /// else works while a slow write of the catalog is going on.
    pub save_gate: Mutex<Option<Arc<std::sync::Barrier>>>,
}

impl MemoryKeys {
    pub fn new() -> Arc<Self> {
        Arc::default()
    }

    fn rows(&self) -> std::sync::MutexGuard<'_, Vec<Row>> {
        self.rows.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// Every byte the catalog holds about keys: digests and texts. A key must not be in it.
    pub fn everything(&self) -> String {
        let rows = self.rows();
        rows.iter()
            .map(|row| format!("{:?} {} {}", row.key.digest, row.key.name, row.key.host))
            .collect::<Vec<_>>()
            .join("\n")
    }

    pub fn last_used(&self, id: u64) -> Option<i64> {
        self.rows().iter().find(|row| row.id == id)?.last_used
    }
}

impl EditorKeyStore for MemoryKeys {
    fn add(&self, key: &NewEditorKey, max_live: u32) -> Result<EditorKeyId, CodedError> {
        if self.fail_add.load(Ordering::SeqCst) {
            return Err(CodedError::new(ErrorCode::UnexpectedInternalError));
        }
        let mut rows = self.rows();
        let live = rows.iter().filter(|row| !row.revoked).count();
        if live >= max_live as usize {
            return Err(CodedError::new(ErrorCode::TooManyEditorKeys));
        }
        let id = rows.len() as u64 + 1;
        rows.push(Row {
            id,
            key: key.clone(),
            last_used: None,
            revoked: false,
        });
        Ok(EditorKeyId(id))
    }

    fn live_keys(&self) -> Result<Vec<LiveEditorKey>, CodedError> {
        Ok(self
            .rows()
            .iter()
            .filter(|row| !row.revoked)
            .map(|row| LiveEditorKey {
                id: EditorKeyId(row.id),
                digest: row.key.digest,
            })
            .collect())
    }

    fn touch(&self, id: EditorKeyId, now: Timestamp, min_gap: i64) -> Result<(), CodedError> {
        self.touches.fetch_add(1, Ordering::SeqCst);
        let mut rows = self.rows();
        if let Some(row) = rows.iter_mut().find(|row| row.id == id.0 && !row.revoked)
            && row.last_used.is_none_or(|last| last <= now.0 - min_gap)
        {
            row.last_used = Some(now.0);
        }
        Ok(())
    }

    fn list(&self) -> Result<Vec<EditorKeyInfo>, CodedError> {
        Ok(self
            .rows()
            .iter()
            .filter(|row| !row.revoked)
            .map(|row| EditorKeyInfo {
                id: EditorKeyId(row.id),
                name: row.key.name.clone(),
                kind: row.key.kind,
                host: row.key.host.clone(),
                created: row.key.created,
                last_used: row.last_used.map(Timestamp),
            })
            .collect())
    }

    fn revoke(&self, id: EditorKeyId, _now: Timestamp) -> Result<(), CodedError> {
        let mut rows = self.rows();
        match rows.iter_mut().find(|row| row.id == id.0 && !row.revoked) {
            Some(row) => {
                row.revoked = true;
                Ok(())
            }
            None => Err(CodedError::new(ErrorCode::EditorNotFound)),
        }
    }

    fn pairing_state(&self) -> Result<PairingState, CodedError> {
        Ok(self
            .pairing
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .unwrap_or_else(PairingState::quiet))
    }

    fn save_pairing_state(&self, state: &PairingState) -> Result<(), CodedError> {
        self.saves.fetch_add(1, Ordering::SeqCst);
        let gate = self
            .save_gate
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .clone();
        if let Some(gate) = gate {
            gate.wait();
        }
        *self.pairing.lock().unwrap_or_else(PoisonError::into_inner) = Some(*state);
        Ok(())
    }
}

const fn descriptor(id: &'static str, permission: Permission) -> CommandDescriptor {
    CommandDescriptor {
        id: CommandId::new(id),
        description_key: "text",
        title_key: "text",
        read_only: matches!(permission, Permission::Read | Permission::ReadSource),
        shortcut: None,
        permission,
    }
}

/// A read command that an editor may call.
pub struct EditorRead;

impl Command for EditorRead {
    type Input = ();
    type Output = String;
    const DESCRIPTOR: CommandDescriptor = descriptor("test.editor_read", Permission::Read);
    const EDITOR_KEY: bool = true;

    fn execute(&self, _: Request<'_, Self>) -> Result<String, CodedError> {
        Ok("structure".to_owned())
    }
}

/// A second read command that an editor may call.
pub struct EditorOther;

impl Command for EditorOther {
    type Input = String;
    type Output = String;
    const DESCRIPTOR: CommandDescriptor = descriptor("test.editor_other", Permission::Read);
    const EDITOR_KEY: bool = true;

    fn execute(&self, request: Request<'_, Self>) -> Result<String, CodedError> {
        Ok(request.input)
    }
}

/// A read command without the flag.
pub struct PlainRead;

impl Command for PlainRead {
    type Input = ();
    type Output = String;
    const DESCRIPTOR: CommandDescriptor = descriptor("test.plain_read", Permission::Read);

    fn execute(&self, _: Request<'_, Self>) -> Result<String, CodedError> {
        Ok("plain".to_owned())
    }
}

/// A command that hands out source text.
pub struct SourceRead;

impl Command for SourceRead {
    type Input = ();
    type Output = String;
    const DESCRIPTOR: CommandDescriptor = descriptor("test.source", Permission::ReadSource);

    fn execute(&self, _: Request<'_, Self>) -> Result<String, CodedError> {
        Ok("fn main() {}".to_owned())
    }
}

/// A command that changes something and counts its runs.
pub struct Change(pub Arc<AtomicUsize>);

impl Command for Change {
    type Input = ();
    type Output = usize;
    const DESCRIPTOR: CommandDescriptor = descriptor("test.change", Permission::Scan);

    fn execute(&self, _: Request<'_, Self>) -> Result<usize, CodedError> {
        Ok(self.0.fetch_add(1, Ordering::SeqCst) + 1)
    }
}

/// Stands in for `editors.list`: a command of the UI only, with the right `manage`.
pub struct EditorsList;

impl Command for EditorsList {
    type Input = ();
    type Output = String;
    const DESCRIPTOR: CommandDescriptor = descriptor("editors.list", Permission::Manage);
    const UI_PROOF: UiProof = UiProof::Required;

    fn execute(&self, _: Request<'_, Self>) -> Result<String, CodedError> {
        Ok("the list".to_owned())
    }
}

/// A flagged command that also changes something: `expose` must refuse it.
pub struct FlaggedWrite;

impl Command for FlaggedWrite {
    type Input = ();
    type Output = ();
    const DESCRIPTOR: CommandDescriptor = descriptor("test.flagged_write", Permission::Scan);
    const EDITOR_KEY: bool = true;

    fn execute(&self, _: Request<'_, Self>) -> Result<(), CodedError> {
        Ok(())
    }
}

/// A flagged command that hands out source text: `expose` must refuse it.
pub struct FlaggedSource;

impl Command for FlaggedSource {
    type Input = ();
    type Output = ();
    const DESCRIPTOR: CommandDescriptor = descriptor("test.flagged_source", Permission::ReadSource);
    const EDITOR_KEY: bool = true;

    fn execute(&self, _: Request<'_, Self>) -> Result<(), CodedError> {
        Ok(())
    }
}

/// A flagged command that needs the proof of the UI: `expose` must refuse it.
pub struct FlaggedProof;

impl Command for FlaggedProof {
    type Input = ();
    type Output = ();
    const DESCRIPTOR: CommandDescriptor = descriptor("test.flagged_proof", Permission::Read);
    const UI_PROOF: UiProof = UiProof::Required;
    const EDITOR_KEY: bool = true;

    fn execute(&self, _: Request<'_, Self>) -> Result<(), CodedError> {
        Ok(())
    }
}

/// A flagged command that asks for the token for its own sake: `expose` must refuse it.
pub struct FlaggedToken;

impl Command for FlaggedToken {
    type Input = ();
    type Output = ();
    const DESCRIPTOR: CommandDescriptor = descriptor("test.flagged_token", Permission::Read);
    const TOKEN_REQUIRED: bool = true;
    const EDITOR_KEY: bool = true;

    fn execute(&self, _: Request<'_, Self>) -> Result<(), CodedError> {
        Ok(())
    }
}

/// The registry and the exposed commands of the editor tests.
pub fn editor_api(changes: &Arc<AtomicUsize>) -> CommandApi {
    let mut registry = Registry::new();
    registry.register(EditorRead).unwrap();
    registry.register(EditorOther).unwrap();
    registry.register(PlainRead).unwrap();
    registry.register(SourceRead).unwrap();
    registry.register(Change(Arc::clone(changes))).unwrap();
    registry.register(EditorsList).unwrap();
    registry.register(FlaggedWrite).unwrap();
    registry.register(FlaggedSource).unwrap();
    registry.register(FlaggedProof).unwrap();
    registry.register(FlaggedToken).unwrap();
    let mut api = CommandApi::new(Arc::new(registry));
    api.expose::<EditorRead>().unwrap();
    api.expose::<EditorOther>().unwrap();
    api.expose::<PlainRead>().unwrap();
    api.expose::<SourceRead>().unwrap();
    api.expose::<Change>().unwrap();
    api.expose::<EditorsList>().unwrap();
    api
}

/// A running server with editor keys, and the parts a test looks at.
pub struct Editors {
    pub server: Running,
    pub store: Arc<MemoryKeys>,
    pub clock: Arc<TestClock>,
    pub desk: Arc<PairingDesk>,
    pub changes: Arc<AtomicUsize>,
}

/// Starts a server over `store` and `clock`; with `peer` every request counts as from there.
pub async fn start_over(
    store: Arc<MemoryKeys>,
    clock: Arc<TestClock>,
    peer: Option<std::net::SocketAddr>,
) -> Editors {
    let changes = Arc::new(AtomicUsize::new(0));
    let events = EventBus::new();
    let desk = Arc::new(PairingDesk::new(store.clone(), clock.clone()));
    let keys = Arc::new(EditorKeys::new(store.clone(), clock.clone()));
    let server = Server::new(
        editor_api(&changes),
        events.clone(),
        owner(),
        InstallationToken::from_token(TOKEN),
        ui_options(),
    )
    .with_mcp(super::Ping)
    .with_editors(keys, desk.clone());
    Editors {
        server: super::run_as(server, (Arc::default(), peer), events).await,
        store,
        clock,
        desk,
        changes,
    }
}

impl Editors {
    /// The time of the test clock.
    pub fn clock_now(&self) -> Timestamp {
        self.clock.now()
    }
}

/// Starts a server with an empty catalog.
pub async fn start() -> Editors {
    start_over(MemoryKeys::new(), TestClock::new(), None).await
}

/// Starts a server whose requests all come from `peer`.
pub async fn start_from(peer: &str) -> Editors {
    start_over(
        MemoryKeys::new(),
        TestClock::new(),
        Some(peer.parse().unwrap()),
    )
    .await
}

/// Pairs an editor through the desk, the way the route does, and gives back its key.
pub fn paired_key(editors: &Editors) -> String {
    let code = editors.desk.start().unwrap().code.to_string();
    editors
        .desk
        .pair(codeskimr_server::Pairing {
            code: zeroize::Zeroizing::new(code),
            name: "laptop".to_owned(),
            kind: codeskimr_application::ports::EditorKind::VsCode,
        })
        .unwrap()
        .key
        .to_string()
}

/// The reply has this status and this error code.
pub fn expect(reply: &Reply, status: u16, code: &str) {
    assert_eq!(reply.status, status, "{}", reply.body);
    assert_eq!(reply.code(), code, "{}", reply.body);
}
