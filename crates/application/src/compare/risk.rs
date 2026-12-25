//! The level of attention of every listed symbol of a comparison (ADR 0291).
//!
//! The use case only gathers the facts the comparison already holds (critical marks, the reasons of
//! a change, the usages that no change touches) and hands them to the pure rules of the domain.
//! The hotspots of the files are read once per newest snapshot, the complexity once per pair of
//! scans. Facts that need more reads (layers per symbol, tests) are not read yet, so their reasons
//! do not appear. Without the impact only the critical marks can make a symbol high, because the
//! usages are not known.

use std::collections::{HashMap, HashSet};

use codeskimr_domain::{
    ChangeReason, Matched, RiskAssessment, RiskFact, RiskInput, RiskRules, SymbolFact, SymbolId,
    SymbolIdentity, assess,
};

use super::report::{ScanComparison, SymbolImpact};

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
}

/// What the comparison knows besides the symbol itself.
struct Known<'a> {
    hot: &'a HashSet<String>,
    complex: &'a HashSet<SymbolIdentity>,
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
