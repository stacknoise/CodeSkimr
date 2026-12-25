//! `verify_change`: the check after a change in one answer (ADR 0235). It scans the changed files
//! (for a caller who may scan), compares the new snapshot with the one before it and puts the
//! rest of the checks next to each other as a checklist: usages, critical symbols, rules, the
//! convention check and the tests that reach the changed code. It writes nothing but the scan.

use std::collections::BTreeSet;

use codeskimr_application::access;
use codeskimr_application::ports::SymbolKey;
use codeskimr_codes::{Coded, ErrorCode};
use codeskimr_domain::{Principal, SymbolId};
use serde::{Deserialize, Serialize};
use serde_json::Value;

use super::verify_attention::{Attention, RiskView};
use super::{RefreshReport, Scope, SnapshotInfo, Tools, to_json, truncation_notice};
use crate::args::{ConventionsArgs, DiffArgs, RulesArgs, VerifyArgs};
use crate::consts::{
    ANSWER_NEXT_OFFSET, CHECK_CONVENTIONS, CHECK_CRITICAL, CHECK_DONE, CHECK_OPEN, CHECK_RULES,
    CHECK_SNAPSHOT, CHECK_TESTS, CHECK_UNKNOWN, CHECK_USAGES, READ_TOOL_PERMISSION,
    USAGE_NOT_TOUCHED, VERIFY_MAX_PAGES, VERIFY_MAX_TEST_SYMBOLS, VERIFY_NOTE,
    VERIFY_TESTS_PER_SYMBOL,
};
use crate::error::{CodeReport, McpError};

/// A list of the comparison as the answer of `impact_of_diff` writes it.
#[derive(Debug, Default, Deserialize)]
struct ListView<T> {
    #[serde(default = "Vec::new")]
    items: Vec<T>,
    #[serde(default)]
    total: usize,
}

#[derive(Debug, Default, Deserialize)]
struct SymbolView {
    #[serde(default)]
    id: u64,
    #[serde(default)]
    qualified_name: String,
    #[serde(default)]
    path: String,
}

#[derive(Debug, Default, Deserialize)]
struct MatchedView {
    #[serde(default)]
    target: SymbolView,
}

#[derive(Debug, Default, Deserialize)]
struct HolderView {
    #[serde(default)]
    qualified_name: String,
}

#[derive(Debug, Default, Deserialize)]
struct UsageView {
    #[serde(default)]
    from: HolderView,
    #[serde(default)]
    path: String,
    #[serde(default)]
    line: u32,
    #[serde(default)]
    confidence: String,
    #[serde(default)]
    status: String,
}

#[derive(Debug, Default, Deserialize)]
struct ImpactView {
    #[serde(default)]
    symbol: SymbolView,
    #[serde(default)]
    cause: String,
    #[serde(default)]
    usages: ListView<UsageView>,
}

#[derive(Debug, Default, Deserialize)]
struct ScanView {
    #[serde(default)]
    snapshot: u64,
}

#[derive(Debug, Default, Deserialize)]
struct CriticalView {
    #[serde(default)]
    qualified_name: String,
    #[serde(default)]
    outcome: String,
}

#[derive(Debug, Default, Deserialize)]
struct EdgesView {
    #[serde(default)]
    new_violations: Vec<Value>,
    #[serde(default)]
    new_cycles: Vec<Value>,
}

/// The parts of the answer of `impact_of_diff` that the checklist reads.
#[derive(Debug, Default, Deserialize)]
struct DiffView {
    #[serde(default)]
    base: ScanView,
    #[serde(default)]
    target: ScanView,
    #[serde(default)]
    added: ListView<SymbolView>,
    #[serde(default)]
    removed: ListView<SymbolView>,
    #[serde(default)]
    changed: ListView<MatchedView>,
    #[serde(default)]
    moved: ListView<MatchedView>,
    #[serde(default)]
    critical: Vec<CriticalView>,
    #[serde(default)]
    layers: EdgesView,
    #[serde(default)]
    impact: ListView<ImpactView>,
    #[serde(default)]
    is_cut: bool,
    #[serde(default)]
    risk: Vec<RiskView>,
}

impl DiffView {
    /// The symbols of the newest scan that the change added, changed or moved.
    fn present(&self) -> Vec<&SymbolView> {
        self.added
            .items
            .iter()
            .chain(self.changed.items.iter().map(|matched| &matched.target))
            .chain(self.moved.items.iter().map(|matched| &matched.target))
            .collect()
    }

    /// The two snapshots the comparison was made between.
    fn compared(&self) -> Compared {
        Compared {
            base: self.base.snapshot,
            target: self.target.snapshot,
        }
    }

    /// The critical symbols the change touches, with what happened to each.
    fn critical_hits(&self) -> Vec<CriticalHit> {
        self.critical
            .iter()
            .map(|found| CriticalHit {
                outcome: found.outcome.clone(),
                qualified_name: found.qualified_name.clone(),
            })
            .collect()
    }

    /// How many layer edges the change adds that break the layering or close a cycle.
    fn layer_edges(&self) -> usize {
        self.layers.new_violations.len() + self.layers.new_cycles.len()
    }

    /// The files of those symbols, sorted.
    fn paths(&self) -> Vec<String> {
        self.present()
            .iter()
            .map(|symbol| symbol.path.clone())
            .collect::<BTreeSet<_>>()
            .into_iter()
            .collect()
    }
}

/// One point of the checklist.
#[derive(Debug, Serialize)]
struct Item {
    /// What the point is about (`usages_adapted`, `rules_kept`, ...).
    id: &'static str,
    /// `done`, `open` or `unknown`.
    status: &'static str,
    /// How many things are open; zero for `done` and `unknown`.
    count: usize,
}

fn item(id: &'static str, status: &'static str, count: usize) -> Item {
    Item { id, status, count }
}

/// The point that is `done` without entries and `open` with some.
fn counted(id: &'static str, count: usize) -> Item {
    let status = if count == 0 { CHECK_DONE } else { CHECK_OPEN };
    item(id, status, count)
}

/// Which two snapshots the change was read from.
#[derive(Debug, Serialize)]
struct Compared {
    base: u64,
    target: u64,
}

/// How much the change touched.
#[derive(Debug, Serialize)]
struct Changes {
    added: usize,
    removed: usize,
    changed: usize,
    moved: usize,
    /// The files of the added, changed and moved symbols, sorted.
    paths: Vec<String>,
    /// `false` if a list of the comparison was cut, so `paths` may miss files.
    complete: bool,
}

/// A critical symbol the change touches.
#[derive(Debug, Serialize)]
struct CriticalHit {
    /// `removed`, `moved` or `changed`.
    outcome: String,
    qualified_name: String,
}

/// The numbers of the comparison that the checklist counts.
struct Counts {
    open_usages: usize,
    critical: usize,
    layer_edges: usize,
}

/// A usage of a changed or removed symbol whose holder no change touched.
#[derive(Debug, Serialize)]
struct OpenUsage {
    /// The symbol that was changed or removed.
    symbol: String,
    /// `removed` or `changed`.
    cause: String,
    /// The symbol that still uses it.
    from: String,
    path: String,
    line: u32,
    /// `certain` or `probable`.
    confidence: String,
}

#[derive(Debug, Serialize)]
struct RuleHit {
    rule: String,
    from: String,
    to: String,
    path: String,
    line: u64,
}

#[derive(Debug, Serialize)]
struct RulesPart {
    /// New violations of the whole project (the number that fails the CI).
    new_total: u64,
    /// New violations with a place in a changed file.
    in_changed_files: Vec<RuleHit>,
}

#[derive(Debug, Serialize)]
struct FindingHit {
    code: String,
    severity: String,
    symbol: String,
    path: String,
    line: u64,
}

#[derive(Debug, Serialize)]
struct ConventionsPart {
    /// Findings in the changed files, the known ones of the baseline left out.
    in_changed_files: usize,
    /// The findings that lie in an added, changed or moved symbol.
    in_changed_symbols: Vec<FindingHit>,
}

/// A test that should run for the change.
#[derive(Debug, Serialize)]
struct TestToRun {
    qualified_name: String,
    path: String,
    /// The changed symbols the test reaches.
    reaches: Vec<String>,
    /// The fewest steps from the test to one of them.
    distance: u32,
    /// `true` if every reference on that way is certain.
    checked: bool,
}

#[derive(Debug, Serialize)]
struct TestsPart {
    /// The tests to run, the nearest first.
    to_run: Vec<TestToRun>,
    /// The changed symbols that no test reaches.
    not_reached: Vec<String>,
    /// How many changed symbols the tests were asked for.
    asked: usize,
    /// How many changed symbols were left out because of the fixed limit.
    left_out: usize,
}

#[derive(Debug, Serialize)]
struct Answer {
    snapshot: SnapshotInfo,
    /// What the scan before the checks did; left out if the caller got none.
    #[serde(skip_serializing_if = "Option::is_none")]
    refresh: Option<RefreshReport>,
    /// The two snapshots of the change; `None` if the project has no second snapshot.
    compared: Option<Compared>,
    checklist: Vec<Item>,
    changes: Option<Changes>,
    /// Usages of changed or removed symbols that no change touched.
    not_touched: Vec<OpenUsage>,
    /// Critical symbols the change touches, with what happened to them.
    critical: Vec<CriticalHit>,
    rules: Option<RulesPart>,
    conventions: Option<ConventionsPart>,
    tests: Option<TestsPart>,
    /// The levels of attention of the listed symbols and the ones to look at first (ADR 0291).
    attention: Option<Attention>,
    /// Why there is no comparison, if there is none.
    unavailable: Option<CodeReport>,
    note: &'static str,
    notice: Option<CodeReport>,
}

/// The parts of a paged check, page by page from the first, until a page has no
/// `next_offset`. `None` if a page cannot be read or judged, or if `VERIFY_MAX_PAGES` pages did
/// not reach the end: a part that rests on some of the pages says nothing about the rest.
fn read_pages<T>(
    mut page: impl FnMut(Option<u32>) -> Option<(Option<T>, Option<u32>)>,
) -> Option<Vec<T>> {
    let mut parts = Vec::new();
    let mut offset = None;
    for _ in 0..VERIFY_MAX_PAGES {
        let (part, next) = page(offset)?;
        parts.push(part?);
        offset = next;
        if offset.is_none() {
            break;
        }
    }
    offset.is_none().then_some(parts)
}

/// The `offset` of the next page of a paged answer, if it has one.
fn next_offset(answer: &Value) -> Option<u32> {
    answer
        .get(ANSWER_NEXT_OFFSET)
        .and_then(Value::as_u64)
        .and_then(|next| u32::try_from(next).ok())
}

/// The rules part: the new violations that have a place in one of `paths`.
fn rules_part(answer: &Value, paths: &BTreeSet<String>, limit: usize) -> RulesPart {
    let view: RulesView = serde_json::from_value(answer.clone()).unwrap_or_default();
    let hits = view
        .rules
        .iter()
        .flat_map(|rule| rule.violations.iter().map(move |found| (rule, found)))
        .filter(|(_, found)| !found.old)
        .flat_map(|(rule, found)| {
            found
                .places
                .iter()
                .filter(|place| paths.contains(&place.path))
                .take(1)
                .map(move |place| RuleHit {
                    rule: rule.id.clone(),
                    from: found.from.clone(),
                    to: found.to.clone(),
                    path: place.path.clone(),
                    line: place.line,
                })
        })
        .take(limit)
        .collect();
    RulesPart {
        new_total: view.new,
        in_changed_files: hits,
    }
}

#[derive(Debug, Default, Deserialize)]
struct RulesView {
    #[serde(default)]
    new: u64,
    #[serde(default)]
    rules: Vec<RuleView>,
}

#[derive(Debug, Default, Deserialize)]
struct RuleView {
    #[serde(default)]
    id: String,
    #[serde(default)]
    violations: Vec<RuleViolationView>,
}

#[derive(Debug, Default, Deserialize)]
struct RuleViolationView {
    #[serde(default)]
    from: String,
    #[serde(default)]
    to: String,
    #[serde(default)]
    old: bool,
    #[serde(default)]
    places: Vec<PlaceView>,
}

#[derive(Debug, Default, Deserialize)]
struct PlaceView {
    #[serde(default)]
    path: String,
    #[serde(default)]
    line: u64,
}

#[derive(Debug, Default, Deserialize)]
struct FindingsView {
    #[serde(default)]
    files_checked: u32,
    /// Files that could not be analysed.
    #[serde(default)]
    unchecked: Vec<Value>,
    /// Paths that selected no file.
    #[serde(default)]
    unmatched: Vec<Value>,
    #[serde(default)]
    total: usize,
    #[serde(default)]
    findings: Vec<FindingView>,
}

#[derive(Debug, Default, Deserialize)]
struct FindingView {
    #[serde(default)]
    code: String,
    #[serde(default)]
    severity: String,
    #[serde(default)]
    symbol: String,
    #[serde(default)]
    path: String,
    #[serde(default)]
    line: u64,
}

/// The convention part: the findings of the changed files, and those in the changed symbols.
fn conventions_part(
    answer: &Value,
    symbols: &BTreeSet<&str>,
    limit: usize,
) -> Option<ConventionsPart> {
    let view: FindingsView = serde_json::from_value(answer.clone()).unwrap_or_default();
    // A check that read no file, or not every file, says nothing about the rest.
    if view.files_checked == 0 || !view.unchecked.is_empty() || !view.unmatched.is_empty() {
        return None;
    }
    Some(ConventionsPart {
        in_changed_files: view.total,
        in_changed_symbols: view
            .findings
            .into_iter()
            .filter(|found| symbols.contains(found.symbol.as_str()))
            .take(limit)
            .map(|found| FindingHit {
                code: found.code,
                severity: found.severity,
                symbol: found.symbol,
                path: found.path,
                line: found.line,
            })
            .collect(),
    })
}

/// The usages that no change touched, in the order of the impact, cut to `limit`.
fn open_usages(view: &DiffView, limit: usize) -> (Vec<OpenUsage>, usize) {
    let all: Vec<OpenUsage> = view
        .impact
        .items
        .iter()
        .flat_map(|impact| {
            impact
                .usages
                .items
                .iter()
                .filter(|usage| usage.status == USAGE_NOT_TOUCHED)
                .map(move |usage| OpenUsage {
                    symbol: impact.symbol.qualified_name.clone(),
                    cause: impact.cause.clone(),
                    from: usage.from.qualified_name.clone(),
                    path: usage.path.clone(),
                    line: usage.line,
                    confidence: usage.confidence.clone(),
                })
        })
        .collect();
    let total = all.len();
    (all.into_iter().take(limit).collect(), total)
}

/// The place a call of `compare` failed for want of a second snapshot is no failure of the tool.
fn missing_baseline(error: &McpError) -> bool {
    error.code() == ErrorCode::SnapshotNotFound
}

/// The notice that a list was cut to `limit` entries.
fn cut_notice(limit: usize, total: usize) -> CodeReport {
    truncation_notice(u32::try_from(limit).unwrap_or(u32::MAX), Some(total))
}

/// The numbers and files of the change.
fn changes_of(view: &DiffView, paths: Vec<String>) -> Changes {
    Changes {
        added: view.added.total,
        removed: view.removed.total,
        changed: view.changed.total,
        moved: view.moved.total,
        paths,
        complete: !view.is_cut,
    }
}

/// What the checks of one call share: who asks, for which project, how long the lists are.
#[derive(Clone, Copy)]
struct Run {
    principal: Principal,
    project: Option<u64>,
    limit: usize,
}

/// The files and symbols a change touched, for the checks that look at them.
struct Touched<'a> {
    paths: &'a [String],
    names: &'a BTreeSet<&'a str>,
}

impl Tools {
    /// Checks a change after it was made: scans the changed files if the caller may scan and the
    /// folder changed, compares the newest snapshot with the one before it and answers the
    /// checklist (ADR 0235). A caller who may not scan gets the checklist of the snapshot as it
    /// is, with the point `snapshot_current` open if the files changed since.
    ///
    /// # Errors
    /// `AUTH-401` if the principal may not read, `MCP-201` for the project, `MCP-203` if it has no
    /// scan, or the code of a failing port. A project with only one snapshot is no error: the
    /// answer has no comparison and says why under `unavailable`.
    pub fn verify_change(
        &self,
        principal: &Principal,
        args: &VerifyArgs,
    ) -> Result<Value, McpError> {
        access::require(principal, READ_TOOL_PERMISSION)?;
        let refresh = self.refresh_if_stale(*principal, args.project)?;
        let scope = self.scope(args.project)?;
        let snapshot = self.snapshot_after(&scope, &refresh);
        let run = Run {
            principal: *principal,
            project: args.project,
            limit: self.list_window(None, args.limit).limit,
        };
        let mut answer = match self.compare_newest(*principal, args) {
            Ok(view) => self.checked(run, &snapshot, &view),
            Err(error) if missing_baseline(&error) => Answer {
                unavailable: Some(error.report()),
                ..Self::unchecked(&snapshot)
            },
            Err(error) => return Err(error),
        };
        answer.refresh = Some(refresh);
        answer.checklist.insert(0, snapshot_item(&snapshot));
        to_json(&answer)
    }

    /// What the answer says about the snapshot. The reading of the folder that the refresh used
    /// is older than its scan, so after a scan the folder is read afresh (the caller may scan, so
    /// this forces nothing he could not).
    fn snapshot_after(&self, scope: &Scope, refresh: &RefreshReport) -> SnapshotInfo {
        if refresh.scanned() {
            self.fresh_snapshot_info(scope.project.id, &scope.snapshot, false)
        } else {
            scope.info.clone()
        }
    }

    /// The comparison of the newest snapshot with the one before it.
    fn compare_newest(
        &self,
        principal: Principal,
        args: &VerifyArgs,
    ) -> Result<DiffView, McpError> {
        let compared = self.impact_of_diff(
            &principal,
            &DiffArgs {
                project: args.project,
                since: args.since.clone(),
                limit: args.limit,
                ..DiffArgs::default()
            },
        )?;
        Ok(serde_json::from_value(compared).unwrap_or_default())
    }

    /// The answer for a project that has nothing to compare: only the point of the snapshot.
    fn unchecked(snapshot: &SnapshotInfo) -> Answer {
        Answer {
            snapshot: snapshot.clone(),
            refresh: None,
            compared: None,
            checklist: Vec::new(),
            changes: None,
            not_touched: Vec::new(),
            critical: Vec::new(),
            rules: None,
            conventions: None,
            tests: None,
            attention: None,
            unavailable: None,
            note: VERIFY_NOTE,
            notice: None,
        }
    }

    /// The checks over the comparison `view`.
    fn checked(&self, run: Run, snapshot: &SnapshotInfo, view: &DiffView) -> Answer {
        let paths = view.paths();
        let names: BTreeSet<&str> = view
            .present()
            .iter()
            .map(|symbol| symbol.qualified_name.as_str())
            .collect();
        let touched = Touched {
            paths: &paths,
            names: &names,
        };
        let (not_touched, open_total) = open_usages(view, run.limit);
        let rules = self.rules_of(run, &touched);
        let conventions = self.conventions_of(run, &touched);
        let tests = self.tests_of(run, view);
        let critical = view.critical_hits();
        let counts = Counts {
            open_usages: open_total,
            critical: critical.len(),
            layer_edges: view.layer_edges(),
        };
        let checklist = checklist_of(&counts, (&rules, &conventions, &tests));
        let cut = view.is_cut || open_total > not_touched.len();
        Answer {
            compared: Some(view.compared()),
            checklist,
            changes: Some(changes_of(view, paths.clone())),
            not_touched,
            critical,
            rules,
            conventions,
            tests,
            attention: Attention::of(&view.risk, run.limit),
            notice: cut.then(|| cut_notice(run.limit, open_total)),
            ..Self::unchecked(snapshot)
        }
    }

    /// The new rule violations in the changed files; `None` if the rules cannot be judged. Every
    /// page of the check is read, so a violation beyond the first page is not missed.
    fn rules_of(&self, run: Run, touched: &Touched<'_>) -> Option<RulesPart> {
        let paths: BTreeSet<String> = touched.paths.iter().cloned().collect();
        let parts = read_pages(|offset| {
            let args = RulesArgs {
                project: run.project,
                limit: Some(self.max_limit()),
                offset,
            };
            let answer = self.check_rules(&run.principal, &args).ok()?;
            Some((
                Some(rules_part(&answer, &paths, run.limit)),
                next_offset(&answer),
            ))
        })?;
        let new_total = parts.first().map_or(0, |part| part.new_total);
        let hits = parts.into_iter().flat_map(|part| part.in_changed_files);
        Some(RulesPart {
            new_total,
            in_changed_files: hits.take(run.limit).collect(),
        })
    }

    /// The findings of the convention check in the changed files; `None` if the check cannot run
    /// (a project that is no local folder, a path that selects no file) and nothing to check if no
    /// file changed. Every page of the check is read.
    fn conventions_of(&self, run: Run, touched: &Touched<'_>) -> Option<ConventionsPart> {
        if touched.paths.is_empty() {
            return Some(ConventionsPart {
                in_changed_files: 0,
                in_changed_symbols: Vec::new(),
            });
        }
        let parts = read_pages(|offset| {
            let args = ConventionsArgs {
                paths: Some(touched.paths.to_vec()),
                project: run.project,
                limit: Some(self.max_limit()),
                offset,
                include_known: None,
            };
            let answer = self.check_conventions(&run.principal, &args).ok()?;
            Some((
                conventions_part(&answer, touched.names, run.limit),
                next_offset(&answer),
            ))
        })?;
        let in_changed_files = parts.first().map_or(0, |part| part.in_changed_files);
        let findings = parts.into_iter().flat_map(|part| part.in_changed_symbols);
        Some(ConventionsPart {
            in_changed_files,
            in_changed_symbols: findings.take(run.limit).collect(),
        })
    }

    /// The tests that reach the added, changed and moved callables that are no test themselves;
    /// `None` if the reach cannot be read.
    fn tests_of(&self, run: Run, view: &DiffView) -> Option<TestsPart> {
        let scope = self.scope(run.project).ok()?;
        let callables: Vec<&SymbolView> = view
            .present()
            .into_iter()
            .filter(|symbol| self.is_code_under_test(scope.snapshot.id, symbol.id))
            .collect();
        let mut to_run: Vec<TestToRun> = Vec::new();
        let mut not_reached = Vec::new();
        for symbol in callables.iter().take(VERIFY_MAX_TEST_SYMBOLS) {
            let (_, hits) = self
                .test_reach()
                .tests_for(
                    scope.snapshot.id,
                    SymbolId::new(symbol.id),
                    (false, VERIFY_TESTS_PER_SYMBOL),
                )
                .ok()?;
            if hits.is_empty() {
                not_reached.push(symbol.qualified_name.clone());
            }
            for hit in hits {
                merge_test(&mut to_run, &hit, &symbol.qualified_name);
            }
        }
        to_run.sort_by_key(|test| test.distance);
        let asked = callables.len().min(VERIFY_MAX_TEST_SYMBOLS);
        Some(TestsPart {
            to_run,
            not_reached,
            asked,
            left_out: callables.len() - asked,
        })
    }

    /// Whether the symbol is a function, method or constructor that is not marked as test code.
    fn is_code_under_test(&self, snapshot: codeskimr_domain::SnapshotId, id: u64) -> bool {
        self.index()
            .symbol(snapshot, &SymbolKey::Id(SymbolId::new(id)))
            .ok()
            .flatten()
            .is_some_and(|found| found.symbol.kind.is_callable() && !found.symbol.is_test)
    }
}

/// Adds a hit to the tests to run, or the symbol it reaches to the test that is there.
fn merge_test(
    to_run: &mut Vec<TestToRun>,
    hit: &codeskimr_application::ports::TestHit,
    reached: &str,
) {
    let name = hit.qualified_name.as_str();
    if let Some(known) = to_run.iter_mut().find(|test| test.qualified_name == name) {
        known.reaches.push(reached.to_owned());
        known.distance = known.distance.min(hit.distance);
        known.checked &= hit.checked;
        return;
    }
    to_run.push(TestToRun {
        qualified_name: name.to_owned(),
        path: hit.path.as_str().to_owned(),
        reaches: vec![reached.to_owned()],
        distance: hit.distance,
        checked: hit.checked,
    });
}

/// The point of the snapshot: current, stale, or not to tell.
fn snapshot_item(snapshot: &SnapshotInfo) -> Item {
    match snapshot.stale {
        Some(false) => item(CHECK_SNAPSHOT, CHECK_DONE, 0),
        Some(true) => item(
            CHECK_SNAPSHOT,
            CHECK_OPEN,
            snapshot.changed_files.len()
                + usize::try_from(snapshot.changed_more.unwrap_or_default()).unwrap_or(usize::MAX),
        ),
        None => item(CHECK_SNAPSHOT, CHECK_UNKNOWN, 0),
    }
}

/// The points after the snapshot, from the numbers of the comparison (`open usages`, `critical
/// symbols`, `new layer edges`) and the three parts that may be missing.
fn checklist_of(
    counts: &Counts,
    (rules, conventions, tests): (
        &Option<RulesPart>,
        &Option<ConventionsPart>,
        &Option<TestsPart>,
    ),
) -> Vec<Item> {
    let rule_count = rules.as_ref().map(|part| part.in_changed_files.len());
    vec![
        counted(CHECK_USAGES, counts.open_usages),
        counted(CHECK_CRITICAL, counts.critical),
        rule_count.map_or_else(
            || item(CHECK_RULES, CHECK_UNKNOWN, 0),
            |count| counted(CHECK_RULES, count + counts.layer_edges),
        ),
        conventions.as_ref().map_or_else(
            || item(CHECK_CONVENTIONS, CHECK_UNKNOWN, 0),
            |part| counted(CHECK_CONVENTIONS, part.in_changed_symbols.len()),
        ),
        tests.as_ref().map_or_else(
            || item(CHECK_TESTS, CHECK_UNKNOWN, 0),
            |part| counted(CHECK_TESTS, part.not_reached.len()),
        ),
    ]
}

#[cfg(test)]
#[path = "verify_tests.rs"]
mod tests;
