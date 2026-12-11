//! Change coupling (ADR 0220): files that change in the same scans. The source is the history of
//! `file_trend` (ADR 0194), so "changed together" means "had other content in the same scan"; Git
//! is not read and one scan may bundle several commits.

use std::collections::{BTreeMap, BTreeSet, HashMap};

use serde::Serialize;

use codeskimr_domain::ProjectId;

use crate::error::CodedError;
use crate::ports::{CodeIndex, FileEdge, FileHistory, ReferencePlaces, ScanChange};

/// The percent base of the coupling.
const PERCENT: u32 = 100;
/// How many shared scans a pair names in its detail.
const RECENT_SCANS: usize = 3;

/// Scans read if the caller names no window.
pub const WINDOW: u32 = 100;
/// Most scans read, whatever the caller asks for.
pub const WINDOW_MAX: u32 = 300;
/// Shared scans a pair needs if the caller names no minimum.
pub const MIN_SHARED: u32 = 5;
/// Scans with more changed files than this are skipped if the caller names no limit.
pub const MAX_FILES: u32 = 30;
/// Pairs of the answer if the caller names no limit.
pub const LIMIT: u32 = 200;
/// Most pairs of the answer, whatever the caller asks for.
pub const LIMIT_MAX: u32 = 1000;

/// No scan with more changed files than this is read, whatever the caller asks for: the pairs of
/// a scan grow with the square of its files.
pub const HARD_MAX_FILES: u32 = 100;

/// What a caller asks for; every value left out takes its default.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct CouplingAsk {
    /// The number of last scans to read.
    pub window: Option<u32>,
    /// Shared scans a pair needs at least.
    pub min_shared: Option<u32>,
    /// Scans with more changed files are skipped; zero keeps all.
    pub max_files: Option<u32>,
    /// Skip scans made by another program version than the scan before (default: yes).
    pub skip_updates: Option<bool>,
    /// Only pairs without a dependency in the code.
    pub only_hidden: bool,
    /// Most pairs of the answer.
    pub limit: Option<u32>,
}

impl CouplingAsk {
    fn scope(&self) -> CouplingScope {
        CouplingScope {
            min_shared: self.min_shared.unwrap_or(MIN_SHARED).max(1),
            max_files: self.max_files.unwrap_or(MAX_FILES),
            skip_updates: self.skip_updates.unwrap_or(true),
            only_hidden: self.only_hidden,
            limit: usize::try_from(self.limit.unwrap_or(LIMIT).min(LIMIT_MAX))
                .unwrap_or(usize::MAX),
        }
    }
}

/// What counts as coupled and which scans are read.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CouplingScope {
    /// A pair needs at least this many shared scans.
    pub min_shared: u32,
    /// A scan in which more files changed is skipped (mass edit); zero or more than
    /// [`HARD_MAX_FILES`] means that limit.
    pub max_files: u32,
    /// Scans made by another version of the program than the one before are skipped.
    pub skip_updates: bool,
    /// Only pairs without a dependency in the code.
    pub only_hidden: bool,
    /// Most pairs of the answer.
    pub limit: usize,
}

/// One shared scan of a pair.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct SharedScan {
    /// The time of the scan, seconds since the epoch.
    pub created: i64,
    /// How many files changed in that scan.
    pub changed: u32,
}

/// Two files that changed in the same scans.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct CoupledPair {
    /// Path of the first file (the smaller path).
    pub a: String,
    /// Path of the second file.
    pub b: String,
    /// In how many scans both changed.
    pub shared: u32,
    /// In how many scans the first changed.
    pub changes_a: u32,
    /// In how many scans the second changed.
    pub changes_b: u32,
    /// Share of the scans of the less changed file in which the other changed too, in percent.
    pub coupling: u32,
    /// No certain reference between the two files in either direction.
    pub hidden: bool,
    /// The time of the last shared scan, seconds since the epoch.
    pub last: i64,
    /// The newest shared scans, newest first.
    pub recent: Vec<SharedScan>,
}

/// The pairs and what was read.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
pub struct CouplingReport {
    /// Scans that were counted.
    pub scans: u32,
    /// Scans that were skipped as mass edits or as made after an update.
    pub skipped: u32,
    /// All pairs that reach the minimum, before the filter for hidden pairs and the limit.
    pub total: u32,
    /// Of them the pairs without a dependency in the code.
    pub hidden: u32,
    /// The pairs, the most coupled first.
    pub pairs: Vec<CoupledPair>,
}

#[derive(Default)]
struct Tally {
    shared: u32,
    last: i64,
    recent: Vec<SharedScan>,
}

/// Finds the pairs of files that changed together, most coupled first.
#[must_use]
pub fn change_coupling(
    scans: &[ScanChange],
    edges: &[FileEdge],
    scope: &CouplingScope,
) -> CouplingReport {
    let mut report = CouplingReport::default();
    let mut changes: HashMap<&str, u32> = HashMap::new();
    let mut pairs: BTreeMap<(&str, &str), Tally> = BTreeMap::new();
    for scan in scans {
        if skipped(scan, scope) {
            report.skipped += 1;
            continue;
        }
        report.scans += 1;
        let files: BTreeSet<&str> = scan.paths.iter().map(String::as_str).collect();
        for path in &files {
            *changes.entry(path).or_default() += 1;
        }
        tally_pairs(&files, scan, &mut pairs);
    }
    let linked = linked_pairs(edges);
    let mut found: Vec<CoupledPair> = pairs
        .into_iter()
        .filter(|(_, tally)| tally.shared >= scope.min_shared)
        .map(|((a, b), tally)| pair_of(a, b, tally, &changes, &linked))
        .collect();
    report.total = count(found.len());
    report.hidden = count(found.iter().filter(|pair| pair.hidden).count());
    if scope.only_hidden {
        found.retain(|pair| pair.hidden);
    }
    found.sort_by(|x, y| {
        (y.coupling, y.shared, &x.a, &x.b).cmp(&(x.coupling, x.shared, &y.a, &y.b))
    });
    found.truncate(scope.limit);
    report.pairs = found;
    report
}

fn skipped(scan: &ScanChange, scope: &CouplingScope) -> bool {
    let most = match scope.max_files {
        0 => HARD_MAX_FILES,
        asked => asked.min(HARD_MAX_FILES),
    };
    scan.changed > most || (scope.skip_updates && scan.after_update)
}

fn tally_pairs<'a>(
    files: &BTreeSet<&'a str>,
    scan: &ScanChange,
    pairs: &mut BTreeMap<(&'a str, &'a str), Tally>,
) {
    let list: Vec<&str> = files.iter().copied().collect();
    for (at, a) in list.iter().enumerate() {
        for b in list.iter().skip(at + 1) {
            let tally = pairs.entry((a, b)).or_default();
            tally.shared += 1;
            tally.last = tally.last.max(scan.created);
            keep_newest(
                &mut tally.recent,
                SharedScan {
                    created: scan.created,
                    changed: scan.changed,
                },
            );
        }
    }
}

/// Adds a scan to the newest ones of a pair and drops the oldest beyond the limit, so the list
/// never grows with the scans.
fn keep_newest(recent: &mut Vec<SharedScan>, scan: SharedScan) {
    recent.push(scan);
    recent.sort_by_key(|each| std::cmp::Reverse(each.created));
    recent.truncate(RECENT_SCANS);
}

fn pair_of(
    a: &str,
    b: &str,
    tally: Tally,
    changes: &HashMap<&str, u32>,
    linked: &BTreeSet<(&str, &str)>,
) -> CoupledPair {
    let changes_a = changes.get(a).copied().unwrap_or_default();
    let changes_b = changes.get(b).copied().unwrap_or_default();
    let base = changes_a.min(changes_b).max(1);
    CoupledPair {
        a: a.to_owned(),
        b: b.to_owned(),
        shared: tally.shared,
        changes_a,
        changes_b,
        coupling: (tally.shared * PERCENT / base).min(PERCENT),
        hidden: !linked.contains(&(a, b)),
        last: tally.last,
        recent: tally.recent,
    }
}

/// The pairs with a reference in either direction, the smaller path first.
fn linked_pairs(edges: &[FileEdge]) -> BTreeSet<(&str, &str)> {
    edges
        .iter()
        .map(|edge| {
            let (from, to) = (edge.from.as_str(), edge.to.as_str());
            if from <= to { (from, to) } else { (to, from) }
        })
        .collect()
}

fn count(len: usize) -> u32 {
    u32::try_from(len).unwrap_or(u32::MAX)
}

/// The change coupling of a project: the scans of its history against the file dependencies of
/// its newest snapshot.
///
/// # Errors
/// `PRJ-201` for an unknown project, otherwise a coded failure of the `STO` group.
pub fn coupling_of(
    (history, index, places): (&dyn FileHistory, &dyn CodeIndex, &dyn ReferencePlaces),
    project: ProjectId,
    ask: &CouplingAsk,
) -> Result<CouplingReport, CodedError> {
    let window = ask.window.unwrap_or(WINDOW).clamp(1, WINDOW_MAX);
    let scans = history.scan_changes(project, window)?;
    let edges = match index.latest_snapshot(project)? {
        Some(snapshot) => places.file_edges(snapshot.id)?,
        None => Vec::new(),
    };
    Ok(change_coupling(&scans, &edges, &ask.scope()))
}
