//! A cheap look at the text of a file: could its imports name a file that came or went (ADR 0146,
//! addendum)? It reads the file once and compares in lower case, so it never says no where an
//! import could name the file.

use std::fs;
use std::path::Path;

use crate::consts::IMPORT_FILTER_MAX_BYTES;

/// Whether the text of `file` (relative to `root`) holds one of the `words`, which are in lower
/// case. A file that cannot be read or is large counts as yes.
pub(crate) fn mentions(root: &Path, file: &str, words: &[String]) -> bool {
    let place = root.join(file);
    let small = fs::metadata(&place).is_ok_and(|meta| meta.len() <= IMPORT_FILTER_MAX_BYTES);
    if !small {
        return true;
    }
    fs::read(&place).map_or(true, |bytes| {
        let text = String::from_utf8_lossy(&bytes).to_lowercase();
        words.iter().any(|word| text.contains(word.as_str()))
    })
}
