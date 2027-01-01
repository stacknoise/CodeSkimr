//! What stands out in a work (ADR 0315, the column "Notable" of the list): the newest state is
//! compared with the fork state once, and the symbols that need the most attention and the symbols a
//! new layer break touches are counted. The timer does this when a state was scanned, so the list
//! only reads the counts.

use std::collections::HashSet;
use std::sync::Arc;

use codeskimr_application::cancel::CancelToken;
use codeskimr_application::compare::{ListWindow, ScanComparer};
use codeskimr_application::error::CodedError;
use codeskimr_application::ports::{WorkNotable, WorkNotables, WorkSignals, WorkStore};
use codeskimr_application::review::start::{Leveled, levels};
use codeskimr_application::review::{ReviewReaders, ReviewView};
use codeskimr_domain::{
    Freshness, ItemState, ItemTarget, ProjectId, ReviewItem, RiskLevel, RiskReason, SnapshotId,
    WorkId,
};

use crate::work::followed_review;
use crate::work_changes::{fork_comparison, newest_commit, newest_state};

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
    /// The review of a work, read to leave out what the person has checked.
    pub reviews: ReviewReaders,
}

/// Whether the person checked `item` and it did not change since.
fn is_settled(item: &ReviewItem) -> bool {
    item.state == ItemState::Checked && item.freshness == Freshness::Current
}

/// How many of `leveled` need the most attention and are not settled in `review`, and how many a
/// layer break touches.
fn counted(leveled: &[Leveled], review: Option<&ReviewView>) -> (u32, u32) {
    let settled_targets: HashSet<&ItemTarget> = review
        .map(|view| {
            view.detail
                .items
                .iter()
                .filter(|item| is_settled(item))
                .map(|item| &item.target)
                .collect()
        })
        .unwrap_or_default();
    let settled = |one: &Leveled| settled_targets.contains(&one.target);
    let count = |matches: &dyn Fn(&Leveled) -> bool| {
        u32::try_from(leveled.iter().filter(|one| matches(one)).count()).unwrap_or(u32::MAX)
    };
    (
        count(&|one| one.level == RiskLevel::High && !settled(one)),
        count(&|one| one.reasons.contains(&RiskReason::LayerBreak)),
    )
}

impl WorkNotablePorts {
    /// The review that follows `work` (the same one the list shows), as it looks in `snapshot`;
    /// `None` while there is none. A review that cannot be read is left out without a word: the
    /// count must not fail for a detail, and the next count tries again.
    fn review_of(
        &self,
        project: ProjectId,
        work: WorkId,
        snapshot: SnapshotId,
    ) -> Option<ReviewView> {
        let reviews = self.reviews.store.reviews(project).ok()?;
        let found = followed_review(&reviews, work)?;
        self.reviews.view((project, found), snapshot).ok()
    }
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
        let snapshot = newest_state(&scans, fork);
        let compared =
            fork_comparison((&self.comparer, &self.works), (project, id), (scans, fork))?;
        let Some((diffs, request)) = compared else {
            return Ok(false);
        };
        let review = snapshot.and_then(|snapshot| self.review_of(project, id, snapshot));
        let (high, layer_breaks) =
            counted(&levels(&diffs, &request, self.window)?, review.as_ref());
        let changed_again = review.as_ref().map_or(0, |view| {
            u32::try_from(view.progress.changed_again).unwrap_or(u32::MAX)
        });
        self.signals.set_notable(
            project,
            id,
            &WorkNotable {
                commit,
                high,
                layer_breaks,
                changed_again,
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
        assert_eq!(counted(&found, None), (2, 2));
        assert_eq!(counted(&[], None), (0, 0));
    }

    fn item(state: ItemState, freshness: Freshness) -> ReviewItem {
        ReviewItem {
            target: ItemTarget::File(RelativePath::new("src/a.rs").unwrap()),
            state,
            freshness,
            seen: None,
            env: None,
            checked_at: None,
            author: None,
            note: None,
        }
    }

    #[test]
    fn only_a_checked_item_that_did_not_change_again_is_settled() {
        assert!(is_settled(&item(ItemState::Checked, Freshness::Current)));
        assert!(!is_settled(&item(
            ItemState::Checked,
            Freshness::ChangedContent
        )));
        assert!(!is_settled(&item(ItemState::Open, Freshness::Current)));
        assert!(!is_settled(&item(ItemState::Later, Freshness::Current)));
    }

    fn view_of(items: Vec<ReviewItem>) -> ReviewView {
        use codeskimr_application::ports::ReviewDetail;
        use codeskimr_domain::{Author, Review, ReviewName, ReviewScope, Timestamp};
        let progress = codeskimr_domain::progress(&items);
        ReviewView {
            detail: ReviewDetail {
                review: Review {
                    id: codeskimr_domain::ReviewId::new(1),
                    project: ProjectId::new(1),
                    name: ReviewName::new("Work").unwrap(),
                    scope: ReviewScope {
                        base: SnapshotId::new(1),
                        targets: vec![SnapshotId::new(2)],
                        base_label: None,
                        target_label: None,
                    },
                    author: Author::new("anna").unwrap(),
                    work: None,
                    created: Timestamp(1),
                    updated: Timestamp(1),
                },
                items,
            },
            progress,
            snapshot: SnapshotId::new(2),
        }
    }

    #[test]
    fn a_checked_symbol_that_did_not_change_again_leaves_the_high_ones() {
        let found = [
            leveled(RiskLevel::High, Vec::new()),
            Leveled {
                target: ItemTarget::File(RelativePath::new("src/b.rs").unwrap()),
                ..leveled(RiskLevel::High, Vec::new())
            },
        ];
        let mut settled = item(ItemState::Checked, Freshness::Current);
        settled.target = found[0].target.clone();
        let again = item(ItemState::Checked, Freshness::ChangedContent);
        let view = view_of(vec![settled, again]);
        assert_eq!(counted(&found, Some(&view)).0, 1, "src/b.rs is still open");
        assert_eq!(view.progress.changed_again, 1, "the changed one is counted");
        assert_eq!(counted(&found, None).0, 2, "without a review all count");
    }
}
