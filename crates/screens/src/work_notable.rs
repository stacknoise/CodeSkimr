//! What stands out in a work (ADR 0315, the column "Notable" of the list): the newest state is
//! compared with the fork state once, and the symbols that need the most attention and the symbols a
//! new layer break touches are counted. The timer does this when a state was scanned, so the list
//! only reads the counts.

use std::sync::Arc;

use codeskimr_application::cancel::CancelToken;
use codeskimr_application::compare::{CompareInput, ListWindow, ScanComparer};
use codeskimr_application::error::CodedError;
use codeskimr_application::ports::{WorkNotable, WorkNotables, WorkSignals, WorkStore};
use codeskimr_application::review::start::{Leveled, levels};
use codeskimr_domain::{ProjectId, RiskLevel, RiskReason, WorkId};

use crate::work_changes::{in_order, newest_commit};
use crate::work_diffs::WorkHistoryDiffs;

/// The ports of the count.
pub struct WorkNotablePorts {
    /// The works and the scans of their states.
    pub works: Arc<dyn WorkStore>,
    /// Where the counts are kept.
    pub signals: Arc<dyn WorkSignals>,
    /// The comparison of two scans.
    pub comparer: Arc<ScanComparer>,
    /// The size of a page of the comparison.
    pub window: ListWindow,
}

/// How many of `leveled` need the most attention and how many a layer break touches.
fn counted(leveled: &[Leveled]) -> (u32, u32) {
    let count = |matches: &dyn Fn(&Leveled) -> bool| {
        u32::try_from(leveled.iter().filter(|one| matches(one)).count()).unwrap_or(u32::MAX)
    };
    (
        count(&|one| one.level == RiskLevel::High),
        count(&|one| one.reasons.contains(&RiskReason::LayerBreak)),
    )
}

impl WorkNotables for WorkNotablePorts {
    fn refresh(
        &self,
        project: ProjectId,
        id: WorkId,
        cancel: &CancelToken,
    ) -> Result<bool, CodedError> {
        if cancel.is_cancelled() {
            return Ok(false);
        }
        let work = self.works.work(project, id)?;
        let fork = work.fork_commit.as_ref();
        let scans = self.works.work_scans(project, id)?;
        let Some(commit) = newest_commit(&scans, fork) else {
            return Ok(false);
        };
        let Some((history, base)) = in_order(fork, fork, scans) else {
            return Ok(false);
        };
        let newest = history.first().map(|entry| entry.snapshot.get());
        let request =
            CompareInput::between(project.get(), (Some(base), newest), Vec::new()).request(true)?;
        let diffs = WorkHistoryDiffs {
            comparer: self.comparer.clone(),
            works: self.works.clone(),
            project,
            work: id,
            history,
        };
        let (high, layer_breaks) = counted(&levels(&diffs, &request, self.window)?);
        self.signals.set_notable(
            project,
            id,
            &WorkNotable {
                commit,
                high,
                layer_breaks,
            },
        )?;
        Ok(true)
    }
}

#[cfg(test)]
mod tests {
    use codeskimr_domain::{ItemTarget, RelativePath};

    use super::*;

    fn leveled(level: RiskLevel, reasons: Vec<RiskReason>) -> Leveled {
        Leveled {
            target: ItemTarget::File(RelativePath::new("src/a.rs").unwrap()),
            level,
            reasons,
            usages_read: true,
        }
    }

    #[test]
    fn the_high_ones_and_the_layer_breaks_are_counted_apart() {
        let found = [
            leveled(RiskLevel::High, vec![RiskReason::LayerBreak]),
            leveled(RiskLevel::High, vec![RiskReason::Critical]),
            leveled(RiskLevel::Medium, vec![RiskReason::LayerBreak]),
            leveled(RiskLevel::Routine, Vec::new()),
        ];
        assert_eq!(counted(&found), (2, 2));
        assert_eq!(counted(&[]), (0, 0));
    }
}
