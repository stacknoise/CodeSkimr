//! The pairing of an editor with the app (ADR 0261, decision 4).
//!
//! The owner asks for a short code in the app (`editors.pairing_start`); the editor posts it to
//! `POST /api/v1/editors/pair` and gets its key once. The desk keeps the one valid code as a
//! BLAKE3 digest, counts wrong codes for the whole installation, and pauses the pairing after too
//! many. The pause and the count survive a restart, because the desk writes them to the catalog,
//! but at most once a minute and when the pause starts, so that a caller without a key cannot
//! cause a write per request. A key and a code are never logged.

use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use codeskimr_application::error::CodedError;
use codeskimr_application::ports::{
    Clock, EditorKeyId, EditorKeyStore, EditorKind, NewEditorKey, PairingStarter, PairingState,
    StartedPairing,
};
use codeskimr_codes::ErrorCode;
use codeskimr_domain::Timestamp;
use zeroize::Zeroizing;

use crate::consts::{
    EDITOR_KEY_BYTES, EDITOR_KEY_PREFIX, EDITOR_KEYS_MAX_LIVE, LOG_EDITOR_PAIRING_PAUSED,
    LOG_EDITOR_PAIRING_STATE_LOST, PAIRING_ALPHABET, PAIRING_CHAR_MASK, PAIRING_CODE_LEN,
    PAIRING_CODE_LIFETIME_SECONDS, PAIRING_PAUSE_SECONDS, PAIRING_SAVE_GAP_SECONDS,
    PAIRING_WINDOW_SECONDS, PAIRING_WRONG_LIMIT,
};
use crate::hex;

/// The code that is valid now.
struct Pending {
    digest: blake3::Hash,
    expires: i64,
}

/// What the desk remembers; all times are seconds.
struct State {
    pending: Option<Pending>,
    wrong_tries: u32,
    window_start: i64,
    paused_until: i64,
    saved_at: i64,
    /// Counts the states handed out for writing, so the catalog never takes an older one after a
    /// newer one.
    sequence: u64,
}

impl State {
    fn remembered(state: PairingState) -> Self {
        Self {
            pending: None,
            wrong_tries: state.wrong_tries,
            window_start: state.window_start.0,
            paused_until: state.paused_until.0,
            saved_at: i64::MIN,
            sequence: u64::default(),
        }
    }

    fn to_save(&self) -> PairingState {
        PairingState {
            wrong_tries: self.wrong_tries,
            window_start: Timestamp(self.window_start),
            paused_until: Timestamp(self.paused_until),
        }
    }

    /// Seconds the pairing stays paused, zero outside the pause.
    fn pause_left(&self, now: i64) -> i64 {
        (self.paused_until - now).max(i64::default())
    }

    /// Counts a wrong code; `true` if this one starts the pause, which also voids the valid code.
    fn count_wrong(&mut self, now: i64) -> bool {
        if now.saturating_sub(self.window_start) >= PAIRING_WINDOW_SECONDS || self.wrong_tries == 0
        {
            self.window_start = now;
            self.wrong_tries = 0;
        }
        self.wrong_tries += 1;
        if self.wrong_tries < PAIRING_WRONG_LIMIT {
            return false;
        }
        self.paused_until = now + PAIRING_PAUSE_SECONDS;
        self.wrong_tries = 0;
        self.pending = None;
        true
    }
}

/// What `editors.pairing_start` answers: the code to type in the editor, and how long it lives.
/// The `Debug` text shows neither the code nor the key of [`Paired`].
pub struct Started {
    /// The code, 8 characters.
    pub code: Zeroizing<String>,
    /// Seconds the code is valid.
    pub expires_in_seconds: i64,
}

/// A paired editor: the number of its key, and the key, which is shown here and never again.
pub struct Paired {
    /// The number the list shows.
    pub id: EditorKeyId,
    /// The key, `cske_` and 64 hexadecimal digits.
    pub key: Zeroizing<String>,
}

impl std::fmt::Debug for Started {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct(stringify!(Started)).finish_non_exhaustive()
    }
}

impl std::fmt::Debug for Paired {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct(stringify!(Paired)).finish_non_exhaustive()
    }
}

/// An editor that asks to be paired, with name and kind already checked. The code is wiped from
/// memory when this is dropped, and the `Debug` text does not show it.
pub struct Pairing {
    /// The code the owner read in the app.
    pub code: Zeroizing<String>,
    /// The name of the editor, 1 to 64 printable characters.
    pub name: String,
    /// Which editor it is.
    pub kind: EditorKind,
}

impl std::fmt::Debug for Pairing {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct(stringify!(Pairing)).finish_non_exhaustive()
    }
}

/// The desk of the pairing.
pub struct PairingDesk {
    store: Arc<dyn EditorKeyStore>,
    clock: Arc<dyn Clock>,
    state: Mutex<State>,
    /// The sequence number of the last state in the catalog. Held while the catalog is written, so
    /// writes go one after the other; the lock of `state` is never held with it.
    written: Mutex<u64>,
}

/// A state that waits to be written, with its place in the order of the states.
struct Due {
    sequence: u64,
    state: PairingState,
}

/// `len` random characters of the pairing alphabet; `None` if the system has no random numbers.
fn random_code() -> Option<Zeroizing<String>> {
    let mut bytes = Zeroizing::new([u8::default(); PAIRING_CODE_LEN]);
    getrandom::fill(bytes.as_mut()).ok()?;
    let mut code = Zeroizing::new(String::with_capacity(PAIRING_CODE_LEN));
    for byte in bytes.iter() {
        let place = usize::from(byte & PAIRING_CHAR_MASK);
        code.push(char::from(*PAIRING_ALPHABET.get(place)?));
    }
    Some(code)
}

/// A new editor key; `None` if the system has no random numbers.
fn random_key() -> Option<Zeroizing<String>> {
    let mut bytes = Zeroizing::new([u8::default(); EDITOR_KEY_BYTES]);
    getrandom::fill(bytes.as_mut()).ok()?;
    let mut key = Zeroizing::new(String::from(EDITOR_KEY_PREFIX));
    key.push_str(&hex::encode(bytes.as_ref()));
    Some(key)
}

/// The digest a code is kept and compared by.
fn digest_of(code: &str) -> blake3::Hash {
    blake3::hash(code.to_ascii_uppercase().as_bytes())
}

impl PairingDesk {
    /// A desk over `store`. It reads the pause that the last run left; a state that cannot be read
    /// counts as none, which is the safe side for availability only: the next wrong codes count
    /// again.
    #[must_use]
    pub fn new(store: Arc<dyn EditorKeyStore>, clock: Arc<dyn Clock>) -> Self {
        let remembered = store.pairing_state().unwrap_or_else(|_| {
            tracing::warn!(event = LOG_EDITOR_PAIRING_STATE_LOST);
            PairingState::quiet()
        });
        Self {
            store,
            clock,
            state: Mutex::new(State::remembered(remembered)),
            written: Mutex::new(u64::default()),
        }
    }

    fn lock(&self) -> MutexGuard<'_, State> {
        self.state.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// Seconds a caller has to wait; zero outside the pause. The route tells it in `Retry-After`.
    #[must_use]
    pub fn retry_after_seconds(&self) -> i64 {
        self.lock().pause_left(self.clock.now().0)
    }

    /// Makes a new code and voids the one before. The caller has checked the right and the proof
    /// of the UI (the registry does, for the command).
    ///
    /// # Errors
    /// `EDT-201` during the pause, `EDT-501` if 16 keys are valid already, `APP-901` if the system
    /// has no random numbers.
    pub fn start(&self) -> Result<Started, CodedError> {
        let live = self.store.live_keys()?.len();
        if live >= EDITOR_KEYS_MAX_LIVE as usize {
            return Err(CodedError::new(ErrorCode::TooManyEditorKeys));
        }
        let now = self.clock.now().0;
        let mut state = self.lock();
        if state.pause_left(now) > i64::default() {
            return Err(CodedError::new(ErrorCode::EditorPairingPaused));
        }
        let code =
            random_code().ok_or_else(|| CodedError::new(ErrorCode::UnexpectedInternalError))?;
        state.pending = Some(Pending {
            digest: digest_of(&code),
            expires: now + PAIRING_CODE_LIFETIME_SECONDS,
        });
        Ok(Started {
            code,
            expires_in_seconds: PAIRING_CODE_LIFETIME_SECONDS,
        })
    }

    /// Exchanges the code for a key. The code is used up by the first request that carries it.
    ///
    /// # Errors
    /// `EDT-201` during the pause, `EDT-401` for a code that is wrong, used, expired or voided
    /// (one answer for all), `EDT-501` if 16 keys are valid, `APP-901` without random numbers,
    /// otherwise a failure of the storage.
    pub fn pair(&self, request: Pairing) -> Result<Paired, CodedError> {
        let now = self.clock.now();
        let used = self.redeem(&request.code, now)?;
        let added = self.add_key(request, now);
        if added.is_err() {
            self.put_back(used, now.0);
        }
        added
    }

    /// Makes the key and stores its digest.
    fn add_key(&self, request: Pairing, now: Timestamp) -> Result<Paired, CodedError> {
        let key =
            random_key().ok_or_else(|| CodedError::new(ErrorCode::UnexpectedInternalError))?;
        let id = self.store.add(
            &NewEditorKey {
                digest: *blake3::hash(key.as_bytes()).as_bytes(),
                host: request.name.clone(),
                name: request.name,
                kind: request.kind,
                created: now,
            },
            EDITOR_KEYS_MAX_LIVE,
        )?;
        Ok(Paired { id, key })
    }

    /// Makes the code valid again after the storage failed to take the key, so that the person
    /// need not start a new pairing: only an availability matter, the code was right. Nothing is put
    /// back if a newer code was made meanwhile, if the pause has started or the code has expired.
    fn put_back(&self, used: Pending, now: i64) {
        let mut state = self.lock();
        if state.pending.is_none() && state.pause_left(now) == i64::default() && used.expires > now
        {
            state.pending = Some(used);
        }
    }

    /// Takes the valid code if `presented` is it. A wrong code is counted for the whole
    /// installation; the valid code stays usable, unless this one starts the pause.
    fn redeem(&self, presented: &str, now: Timestamp) -> Result<Pending, CodedError> {
        let mut state = self.lock();
        if state.pause_left(now.0) > i64::default() {
            return Err(CodedError::new(ErrorCode::EditorPairingPaused));
        }
        if state
            .pending
            .as_ref()
            .is_some_and(|pending| pending.expires <= now.0)
        {
            state.pending = None;
        }
        let digest = digest_of(presented);
        let hit = state
            .pending
            .as_ref()
            .is_some_and(|pending| pending.digest == digest);
        if let Some(used) = state.pending.take_if(|_| hit) {
            return Ok(used);
        }
        let paused = state.count_wrong(now.0);
        let to_write = Self::due_for_saving(&mut state, now.0, paused);
        // The write to the catalog may be slow: no other attempt waits for it.
        drop(state);
        self.write(to_write);
        Err(CodedError::new(ErrorCode::EditorPairingCodeInvalid))
    }

    /// The state to write to the catalog if the pause starts or a minute has passed since the last
    /// write; the time of the write is noted at once. Runs under the lock and only decides.
    fn due_for_saving(state: &mut State, now: i64, pause_starts: bool) -> Option<Due> {
        if pause_starts {
            tracing::warn!(event = LOG_EDITOR_PAIRING_PAUSED);
        }
        if !pause_starts && now.saturating_sub(state.saved_at) < PAIRING_SAVE_GAP_SECONDS {
            return None;
        }
        state.saved_at = now;
        state.sequence = state.sequence.saturating_add(1);
        Some(Due {
            sequence: state.sequence,
            state: state.to_save(),
        })
    }

    /// Writes `due` to the catalog, outside the lock of the state. Writes go one after the other
    /// and a state older than the one in the catalog is dropped, so a late write cannot undo a
    /// pause. A failure is logged and changes nothing in memory.
    fn write(&self, due: Option<Due>) {
        let Some(due) = due else {
            return;
        };
        let mut written = self.written.lock().unwrap_or_else(PoisonError::into_inner);
        if due.sequence <= *written {
            return;
        }
        // If a newer state fails here, an older one that comes after it is still written: it is
        // better than none, and the next state that is due replaces it.
        if self.store.save_pairing_state(&due.state).is_err() {
            tracing::warn!(event = LOG_EDITOR_PAIRING_STATE_LOST);
            return;
        }
        *written = due.sequence;
    }
}

impl std::fmt::Debug for PairingDesk {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct(stringify!(PairingDesk))
            .finish_non_exhaustive()
    }
}

impl PairingStarter for PairingDesk {
    fn start(&self) -> Result<StartedPairing, CodedError> {
        let started = Self::start(self)?;
        Ok(StartedPairing {
            code: started.code,
            expires_in_seconds: started.expires_in_seconds,
        })
    }
}
