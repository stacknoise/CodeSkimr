//! One poll of a source of work (ADR 0315): list the branches of the remote that match the
//! pattern, follow the new ones and fetch the tips that moved.

use std::collections::{HashMap, HashSet};
use std::time::Duration;

use codeskimr_codes::{Coded, ErrorCode};
use codeskimr_domain::{
    BranchPattern, CommitHash, ProjectId, Timestamp, Work, WorkId, WorkKind, WorkName, WorkPhase,
};

use crate::cancel::CancelToken;
use crate::config::Work as WorkConfig;
use crate::consts::{WORK_MISSES_EMPTY_LISTING, WORK_MISSES_TO_END};
use crate::error::CodedError;
use crate::ports::{FetchLimits, FetchTarget, ListLimits, RemoteTip, WorkRemote, WorkStore};
use crate::work_poll::{PollPlan, may_poll};

/// A branch tip that a poll fetched into the refs of its work.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FetchedTip {
    /// The work of the branch.
    pub work: WorkId,
    /// The name of the branch.
    pub name: WorkName,
    /// The commit the tip pointed to, in hex.
    pub commit: String,
}

impl FetchedTip {
    fn of(work: WorkId, tip: &RemoteTip) -> Self {
        Self {
            work,
            name: tip.name.clone(),
            commit: tip.commit.clone(),
        }
    }
}

/// What one poll did.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct PollReport {
    /// How many branches are followed after the poll.
    pub followed: u32,
    /// How many tips were fetched because they moved or were new.
    pub fetched: u32,
    /// The tips that were fetched, so that the caller can read their state at once.
    pub tips: Vec<FetchedTip>,
    /// How many branches failed alone (over the limits, gone from the remote); the others went on.
    pub skipped: u32,
    /// How many works ended because their branch is gone from the remote.
    pub ended: u32,
    /// Whether the poll was cut short by a cancel.
    pub cancelled: bool,
}

/// The ports a poll works with.
#[derive(Clone, Copy)]
pub struct PollPorts<'a> {
    /// The remote of the project.
    pub remote: &'a dyn WorkRemote,
    /// The store of the works.
    pub store: &'a dyn WorkStore,
}

/// The state of the polling of one source: its plan and the tips it has fetched.
#[derive(Debug, Clone)]
pub struct WorkSource {
    plan: PollPlan,
    seen: HashMap<WorkId, String>,
    refused: HashMap<WorkId, String>,
    /// How many polls in a row each work's branch was missing from the listing.
    missing: HashMap<WorkId, u32>,
    /// Whether the last listing was empty: the counts of misses are only kept while the kind of
    /// the listing stays the same, because an empty one needs more misses than a non-empty one.
    last_was_empty: bool,
}

impl WorkSource {
    /// A source that is polled every `work.poll_seconds`.
    #[must_use]
    pub fn new(config: &WorkConfig) -> Self {
        Self {
            plan: PollPlan::new(config.poll_seconds),
            seen: HashMap::new(),
            refused: HashMap::new(),
            missing: HashMap::new(),
            last_was_empty: false,
        }
    }

    /// How long to wait before the next poll.
    #[must_use]
    pub fn delay(&self) -> Duration {
        self.plan.delay()
    }

    /// Whether the polling waits for the person (a refused login).
    #[must_use]
    pub const fn is_stopped(&self) -> bool {
        self.plan.is_stopped()
    }

    /// The person acted (a new credential, a new try): the polling goes on.
    pub const fn resume(&mut self) {
        self.plan.resume();
    }

    /// Polls the source once. With the area switched off or the plan stopped nothing is asked
    /// and nothing is written, and the answer is `None`.
    ///
    /// # Errors
    /// The failure of the listing, of a fetch or of the store; it also lengthens the wait, and
    /// a refused login stops the polling.
    pub fn poll(
        &mut self,
        ports: PollPorts<'_>,
        (config, pattern): (&WorkConfig, &BranchPattern),
        (project, now, cancel): (ProjectId, Timestamp, &CancelToken),
    ) -> Result<Option<PollReport>, CodedError> {
        if !may_poll(config.enabled, &self.plan) {
            return Ok(None);
        }
        match self.run(ports, (config, pattern), (project, now, cancel)) {
            Ok(report) => {
                if !report.cancelled {
                    self.plan.succeeded();
                }
                Ok(Some(report))
            }
            Err(failure) => {
                self.plan.failed(failure.code());
                Err(failure)
            }
        }
    }

    fn run(
        &mut self,
        ports: PollPorts<'_>,
        (config, pattern): (&WorkConfig, &BranchPattern),
        (project, now, cancel): (ProjectId, Timestamp, &CancelToken),
    ) -> Result<PollReport, CodedError> {
        let (tips, known) = Self::tips_to_follow(ports, (config, pattern), (project, cancel))?;
        let mut report = PollReport {
            ended: self.end_vanished(ports, (project, now), (&known, &tips))?,
            ..PollReport::default()
        };
        for tip in tips.iter().take(config.max_branches as usize) {
            if cancel.is_cancelled() {
                report.cancelled = true;
                break;
            }
            report.followed = report.followed.saturating_add(1);
            match self.follow(ports, (project, now, cancel), config, tip) {
                Ok(Some(work)) => {
                    report.fetched = report.fetched.saturating_add(1);
                    report.tips.push(FetchedTip::of(work, tip));
                }
                Ok(None) => {}
                Err(failure) if fails_alone(failure.code()) => {
                    report.skipped = report.skipped.saturating_add(1);
                }
                Err(failure) => return Err(failure),
            }
        }
        Ok(report)
    }

    /// The tips of branches to follow: not of ended works, already followed ones first.
    fn tips_to_follow(
        ports: PollPorts<'_>,
        (config, pattern): (&WorkConfig, &BranchPattern),
        (project, cancel): (ProjectId, &CancelToken),
    ) -> Result<(Vec<RemoteTip>, Vec<Work>), CodedError> {
        let mut tips = ports
            .remote
            .list_tips(project, pattern, list_limits(config), cancel)?;
        let known = ports.store.works(project)?;
        // The newest work of each branch name decides. A work that a person dropped stays dropped,
        // and a work that is done and whose branch is back on the tip it ended on is the same
        // history: neither takes a place in the poll. Another tip of a done work is a new work,
        // which `follow` starts.
        let mut newest: HashMap<&WorkName, &Work> = HashMap::new();
        for work in known.iter().filter(|work| work.kind == WorkKind::Branch) {
            let held = newest.entry(&work.name).or_insert(work);
            if work.id > held.id {
                *held = work;
            }
        }
        let followed: HashSet<&WorkName> = known.iter().map(|work| &work.name).collect();
        tips.retain(|tip| {
            !newest.get(&tip.name).is_some_and(|work| match work.phase {
                WorkPhase::Dropped => true,
                WorkPhase::Done => ended_on(work, tip),
                _ => false,
            })
        });
        tips.sort_by_key(|tip| (!followed.contains(&tip.name), tip.name.clone()));
        Ok((tips, known))
    }

    /// How many misses in a row end a work for this listing. The counts start again when the kind
    /// of the listing (empty or not) changes, so misses of one kind never add to the other's.
    fn misses_needed(&mut self, tips: &[RemoteTip]) -> u32 {
        let empty = tips.is_empty();
        if empty != self.last_was_empty {
            self.missing.clear();
            self.last_was_empty = empty;
        }
        if empty {
            WORK_MISSES_EMPTY_LISTING
        } else {
            WORK_MISSES_TO_END
        }
    }

    /// Ends the works whose branch the remote no longer lists. A branch that is gone was merged or
    /// deleted, and the remote does not tell which; the listing must miss it in several polls in
    /// a row, so one odd answer ends nothing. An empty listing is more often a fault of the
    /// remote than the end of every branch, so then more polls in a row are needed. Returns how
    /// many works ended.
    fn end_vanished(
        &mut self,
        ports: PollPorts<'_>,
        (project, now): (ProjectId, Timestamp),
        (known, tips): (&[Work], &[RemoteTip]),
    ) -> Result<u32, CodedError> {
        let listed: HashSet<&WorkName> = tips.iter().map(|tip| &tip.name).collect();
        let needed = self.misses_needed(tips);
        let mut counted: HashMap<WorkId, u32> = HashMap::new();
        let mut ended = u32::MIN;
        for work in known
            .iter()
            .filter(|work| work.kind == WorkKind::Branch && !work.phase.is_ended())
            .filter(|work| !listed.contains(&work.name))
        {
            let misses = self.missing.get(&work.id).copied().unwrap_or_default();
            let misses = misses.saturating_add(1);
            if misses < needed {
                counted.insert(work.id, misses);
                continue;
            }
            if let Some(commit) = self.tip_it_ended_on(ports.store, project, work)? {
                ports.store.set_end_commit(project, work.id, &commit, now)?;
            }
            ports
                .store
                .set_phase(project, work.id, WorkPhase::Done, now)?;
            self.seen.remove(&work.id);
            self.refused.remove(&work.id);
            ended = ended.saturating_add(1);
        }
        self.missing = counted;
        Ok(ended)
    }

    /// The tip a work ended on: the tip this poller fetched last, or, if the program started since,
    /// the newest state of the work that is not its fork state; `None` if neither is known.
    fn tip_it_ended_on(
        &self,
        store: &dyn WorkStore,
        project: ProjectId,
        work: &Work,
    ) -> Result<Option<CommitHash>, CodedError> {
        if let Some(seen) = self.seen.get(&work.id) {
            return Ok(CommitHash::new(seen.clone()).ok());
        }
        Ok(store
            .work_scans(project, work.id)?
            .into_iter()
            .filter_map(|entry| entry.commit)
            .find(|commit| Some(commit) != work.fork_commit.as_ref()))
    }

    /// Follows the branch and fetches its tip if it moved; the work if it was fetched.
    fn follow(
        &mut self,
        ports: PollPorts<'_>,
        (project, now, cancel): (ProjectId, Timestamp, &CancelToken),
        config: &WorkConfig,
        tip: &RemoteTip,
    ) -> Result<Option<WorkId>, CodedError> {
        let mut work = ports
            .store
            .follow_work(project, WorkKind::Branch, &tip.name, now)?;
        // A branch that came back after its work was done with another tip is a new work.
        if work.phase == WorkPhase::Done && !ended_on(&work, tip) {
            work = ports
                .store
                .renew_work(project, WorkKind::Branch, &tip.name, now)?;
        }
        let unchanged = self.seen.get(&work.id) == Some(&tip.commit);
        let refused = self.refused.get(&work.id) == Some(&tip.commit);
        if work.phase.is_ended() || unchanged || refused {
            return Ok(None);
        }
        let target = FetchTarget {
            work: work.id,
            name: &tip.name,
        };
        if let Err(failure) = ports
            .remote
            .fetch_tip(project, target, fetch_limits(config), cancel)
        {
            if fails_alone(failure.code()) {
                self.refused.insert(work.id, tip.commit.clone());
            }
            return Err(failure);
        }
        self.refused.remove(&work.id);
        self.seen.insert(work.id, tip.commit.clone());
        Ok(Some(work.id))
    }
}

/// Whether the work ended on this tip.
fn ended_on(work: &Work, tip: &RemoteTip) -> bool {
    work.end_commit
        .as_ref()
        .is_some_and(|commit| commit.as_str() == tip.commit)
}

/// Whether a failure belongs to one branch alone, so the poll goes on with the others.
const fn fails_alone(code: ErrorCode) -> bool {
    matches!(
        code,
        ErrorCode::WorkFetchOverLimit | ErrorCode::WorkBranchNotOnRemote
    )
}

fn list_limits(config: &WorkConfig) -> ListLimits {
    ListLimits {
        max_refs: config.max_refs,
        max_bytes: config.max_ref_list_bytes,
        seconds: u64::from(config.fetch_seconds),
    }
}

fn fetch_limits(config: &WorkConfig) -> FetchLimits {
    FetchLimits {
        depth: config.fetch_depth,
        max_bytes: config.fetch_max_bytes,
        seconds: u64::from(config.fetch_seconds),
    }
}

#[cfg(test)]
#[path = "work_source_tests.rs"]
mod tests;
