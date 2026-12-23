//! `check_rules`.

use codeskimr_application::access;
use codeskimr_application::rules::{Outcome, Place, Ring, RuleKind, Violation};
use codeskimr_codes::ErrorCode;
use codeskimr_domain::Principal;
use serde::Serialize;
use serde_json::Value;

use super::architecture::{UnresolvedUses, unresolved};
use super::{PageWindow, SnapshotInfo, Tools, to_json};
use crate::args::RulesArgs;
use crate::consts::{
    LINE_OFFSET, READ_TOOL_PERMISSION, RULE_CYCLES, RULE_FORBID, RULE_LAYERS, RULE_PUBLIC_API,
};
use crate::error::{CodeReport, McpError};

#[derive(Serialize)]
struct PlaceRow {
    path: String,
    line: u32,
    column: u32,
}

#[derive(Serialize)]
struct ViolationRow {
    code: &'static str,
    /// The symbol that refers.
    from: String,
    /// The symbol it must not reach.
    to: String,
    /// Whether the held state has it already: an old burden.
    old: bool,
    places: Vec<PlaceRow>,
    /// For a cycle: the ring. `from` and `to` are then the ends of its weakest edge, and the
    /// places are the references of that edge.
    #[serde(skip_serializing_if = "Option::is_none")]
    ring: Option<RingRow>,
}

#[derive(Serialize)]
struct RingRow {
    /// Every module of the ring, sorted.
    modules: Vec<String>,
    /// A way round the ring, starting with the weakest edge and ending where it starts.
    chain: Vec<String>,
    /// How many references the weakest edge has.
    weakest_count: u32,
    /// Over how many edges the ring is resolved.
    resolution_edges: usize,
}

#[derive(Serialize)]
struct RuleRow {
    id: String,
    /// `cycles`, `forbid` or `public_api`.
    kind: &'static str,
    /// How many violations the rule has, old ones included.
    total: usize,
    /// How many of them are new.
    new: usize,
    violations: Vec<ViolationRow>,
}

/// How much the rules looked at and what they left out (ADR 0140).
#[derive(Serialize)]
struct CoverageRow {
    /// Certain references the rules judged.
    checked: u64,
    /// References left out because the resolver was not sure about them.
    uncertain: u64,
    /// Pairs of symbols among them that would break a rule if they were certain.
    possible: usize,
    /// Places with several candidate targets of which one is allowed: not counted as possible
    /// (ADR 0148).
    narrowed: u64,
}

#[derive(Serialize)]
struct Answer {
    snapshot: SnapshotInfo,
    /// The day the state was held; `None` if it never was.
    held_on: Option<String>,
    /// Violations the held state has.
    old: usize,
    /// Violations it does not have: the number that fails the CI.
    new: usize,
    /// Held violations that are gone.
    resolved: usize,
    /// The `offset` of the next page of the `violations` of every rule; nothing if every list ends.
    next_offset: Option<usize>,
    rules: Vec<RuleRow>,
    /// What `rules` did not check, and the rules again over the uncertain references: they never
    /// fail the CI and are not held.
    coverage: CoverageRow,
    possible: Vec<RuleRow>,
    /// The packages of the workspace whose imports name no symbol: layer rules see them as
    /// dependencies on the package as a whole (ADR 0136); absent when there are none.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    unresolved_uses: Vec<UnresolvedUses>,
    notice: Option<CodeReport>,
}

fn place(place: &Place) -> PlaceRow {
    PlaceRow {
        path: place.path.as_str().to_owned(),
        line: place.span.start().line + LINE_OFFSET,
        column: place.span.start().column + LINE_OFFSET,
    }
}

fn ring(ring: &Ring) -> RingRow {
    let names =
        |list: &[codeskimr_domain::QualifiedName]| list.iter().map(ToString::to_string).collect();
    RingRow {
        modules: names(&ring.modules),
        chain: names(&ring.chain),
        weakest_count: ring.weakest_count,
        resolution_edges: ring.resolution_edges,
    }
}

fn violation(violation: &Violation) -> ViolationRow {
    ViolationRow {
        code: ErrorCode::RuleViolation.id(),
        from: violation.from.to_string(),
        to: violation.to.to_string(),
        old: violation.old,
        places: violation.places.iter().map(place).collect(),
        ring: violation.ring.as_ref().map(ring),
    }
}

const fn kind_label(kind: RuleKind) -> &'static str {
    match kind {
        RuleKind::Layers => RULE_LAYERS,
        RuleKind::Cycles => RULE_CYCLES,
        RuleKind::Forbid => RULE_FORBID,
        RuleKind::PublicApi => RULE_PUBLIC_API,
    }
}

fn rule(outcome: &Outcome, window: PageWindow) -> RuleRow {
    RuleRow {
        id: outcome.id.clone(),
        kind: kind_label(outcome.kind),
        total: outcome.violations.len(),
        new: outcome.new_violations(),
        violations: outcome
            .violations
            .iter()
            .skip(window.offset)
            .take(window.limit)
            .map(violation)
            .collect(),
    }
}

/// The `offset` of the next page, if the violations of any rule go on.
fn next_page(outcomes: &[Outcome], window: PageWindow) -> Option<usize> {
    outcomes
        .iter()
        .filter_map(|outcome| window.next_offset(outcome.violations.len()))
        .min()
}

impl Tools {
    /// Judges the architecture rules of the project file against the newest scan, with the held
    /// state of old violations (ADR 0104). Reads the scan, not the files as they are now.
    ///
    /// # Errors
    /// `AUTH-401` if the principal may not read, `MCP-201` and `MCP-203` for the project,
    /// `CFG-101` / `CFG-102` if the project file or the held state is invalid, or the code of a
    /// failing port.
    pub fn check_rules(&self, principal: &Principal, args: &RulesArgs) -> Result<Value, McpError> {
        access::require(principal, READ_TOOL_PERMISSION)?;
        let scope = self.scope(args.project)?;
        let window = self.list_window(args.offset, args.limit);
        let report = self
            .rules_checks()
            .check(&scope.project, scope.snapshot.id)?;
        let coverage = report.coverage.unwrap_or_default();
        let next_offset = next_page(&report.outcomes, window);
        to_json(&Answer {
            snapshot: scope.info.clone(),
            held_on: report.held_on.clone(),
            old: report.old_burdens(),
            new: report.new_violations(),
            resolved: report.resolved.len(),
            rules: report
                .outcomes
                .iter()
                .map(|outcome| rule(outcome, window))
                .collect(),
            coverage: CoverageRow {
                checked: coverage.checked,
                uncertain: coverage.uncertain,
                possible: coverage.possible,
                narrowed: coverage.narrowed,
            },
            possible: report
                .possible
                .iter()
                .map(|outcome| rule(outcome, window))
                .collect(),
            unresolved_uses: unresolved(
                &scope.project,
                self.index().crate_uses(scope.snapshot.id)?,
            ),
            next_offset,
            notice: window.notice(next_offset, None),
        })
    }
}
