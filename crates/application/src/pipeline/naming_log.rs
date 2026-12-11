//! The log line that says why a scan found other naming rules than the one before.

use crate::consts::{LOG_NAMING_RULES_CHANGED, NAMING_RULES_SEPARATOR};

/// The parts of `own` that `other` does not hold, in the order of `own`.
fn parts_missing_in<'a>(own: &'a str, other: &str) -> Vec<&'a str> {
    let known: Vec<&str> = other.split(NAMING_RULES_SEPARATOR).collect();
    own.split(NAMING_RULES_SEPARATOR)
        .filter(|part| !known.contains(part))
        .collect()
}

/// Logs the parts of the naming rules that are not the same as in the newest snapshot, so that a
/// full scan that nothing seems to ask for can be explained afterwards. Nothing is logged for a
/// project without a snapshot.
pub(super) fn log_change(kept: Option<&str>, now: &str) {
    let Some(kept) = kept else {
        return;
    };
    tracing::info!(
        event = LOG_NAMING_RULES_CHANGED,
        only_before = ?parts_missing_in(kept, now),
        only_now = ?parts_missing_in(now, kept),
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_parts_on_each_side_are_named() {
        assert_eq!(parts_missing_in("a;b;c=1", "a;b;c=2"), ["c=1"]);
        assert_eq!(parts_missing_in("a;b;c=2", "a;b;c=1"), ["c=2"]);
        assert_eq!(parts_missing_in("a;b", "b;a"), Vec::<&str>::new());
    }
}
