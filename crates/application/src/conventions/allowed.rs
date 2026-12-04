//! The reasoned exceptions for pure functions: `CHK-102` for mapping functions (ADR 0070) and
//! `CHK-106` for wiring (ADR 0150).

use codeskimr_domain::{FolderPath, LINE_OFFSET};

use super::length::Callable;
use crate::consts::{CHECK_MARKER_LOOKBACK, CHECK_MARKER_MAX_FILE_BYTES, CHECK_MARKER_MIN_REASON};
use crate::ports::SourceText;

/// Whether `callable` is a pure mapping or wiring function that says so with `marker`: its cognitive complexity is 0 (no
/// branch, no loop, so it only moves values from one shape into another) and the comment block
/// directly above its declaration holds the marker with a reason. A function whose language pack
/// does not count the cognitive complexity is never exempt, because the claim cannot be checked.
/// A file that cannot be read gives no exemption.
pub(super) fn is_allowed(
    text: &dyn SourceText,
    root: &FolderPath,
    callable: &Callable,
    marker: &str,
) -> bool {
    if callable.cognitive != Some(0) {
        return false;
    }
    let declaration = callable
        .location
        .span
        .start()
        .line
        .saturating_add(LINE_OFFSET);
    let first = declaration.saturating_sub(CHECK_MARKER_LOOKBACK).max(1);
    let Ok(excerpt) = text.excerpt(
        root,
        &callable.location.path,
        (first, declaration),
        (
            CHECK_MARKER_LOOKBACK.saturating_add(1),
            CHECK_MARKER_MAX_FILE_BYTES,
        ),
    ) else {
        return false;
    };
    excerpt
        .lines
        .iter()
        .rev()
        .take_while(|line| !line.trim().is_empty())
        .any(|line| has_reason(line, marker))
}

/// Whether the line holds the marker followed by a reason.
fn has_reason(line: &str, marker: &str) -> bool {
    line.split_once(marker).is_some_and(|(_, reason)| {
        reason.chars().filter(|c| c.is_alphanumeric()).count() >= CHECK_MARKER_MIN_REASON
    })
}
