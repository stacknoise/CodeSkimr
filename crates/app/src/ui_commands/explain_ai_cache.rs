//! The cache of the AI explanations (ADR 0187 point 11, ADR 0190).
//!
//! An answer is kept per symbol, provider, model, level, language of the answer and the hash of the
//! text that was sent, so a symbol that did not change is never sent twice and a changed one never
//! gets the answer of its old text. The cache is one private file in the data folder. It holds only
//! what the provider answered, never the source text, a key or a path, and it is bounded in the
//! number of entries and the size of one answer. Reading and writing it never fails a request: a
//! file that is missing, too big or damaged counts as empty.

use std::fs;
use std::path::{Path, PathBuf};
use std::sync::Mutex;

use codeskimr_application::error::CodedError;
use codeskimr_application::ports::AiAnswer;
use serde::{Deserialize, Serialize};

use super::consts::{
    EXPLAIN_AI_CACHE_ANSWER_MAX_CHARS, EXPLAIN_AI_CACHE_FILE, EXPLAIN_AI_CACHE_FILE_MAX_BYTES,
    EXPLAIN_AI_CACHE_MAX_ENTRIES,
};
use super::preferences::write_private;

/// One kept answer.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Entry {
    /// Hash over everything that decides the answer.
    key: String,
    /// The explanation.
    text: String,
    /// The model that wrote it.
    model: String,
}

/// The content of the file, the oldest entry first.
#[derive(Debug, Default, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Stored {
    entries: Vec<Entry>,
}

/// The kept answers of the AI explanation.
#[derive(Debug)]
pub struct AiCache {
    path: PathBuf,
    /// Keeps two writes from overwriting each other.
    write: Mutex<()>,
}

impl AiCache {
    /// The cache of the installation whose data folder is `data_dir`.
    #[must_use]
    pub fn in_dir(data_dir: &Path) -> Self {
        Self {
            path: data_dir.join(EXPLAIN_AI_CACHE_FILE),
            write: Mutex::new(()),
        }
    }

    /// The kept answer for `key`, if there is one.
    #[must_use]
    pub fn get(&self, key: &str) -> Option<AiAnswer> {
        self.load()
            .entries
            .into_iter()
            .find(|entry| entry.key == key)
            .map(|entry| AiAnswer {
                text: entry.text,
                model: entry.model,
                cut_off: false,
            })
    }

    /// Number of kept answers.
    #[must_use]
    pub(super) fn len(&self) -> usize {
        self.load().entries.len()
    }

    /// Keeps `answer` under `key`; the oldest entries make room. An answer that is longer than the
    /// bound is not kept. Failing to write is not an error of the request that got the answer.
    pub fn put(&self, key: &str, answer: &AiAnswer) {
        // A part of an answer is never kept: asking again may give the whole of it.
        if answer.cut_off || answer.text.chars().count() > EXPLAIN_AI_CACHE_ANSWER_MAX_CHARS {
            return;
        }
        let Ok(_guard) = self.write.lock() else {
            return;
        };
        let mut stored = self.load();
        stored.entries.retain(|entry| entry.key != key);
        stored.entries.push(Entry {
            key: key.to_owned(),
            text: answer.text.clone(),
            model: answer.model.clone(),
        });
        let surplus = stored
            .entries
            .len()
            .saturating_sub(EXPLAIN_AI_CACHE_MAX_ENTRIES);
        stored.entries.drain(..surplus);
        if let Some(text) = fit(&mut stored) {
            let _ = write_private(&self.path, &text);
        }
    }

    /// Forgets every kept answer.
    ///
    /// # Errors
    /// `APP-201` if the file exists and cannot be removed.
    pub fn clear(&self) -> Result<(), CodedError> {
        let _guard = self.write.lock();
        match fs::remove_file(&self.path) {
            Ok(()) => Ok(()),
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(()),
            Err(_) => Err(CodedError::new(
                codeskimr_codes::ErrorCode::DataDirUnavailable,
            )),
        }
    }

    /// The stored entries; empty for a file that is missing, too big or damaged.
    fn load(&self) -> Stored {
        let usable = fs::metadata(&self.path)
            .ok()
            .filter(|meta| meta.is_file() && meta.len() <= EXPLAIN_AI_CACHE_FILE_MAX_BYTES);
        usable
            .and_then(|_| fs::read_to_string(&self.path).ok())
            .and_then(|text| serde_json::from_str(&text).ok())
            .unwrap_or_default()
    }
}

/// The text of `stored` that is no bigger than the file the cache reads; the oldest entries are
/// dropped until it fits, so a file that is written is always a file that is read again.
fn fit(stored: &mut Stored) -> Option<String> {
    loop {
        let text = serde_json::to_string(stored).ok()?;
        let fits =
            u64::try_from(text.len()).is_ok_and(|len| len <= EXPLAIN_AI_CACHE_FILE_MAX_BYTES);
        if fits || stored.entries.is_empty() {
            return fits.then_some(text);
        }
        stored.entries.remove(0);
    }
}
