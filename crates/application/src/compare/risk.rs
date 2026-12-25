//! The level of attention of every listed symbol of a comparison (ADR 0291).
//!
//! The use case only gathers the facts the comparison already holds (critical marks, the reasons of
//! a change, the usages that no change touches) and hands them to the pure rules of the domain.
//! The hotspots of the files are read once per newest snapshot, the complexity once per pair of
//! scans, the symbols no test reaches once per newest target. Facts that need more reads (layers per
//! symbol, new findings) are not read yet, so their reasons do not appear. Without the impact only the critical marks can make a symbol high, because the
//! usages are not known.

use std::collections::{HashMap, HashSet};
use std::sync::Arc;

use codeskimr_domain::{
    ChangeReason, Matched, RiskAssessment, RiskFact, RiskInput, RiskRules, SymbolFact, SymbolId,
    SymbolIdentity, assess,
};

use super::findings;
use super::report::{ScanComparison, SymbolImpact};
use crate::ports::FindingPlace;

/// The list a symbol is in.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum RiskCause {
    /// Only the target has it.
    Added,
    /// Only the base has it.
    Removed,
    /// It differs in place.
    Changed,
    /// It is in another file.
    Moved,
}

/// One listed symbol with its level and reasons.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RiskedSymbol {
    /// The symbol as it is listed: the target one, the base one for a removed symbol.
    pub symbol: SymbolFact,
    /// The list it is in.
    pub cause: RiskCause,
    /// Whether the usages were read where they matter: false for a removed symbol or a changed
    /// interface that the impact did not read (no impact asked, the list was cut or filtered). The
    /// level may then be too low, because open usages are not known.
    pub usages_read: bool,
    /// The level and the reasons.
    pub assessment: RiskAssessment,
}

/// What the level is judged by besides the comparison itself.
pub(super) struct Judging<'a> {
    /// The thresholds.
    pub rules: &'a RiskRules,
    /// The files that are hotspots.
    pub hot: &'a HashSet<String>,
    /// The symbols that got noticeably more complex or are too complex.
    pub complex: &'a HashSet<SymbolIdentity>,
    /// The symbols no test reaches in the newest target; `None` if the reach is not known.
    pub unreached: Option<&'a HashSet<SymbolId>>,
    /// The symbols of the newest target that carry a new layer violation or cycle.
    pub breakers: &'a HashSet<SymbolId>,
    /// The places of the findings that the baseline does not hold; `None` if not checked.
    pub findings: Option<&'a HashSet<FindingPlace>>,
    /// The symbols that only an older target snapshot has: their ids belong to that snapshot, not
    /// to the one the reach was read for.
    pub older: &'a HashSet<SymbolIdentity>,
}

/// The facts the level is judged by, read for one comparison (kept alive while it is judged).
pub(super) struct RiskSources {
    /// The files that are hotspots.
    pub hot: Arc<HashSet<String>>,
    /// The symbols that got noticeably more complex or are too complex.
    pub complex: Arc<HashSet<SymbolIdentity>>,
    /// The symbols no test reaches; `None` if the reach is not known.
    pub unreached: Option<Arc<HashSet<SymbolId>>>,
    /// The symbols of the newest target that carry a new layer violation or cycle.
    pub breakers: Arc<HashSet<SymbolId>>,
    /// The places of the findings that the baseline does not hold; `None` if not checked.
    pub findings: Option<Arc<HashSet<FindingPlace>>>,
}

impl RiskSources {
    /// The facts and the thresholds as the rules take them.
    pub(super) fn judging<'a>(
        &'a self,
        rules: &'a RiskRules,
        older: &'a HashSet<SymbolIdentity>,
    ) -> Judging<'a> {
        Judging {
            rules,
            hot: &self.hot,
            complex: &self.complex,
            unreached: self.unreached.as_deref(),
            breakers: &self.breakers,
            findings: self.findings.as_deref(),
            older,
        }
    }
}

/// What the comparison knows besides the symbol itself.
struct Known<'a> {
    hot: &'a HashSet<String>,
    complex: &'a HashSet<SymbolIdentity>,
    unreached: Option<&'a HashSet<SymbolId>>,
    breakers: &'a HashSet<SymbolId>,
    findings: Option<&'a HashSet<FindingPlace>>,
    older: &'a HashSet<SymbolIdentity>,
    critical: HashSet<SymbolIdentity>,
    impact: HashMap<SymbolId, &'a SymbolImpact>,
}

impl<'a> Known<'a> {
    fn of(comparison: &'a ScanComparison, judging: &Judging<'a>) -> Self {
        let impact = comparison
            .impact
            .iter()
            .flat_map(|impact| &impact.symbols.items);
        Self {
            hot: judging.hot,
            complex: judging.complex,
            unreached: judging.unreached,
            breakers: judging.breakers,
            findings: judging.findings,
            older: judging.older,
            critical: comparison
                .critical
                .iter()
                .map(|change| SymbolIdentity {
                    kind: change.kind,
                    name: change.name.clone(),
                    parameters: change.parameters.clone(),
                })
                .collect(),
            impact: impact.map(|one| (one.subject.symbol.id, one)).collect(),
        }
    }

    fn is_hot(&self, symbol: &SymbolFact) -> bool {
        self.hot.contains(symbol.path.as_str())
    }

    fn is_complex(&self, symbol: &SymbolFact) -> bool {
        self.complex.contains(&symbol.identity())
    }

    /// Whether the counted reach says that no test reaches the symbol. The reach is read for the newest
    /// target; the id of a symbol that only an older target has means another symbol there.
    fn is_untested(&self, symbol: &SymbolFact) -> bool {
        self.unreached
            .is_some_and(|ids| ids.contains(&symbol.id) && !self.older.contains(&symbol.identity()))
    }

    /// Whether the symbol refers into a layer that a new violation or cycle names. Like the reach,
    /// the ids are those of the newest target.
    fn breaks_layers(&self, symbol: &SymbolFact) -> bool {
        self.breakers.contains(&symbol.id) && !self.older.contains(&symbol.identity())
    }

    /// Whether the symbol has a finding of the convention check that the baseline does not hold.
    fn has_new_finding(&self, symbol: &SymbolFact) -> bool {
        self.findings
            .is_some_and(|places| places.contains(&findings::place_of(symbol)))
    }

    fn is_critical(&self, symbol: &SymbolFact) -> bool {
        self.critical.contains(&symbol.identity())
    }

    /// How many listed usages of the base symbol no change touches, and how many usages there
    /// are; `None` if the impact did not read the symbol.
    fn usages(&self, base: &SymbolFact) -> Option<(usize, usize)> {
        self.impact
            .get(&base.id)
            .map(|one| (one.not_touched(), one.usages.total))
    }
}

const fn breaks_interface(reason: ChangeReason) -> bool {
    matches!(
        reason,
        ChangeReason::Signature | ChangeReason::Visibility { narrowed: true }
    )
}

const fn is_calm(reason: ChangeReason) -> bool {
    matches!(reason, ChangeReason::Content | ChangeReason::Value)
}

/// The facts a change of the symbol adds: its interface changed, or only its content did.
fn change_facts(matched: &Matched, facts: &mut Vec<RiskFact>) {
    if matched.reasons.iter().copied().any(breaks_interface) {
        facts.push(RiskFact::InterfaceChanged);
    }
    if matched.reasons.iter().copied().all(is_calm) {
        facts.push(RiskFact::Calm);
    }
}

fn risked(
    known: &Known<'_>,
    (symbol, base): (&SymbolFact, &SymbolFact),
    cause: RiskCause,
    (mut facts, rules): (Vec<RiskFact>, &RiskRules),
) -> RiskedSymbol {
    if known.is_critical(base) {
        facts.push(RiskFact::Critical);
    }
    if known.is_hot(symbol) {
        facts.push(RiskFact::Hotspot);
    }
    if known.is_complex(symbol) {
        facts.push(RiskFact::Complexity);
    }
    if cause != RiskCause::Removed && known.is_untested(symbol) {
        facts.push(RiskFact::Untested);
    }
    if cause != RiskCause::Removed && known.breaks_layers(symbol) {
        facts.push(RiskFact::LayerBreak);
    }
    if cause != RiskCause::Removed && known.has_new_finding(symbol) {
        facts.push(RiskFact::NewFinding);
    }
    let usages = known.usages(base);
    let (open_usages, callers) = usages.unwrap_or((0, 0));
    let interface = facts.contains(&RiskFact::InterfaceChanged);
    let input = RiskInput {
        facts: &facts,
        open_usages,
        callers,
    };
    RiskedSymbol {
        symbol: symbol.clone(),
        cause,
        usages_read: usages.is_some() || !interface,
        assessment: assess(&input, rules),
    }
}

/// The level and the reasons of every listed symbol of the comparison, in the order of the lists:
/// added, removed, changed, moved.
pub(super) fn rank(comparison: &ScanComparison, judging: &Judging<'_>) -> Vec<RiskedSymbol> {
    let known = Known::of(comparison, judging);
    let rules = judging.rules;
    let added = comparison
        .added
        .items
        .iter()
        .map(|fact| risked(&known, (fact, fact), RiskCause::Added, (Vec::new(), rules)));
    let removed = comparison.removed.items.iter().map(|fact| {
        let facts = vec![RiskFact::InterfaceChanged];
        risked(&known, (fact, fact), RiskCause::Removed, (facts, rules))
    });
    let changed = comparison.changed.items.iter().map(|matched| {
        let mut facts = Vec::new();
        change_facts(matched, &mut facts);
        let pair = (&matched.target, &matched.base);
        risked(&known, pair, RiskCause::Changed, (facts, rules))
    });
    let moved = comparison.moved.items.iter().map(|matched| {
        let mut facts = Vec::new();
        change_facts(matched, &mut facts);
        let pair = (&matched.target, &matched.base);
        risked(&known, pair, RiskCause::Moved, (facts, rules))
    });
    added.chain(removed).chain(changed).chain(moved).collect()
}
