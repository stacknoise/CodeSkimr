//! Which two retained scans a comparison reads, and whether they can be compared (ADR 0097).

use codeskimr_codes::ErrorCode;
use codeskimr_domain::SnapshotId;

use super::ScanComparer;
use crate::consts::{LOG_NAMING_RULES_DIFFER, NAMING_MODULE_CONFIGS, NAMING_RULES_SEPARATOR};
use crate::error::CodedError;
use crate::ports::ScanEntry;

/// The positions in the history of the scans that wrote or confirmed `snapshot`, newest first, as
/// `(newest, oldest)`; `CMP-201` if retention does not keep it.
fn span(history: &[ScanEntry], snapshot: SnapshotId) -> Result<(usize, usize), CodedError> {
    let at = |reverse: bool| {
        let mut found = history
            .iter()
            .enumerate()
            .filter(|(_, it)| it.snapshot == snapshot);
        if reverse {
            found.next_back()
        } else {
            found.next()
        }
        .map(|(index, _)| index)
    };
    let newest = at(false).ok_or_else(|| CodedError::new(ErrorCode::SnapshotNotFound))?;
    Ok((newest, at(true).unwrap_or(newest)))
}

/// The position of the first scan from `from` on whose snapshot is part of the history; the default
/// of a comparison never picks the base of another one (ADR 0305). Past the end if there is none.
fn first_of_history(history: &[ScanEntry], from: usize) -> usize {
    let skipped = history
        .iter()
        .skip(from)
        .take_while(|entry| entry.base_scan)
        .count();
    from + skipped
}

/// The scans to compare: `base` and `target` of the request, or the scan before the newest and
/// the newest. The history lists every scan, newest first, and scans that found nothing changed
/// share the snapshot they confirmed (ADR 0093). A snapshot named by the request stands for its
/// newest scan, except that a base that is the target snapshot stands for its oldest scan, so that
/// "nothing changed since the first scan of this snapshot" can be asked. The default compares the
/// two newest scans, which can be the same snapshot: the comparison is then empty.
///
/// # Errors
/// `CMP-201` if a snapshot is not retained or the default base does not exist, `CMP-101` if the
/// base snapshot is newer than the target snapshot.
pub(super) fn choose(
    history: &[ScanEntry],
    (base, target): (Option<SnapshotId>, Option<SnapshotId>),
    rank: Order,
) -> Result<(ScanEntry, ScanEntry), CodedError> {
    let target_at = target.map_or(Ok(first_of_history(history, 0)), |id| {
        span(history, id).map(|it| it.0)
    })?;
    let base_at = match base {
        None => first_of_history(history, target_at + 1),
        Some(id)
            if Some(id) == target || history.get(target_at).is_some_and(|it| it.snapshot == id) =>
        {
            span(history, id)?.1
        }
        Some(id) => span(history, id)?.0,
    };
    let (Some(older), Some(newer)) = (history.get(base_at), history.get(target_at)) else {
        return Err(CodedError::new(ErrorCode::SnapshotNotFound));
    };
    let wrong = match rank {
        Order::BySnapshot => older.snapshot > newer.snapshot,
        Order::ByPosition => base_at < target_at,
    };
    if wrong {
        return Err(CodedError::new(ErrorCode::ComparisonOrderInvalid));
    }
    Ok((older.clone(), newer.clone()))
}

/// What makes a scan older than another one.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Order {
    /// The id of the snapshot: the history of a project.
    BySnapshot,
    /// The place in the list, newest first: the states of a work (ADR 0315) are listed with their
    /// fork state last, whatever the time it was scanned.
    ByPosition,
}

/// The error of a comparison that finds no scan to read.
pub(super) fn no_scan() -> CodedError {
    CodedError::new(ErrorCode::SnapshotNotFound)
}

/// The base and the target snapshots of a request, the targets newest first (ADR 0278): the
/// `target` and every one of `more_targets`, each of them newer than the base. A
/// snapshot named twice counts once.
///
/// # Errors
/// As [`choose`], for every target.
pub(super) fn choose_many(
    history: &[ScanEntry],
    (base, target, more_targets): (Option<SnapshotId>, Option<SnapshotId>, &[SnapshotId]),
    rank: Order,
) -> Result<(ScanEntry, Vec<ScanEntry>), CodedError> {
    let (base, first) = choose(history, (base, target), rank)?;
    let mut targets = vec![first];
    for more in more_targets {
        let (_, entry) = choose(history, (Some(base.snapshot), Some(*more)), rank)?;
        if targets.iter().all(|kept| kept.snapshot != entry.snapshot) {
            targets.push(entry);
        }
    }
    targets.sort_by_key(|entry| std::cmp::Reverse(entry.snapshot));
    Ok((base, targets))
}

/// The parts of a naming record that decide how symbols are named, without the state of the
/// configuration files: that state only makes a scan analyse the imports again, it does not change
/// a name (ADR 0146), and any edit of a `tsconfig.json` would otherwise stop the comparison.
fn naming_parts(rules: &str) -> impl Iterator<Item = &str> {
    rules
        .split(NAMING_RULES_SEPARATOR)
        .filter(|part| !part.starts_with(NAMING_MODULE_CONFIGS))
}

/// The naming parts of `own` that `other` does not have, in the order of `own`. A scan without a
/// record has no parts.
fn parts_missing_in<'a>(own: Option<&'a str>, other: Option<&str>) -> Vec<&'a str> {
    let known: Vec<&str> = other
        .map(|rules| naming_parts(rules).collect())
        .unwrap_or_default();
    own.map(|rules| {
        naming_parts(rules)
            .filter(|part| !known.contains(part))
            .collect()
    })
    .unwrap_or_default()
}

/// Whether two scans named their symbols by the same rules. A scan that has no record (written
/// before the rules were stored) only matches another one without. The state of the configuration
/// files is not compared (see [`naming_parts`]). If the rules differ, the parts that differ go to
/// the log, so the cause of a `CMP-301` can be read afterwards.
///
/// # Errors
/// `CMP-301` if the rules differ.
pub(super) fn same_rules(base: Option<&str>, target: Option<&str>) -> Result<(), CodedError> {
    let (only_in_base, only_in_target) = (
        parts_missing_in(base, target),
        parts_missing_in(target, base),
    );
    if base.is_some() == target.is_some() && only_in_base.is_empty() && only_in_target.is_empty() {
        return Ok(());
    }
    tracing::warn!(
        event = LOG_NAMING_RULES_DIFFER,
        base_has_record = base.is_some(),
        target_has_record = target.is_some(),
        only_in_base = ?only_in_base,
        only_in_target = ?only_in_target,
    );
    Err(CodedError::new(ErrorCode::NamingRulesDiffer))
}

/// A request that names a base and one or more target snapshots.
pub(super) trait Wants {
    /// The project.
    fn project(&self) -> codeskimr_domain::ProjectId;
    /// The base, the target and the further targets as the caller named them.
    fn wanted(&self) -> (Option<SnapshotId>, Option<SnapshotId>, &[SnapshotId]);
}

/// Implements `Wants` for a request with the fields `project`, `base`, `target` and
/// `more_targets`.
macro_rules! wants {
    ($request:ty) => {
        impl Wants for $request {
            fn project(&self) -> codeskimr_domain::ProjectId {
                self.project
            }

            fn wanted(&self) -> (Option<SnapshotId>, Option<SnapshotId>, &[SnapshotId]) {
                (self.base, self.target, &self.more_targets)
            }
        }
    };
}

wants!(super::ComparisonRequest);
wants!(super::MetricsRequest);

impl ScanComparer {
    /// The base and the targets (newest first) of a request, each target checked against the
    /// naming rules of the base (ADR 0278).
    ///
    /// # Errors
    /// As `choose_many`, and `CMP-301` if the scans used different naming rules.
    pub(super) fn choose_checked(
        &self,
        request: &impl Wants,
    ) -> Result<(ScanEntry, Vec<ScanEntry>), CodedError> {
        let history = self.ports.index.scan_history(request.project())?;
        self.choose_in(request, &history, Order::BySnapshot)
    }

    /// As [`Self::choose_checked`], but from the scans of `history` (newest first) instead of the
    /// history of the project: the comparison of the states of a work (ADR 0315) lists them.
    pub(super) fn choose_in(
        &self,
        request: &impl Wants,
        history: &[ScanEntry],
        rank: Order,
    ) -> Result<(ScanEntry, Vec<ScanEntry>), CodedError> {
        let (base, targets) = choose_many(history, request.wanted(), rank)?;
        for entry in &targets {
            self.check_rules(base.snapshot, entry.snapshot)?;
        }
        Ok((base, targets))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_state_of_the_config_files_is_not_compared() {
        let base = Some("a;b;module_configs=1");
        let target = Some("a;b;module_configs=2");
        assert_eq!(parts_missing_in(base, target), Vec::<&str>::new());
        assert_eq!(parts_missing_in(Some("a;b;x"), Some("a;b")), ["x"]);
        assert_eq!(parts_missing_in(None, target), Vec::<&str>::new());
        assert_eq!(parts_missing_in(target, None), ["a", "b"]);
        // Only the state of the configuration files differs: no reason to refuse.
        assert!(same_rules(base, target).is_ok());
        assert!(same_rules(Some("a;b"), Some("a;c")).is_err());
        assert!(same_rules(None, Some("a")).is_err());
        assert!(same_rules(None, None).is_ok());
    }
}
