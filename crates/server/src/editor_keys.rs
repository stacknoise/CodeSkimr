//! The check of an editor key (ADR 0261, decision 3).
//!
//! The server never holds a key, only the BLAKE3 digests that the catalog keeps. A request is
//! checked against the digests of the valid keys, read from the catalog every time, so a key that
//! was revoked stops working with the next request. Every digest is compared, whatever the first
//! one says, and each comparison takes the same time wherever the digests differ.

use std::collections::HashMap;
use std::sync::{Arc, Mutex, PoisonError};

use axum::http::HeaderMap;
use axum::http::header::AUTHORIZATION;
use codeskimr_application::error::CodedError;
use codeskimr_application::ports::{Clock, EditorKeyId, EditorKeyStore, LiveEditorKey};
use codeskimr_codes::ErrorCode;

use crate::consts::{
    BEARER_SCHEME, EDITOR_KEY_HEX_LEN, EDITOR_KEY_PREFIX, EDITOR_TOUCH_GAP_SECONDS,
    LOG_EDITOR_KEY_USED,
};

/// The text of the bearer credential of a request if it is an editor key (it starts with the
/// prefix), right or wrong. Whatever else the header holds is the business of the installation
/// token.
pub(crate) fn editor_key_of(headers: &HeaderMap) -> Option<&str> {
    headers
        .get(AUTHORIZATION)
        .and_then(|value| value.to_str().ok())
        .and_then(|value| value.strip_prefix(BEARER_SCHEME))
        .filter(|credential| credential.starts_with(EDITOR_KEY_PREFIX))
}

/// Whether `text` has the form of an editor key: the prefix and 64 lower-case hexadecimal digits.
fn has_key_form(text: &str) -> bool {
    text.strip_prefix(EDITOR_KEY_PREFIX).is_some_and(|digits| {
        digits.len() == EDITOR_KEY_HEX_LEN
            && digits
                .bytes()
                .all(|byte| byte.is_ascii_hexdigit() && !byte.is_ascii_uppercase())
    })
}

/// The number of the valid key that `presented` is, if it is one. Every digest is compared; the
/// comparison of two `blake3::Hash` values does not stop at the first difference.
fn matching(live: &[LiveEditorKey], presented: &str) -> Option<EditorKeyId> {
    let digest = blake3::hash(presented.as_bytes());
    let mut found = None;
    for key in live {
        if blake3::Hash::from_bytes(key.digest) == digest {
            found = Some(key.id);
        }
    }
    found
}

/// Tells whether a request carries a valid editor key.
pub struct EditorKeys {
    store: Arc<dyn EditorKeyStore>,
    clock: Arc<dyn Clock>,
    /// When a key was noted last in this process, so that a busy editor does not even try to
    /// write more than once a minute.
    noted: Mutex<HashMap<EditorKeyId, i64>>,
}

impl EditorKeys {
    /// A check over the keys of `store`.
    #[must_use]
    pub fn new(store: Arc<dyn EditorKeyStore>, clock: Arc<dyn Clock>) -> Self {
        Self {
            store,
            clock,
            noted: Mutex::new(HashMap::new()),
        }
    }

    /// Lets a request pass whose credential is `presented`, and notes the use of the key, at most
    /// once a minute. The caller has found that the credential starts with the prefix of a key.
    ///
    /// # Errors
    /// `API-401` for a key that is wrong, malformed or revoked (the answer is the same), otherwise
    /// a failure of the storage.
    pub fn authenticate(&self, presented: &str) -> Result<EditorKeyId, CodedError> {
        let wrong = || CodedError::new(ErrorCode::TokenMissingOrInvalid);
        if !has_key_form(presented) {
            return Err(wrong());
        }
        let id = matching(&self.store.live_keys()?, presented).ok_or_else(wrong)?;
        self.note_use(id);
        Ok(id)
    }

    /// Notes that key `id` was used now, unless that was noted a minute ago or less. The note is
    /// no reason to refuse the request, so a failure is only logged.
    fn note_use(&self, id: EditorKeyId) {
        let now = self.clock.now();
        let due = {
            let mut noted = self.noted.lock().unwrap_or_else(PoisonError::into_inner);
            let last = noted.get(&id).copied();
            let due = last.is_none_or(|at| now.0.saturating_sub(at) >= EDITOR_TOUCH_GAP_SECONDS);
            if due {
                noted.insert(id, now.0);
            }
            due
        };
        if due {
            let noted = self.store.touch(id, now, EDITOR_TOUCH_GAP_SECONDS);
            tracing::debug!(
                event = LOG_EDITOR_KEY_USED,
                key = id.0,
                saved = noted.is_ok()
            );
        }
    }
}

impl std::fmt::Debug for EditorKeys {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct(stringify!(EditorKeys))
            .finish_non_exhaustive()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn live(id: u64, key: &str) -> LiveEditorKey {
        LiveEditorKey {
            id: EditorKeyId(id),
            digest: *blake3::hash(key.as_bytes()).as_bytes(),
        }
    }

    fn key(digit: char) -> String {
        format!(
            "{EDITOR_KEY_PREFIX}{}",
            digit.to_string().repeat(EDITOR_KEY_HEX_LEN)
        )
    }

    #[test]
    fn only_the_form_of_a_key_is_a_key() {
        assert!(has_key_form(&key('a')));
        assert!(
            !has_key_form(&key('A')),
            "upper case is no hex digit of a key"
        );
        assert!(!has_key_form(&key('g')));
        assert!(!has_key_form("cske_abc"));
        assert!(!has_key_form(&format!("{}0", key('1'))));
        assert!(!has_key_form(&"1".repeat(EDITOR_KEY_HEX_LEN)));
    }

    #[test]
    fn every_valid_key_is_compared_and_the_right_one_is_found_in_any_place() {
        let keys = [key('1'), key('2'), key('3')];
        let live_keys: Vec<_> = keys
            .iter()
            .enumerate()
            .map(|(place, text)| live(place as u64 + 1, text))
            .collect();
        for (place, text) in keys.iter().enumerate() {
            assert_eq!(
                matching(&live_keys, text),
                Some(EditorKeyId(place as u64 + 1))
            );
        }
        assert_eq!(matching(&live_keys, &key('4')), None);
        assert_eq!(matching(&[], &key('1')), None);
    }

    #[test]
    fn a_digest_that_differs_in_one_byte_anywhere_does_not_match() {
        let text = key('7');
        let right = *blake3::hash(text.as_bytes()).as_bytes();
        for place in 0..right.len() {
            let mut digest = right;
            digest[place] ^= 1;
            let off = [LiveEditorKey {
                id: EditorKeyId(1),
                digest,
            }];
            assert_eq!(matching(&off, &text), None, "byte {place}");
        }
    }
}
