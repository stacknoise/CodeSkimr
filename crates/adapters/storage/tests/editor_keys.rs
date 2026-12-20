//! The keys of the paired editors and the state of the pairing in the catalog (ADR 0261).
#![cfg(test)]

mod common;

use std::num::NonZeroU32;

use codeskimr_application::ports::{
    EditorKeyId, EditorKeyStore, EditorKind, NewEditorKey, PairingState,
};
use codeskimr_codes::{Coded, ErrorCode};
use codeskimr_domain::Timestamp;
use codeskimr_storage::SqliteStore;
use common::TempDb;

const MOST: u32 = 16;

fn store() -> SqliteStore {
    SqliteStore::open_in_memory(NonZeroU32::new(3).unwrap()).unwrap()
}

fn key(number: u8) -> NewEditorKey {
    NewEditorKey {
        digest: [number; 32],
        name: format!("editor {number}"),
        kind: if number.is_multiple_of(2) {
            EditorKind::VsCode
        } else {
            EditorKind::VisualStudio
        },
        host: format!("host {number}"),
        created: Timestamp(1000 + i64::from(number)),
    }
}

fn code_of<T: std::fmt::Debug>(
    result: Result<T, codeskimr_application::error::CodedError>,
) -> ErrorCode {
    result.unwrap_err().code()
}

#[test]
fn a_key_is_stored_as_its_digest_and_listed_without_it() {
    let store = store();
    let id = store.add(&key(1), MOST).unwrap();
    assert_eq!(id, EditorKeyId(1));
    let live = store.live_keys().unwrap();
    assert_eq!(live.len(), 1);
    assert_eq!((live[0].id, live[0].digest), (id, [1; 32]));
    let listed = store.list().unwrap();
    assert_eq!(listed.len(), 1);
    assert_eq!(listed[0].name, "editor 1");
    assert_eq!(listed[0].kind, EditorKind::VisualStudio);
    assert_eq!(listed[0].host, "host 1");
    assert_eq!(listed[0].created, Timestamp(1001));
    assert_eq!(listed[0].last_used, None);
}

#[test]
fn at_most_sixteen_keys_are_valid_and_a_revoked_one_makes_room() {
    let store = store();
    for number in 0..16 {
        store.add(&key(number), MOST).unwrap();
    }
    assert_eq!(
        code_of(store.add(&key(99), MOST)),
        ErrorCode::TooManyEditorKeys
    );
    assert_eq!(store.live_keys().unwrap().len(), 16);
    store.revoke(EditorKeyId(3), Timestamp(2000)).unwrap();
    assert_eq!(store.live_keys().unwrap().len(), 15);
    store.add(&key(99), MOST).unwrap();
    // The same digest twice is not a second key.
    assert!(store.add(&key(99), MOST).is_err());
}

#[test]
fn a_revoked_key_is_gone_from_the_next_read_and_revoking_is_final() {
    let store = store();
    let id = store.add(&key(1), MOST).unwrap();
    store.add(&key(2), MOST).unwrap();
    store.revoke(id, Timestamp(2000)).unwrap();
    let live = store.live_keys().unwrap();
    assert_eq!(live.len(), 1);
    assert_eq!(live[0].digest, [2; 32]);
    assert_eq!(store.list().unwrap().len(), 1);
    assert_eq!(
        code_of(store.revoke(id, Timestamp(2001))),
        ErrorCode::EditorNotFound
    );
    assert_eq!(
        code_of(store.revoke(EditorKeyId(77), Timestamp(2001))),
        ErrorCode::EditorNotFound
    );
    // A revoked key is not noted as used any more.
    store.touch(id, Timestamp(3000), 60).unwrap();
    assert!(store.list().unwrap().iter().all(|info| info.id != id));
}

#[test]
fn the_last_use_is_written_at_most_once_in_the_gap() {
    let store = store();
    let id = store.add(&key(1), MOST).unwrap();
    let used = |store: &SqliteStore| store.list().unwrap()[0].last_used;
    store.touch(id, Timestamp(5000), 60).unwrap();
    assert_eq!(used(&store), Some(Timestamp(5000)));
    store.touch(id, Timestamp(5059), 60).unwrap();
    assert_eq!(used(&store), Some(Timestamp(5000)));
    store.touch(id, Timestamp(5060), 60).unwrap();
    assert_eq!(used(&store), Some(Timestamp(5060)));
}

#[test]
fn the_pairing_state_survives_a_restart() {
    let temp = TempDb::new();
    let path = temp.0.with_file_name("catalog.db");
    let retention = NonZeroU32::new(3).unwrap();
    let state = PairingState {
        wrong_tries: 2,
        window_start: Timestamp(7000),
        paused_until: Timestamp(7600),
    };
    {
        let store = SqliteStore::open(&path, retention).unwrap();
        assert_eq!(store.pairing_state().unwrap(), PairingState::quiet());
        store.save_pairing_state(&state).unwrap();
        store.add(&key(1), MOST).unwrap();
    }
    let reopened = SqliteStore::open(&path, retention).unwrap();
    assert_eq!(reopened.pairing_state().unwrap(), state);
    assert_eq!(reopened.live_keys().unwrap().len(), 1);
    // Writing again replaces the state; there is only ever one.
    reopened.save_pairing_state(&PairingState::quiet()).unwrap();
    assert_eq!(reopened.pairing_state().unwrap(), PairingState::quiet());
}

#[test]
fn the_catalog_file_holds_the_digest_and_never_a_key() {
    let temp = TempDb::new();
    let path = temp.0.with_file_name("catalog.db");
    let store = SqliteStore::open(&path, NonZeroU32::new(3).unwrap()).unwrap();
    let text = format!("cske_{}", "ab".repeat(32));
    let digest = [0x5C_u8; 32];
    let mut new = key(1);
    new.digest = digest;
    store.add(&new, MOST).unwrap();
    drop(store);
    let mut found_digest = false;
    for entry in std::fs::read_dir(path.parent().unwrap()).unwrap().flatten() {
        let bytes = std::fs::read(entry.path()).unwrap();
        let has = |needle: &[u8]| bytes.windows(needle.len()).any(|window| window == needle);
        assert!(
            !has(text.as_bytes()),
            "the key is in {}",
            entry.path().display()
        );
        assert!(
            !has(b"abababab"),
            "a piece of the key is in {}",
            entry.path().display()
        );
        found_digest |= has(&digest);
    }
    assert!(found_digest, "the digest is not in the catalog");
}

#[test]
fn with_no_room_nothing_is_written() {
    let store = store();
    let result = {
        let conn_free = NewEditorKey {
            digest: [0; 32],
            ..key(1)
        };
        store.add(&conn_free, 0)
    };
    // With no room at all, nothing is written.
    assert_eq!(code_of(result), ErrorCode::TooManyEditorKeys);
    assert!(store.live_keys().unwrap().is_empty());
}
