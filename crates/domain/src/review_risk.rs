//! How much attention a changed symbol needs when a person reviews a change (ADR 0291).
//!
//! The level has three steps and no score. A symbol is *high* if at least one hard reason holds,
//! *medium* if at least `RiskRules::soft_for_medium` soft reasons hold, and *routine* otherwise. A
//! calm change (only the content or a move, with no hard reason) never rises above routine. Every
//! reason is a statement a person can check, so the answer lists the reasons with the level. No
//! reason uses the name of an author (ADR 0263).

use crate::consts::{
    RISK_LEVEL_HIGH, RISK_LEVEL_MEDIUM, RISK_LEVEL_ROUTINE, RISK_REASON_COMPLEXITY,
    RISK_REASON_CRITICAL, RISK_REASON_HOTSPOT, RISK_REASON_LAYER_BREAK, RISK_REASON_MANY_CALLERS,
    RISK_REASON_NEW_FINDING, RISK_REASON_OPEN_USAGES, RISK_REASON_UNTESTED,
};

/// The three steps of attention, from the least to the most.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum RiskLevel {
    /// Nothing that needs a closer look.
    Routine,
    /// Several soft reasons.
    Medium,
    /// At least one hard reason.
    High,
}

impl RiskLevel {
    /// The stable word of the level on every surface: `high`, `medium` or `routine`.
    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::Routine => RISK_LEVEL_ROUTINE,
            Self::Medium => RISK_LEVEL_MEDIUM,
            Self::High => RISK_LEVEL_HIGH,
        }
    }
}

/// One statement behind a level.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum RiskReason {
    /// The symbol has a critical mark (ADR 0068). Hard.
    Critical,
    /// A new layer violation or cycle touches the symbol. Hard.
    LayerBreak,
    /// The signature or the visibility changed, or the symbol was removed, and `open` direct
    /// usages are not adapted. Hard.
    OpenUsages {
        /// How many direct usages are not adapted.
        open: usize,
    },
    /// Many direct callers. Soft.
    ManyCallers {
        /// How many direct callers there are.
        callers: usize,
    },
    /// The complexity rose noticeably or is over its limit. Soft.
    Complexity,
    /// The convention check has a new finding on the symbol. Soft.
    NewFinding,
    /// No test reaches the changed symbol. Soft.
    Untested,
    /// The file of the symbol is a hotspot (ADR 0194). Soft.
    Hotspot,
}

impl RiskReason {
    /// Whether the reason alone makes the symbol high.
    #[must_use]
    pub const fn is_hard(self) -> bool {
        matches!(
            self,
            Self::Critical | Self::LayerBreak | Self::OpenUsages { .. }
        )
    }

    /// The stable word of the reason on every surface.
    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::Critical => RISK_REASON_CRITICAL,
            Self::LayerBreak => RISK_REASON_LAYER_BREAK,
            Self::OpenUsages { .. } => RISK_REASON_OPEN_USAGES,
            Self::ManyCallers { .. } => RISK_REASON_MANY_CALLERS,
            Self::Complexity => RISK_REASON_COMPLEXITY,
            Self::NewFinding => RISK_REASON_NEW_FINDING,
            Self::Untested => RISK_REASON_UNTESTED,
            Self::Hotspot => RISK_REASON_HOTSPOT,
        }
    }
}

/// A fact about a changed symbol that a surface could read. A fact that a surface cannot read yet
/// is left out, so the reason does not appear instead of appearing wrongly.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RiskFact {
    /// The symbol has a critical mark.
    Critical,
    /// A new layer violation or cycle touches it.
    LayerBreak,
    /// The signature or visibility changed, or it was removed.
    InterfaceChanged,
    /// The complexity rose noticeably or is over its limit.
    Complexity,
    /// The convention check has a new finding on it.
    NewFinding,
    /// No test reaches it.
    Untested,
    /// Its file is a hotspot.
    Hotspot,
    /// Only the content changed or the symbol only moved: no reason but a hard one counts.
    Calm,
}

/// What is known about one changed symbol.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct RiskInput<'a> {
    /// The facts that hold.
    pub facts: &'a [RiskFact],
    /// Direct usages that are not adapted.
    pub open_usages: usize,
    /// Direct callers in all.
    pub callers: usize,
}

impl RiskInput<'_> {
    fn has(&self, fact: RiskFact) -> bool {
        self.facts.contains(&fact)
    }
}

/// The thresholds of the rules (`compare.risk_*` of the configuration).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RiskRules {
    /// From how many direct callers a symbol counts as widely used.
    pub many_callers: usize,
    /// How many soft reasons make a symbol medium.
    pub soft_for_medium: usize,
}

/// The level of a symbol and the reasons behind it, hard ones first.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RiskAssessment {
    /// The level.
    pub level: RiskLevel,
    /// The reasons that hold, hard before soft.
    pub reasons: Vec<RiskReason>,
}

/// The level and the reasons of one symbol.
#[must_use]
pub fn assess(input: &RiskInput<'_>, rules: &RiskRules) -> RiskAssessment {
    let mut reasons = hard_reasons(input);
    let hard = reasons.len();
    reasons.extend(soft_reasons(input, rules));
    let soft = reasons.len() - hard;
    let level = if hard > 0 {
        RiskLevel::High
    } else if !input.has(RiskFact::Calm) && soft >= rules.soft_for_medium {
        RiskLevel::Medium
    } else {
        RiskLevel::Routine
    };
    RiskAssessment { level, reasons }
}

fn hard_reasons(input: &RiskInput<'_>) -> Vec<RiskReason> {
    let mut reasons = Vec::new();
    if input.has(RiskFact::Critical) {
        reasons.push(RiskReason::Critical);
    }
    if input.has(RiskFact::LayerBreak) {
        reasons.push(RiskReason::LayerBreak);
    }
    if input.has(RiskFact::InterfaceChanged) && input.open_usages > 0 {
        reasons.push(RiskReason::OpenUsages {
            open: input.open_usages,
        });
    }
    reasons
}

fn soft_reasons(input: &RiskInput<'_>, rules: &RiskRules) -> Vec<RiskReason> {
    let flags = [
        (input.has(RiskFact::Complexity), RiskReason::Complexity),
        (input.has(RiskFact::NewFinding), RiskReason::NewFinding),
        (input.has(RiskFact::Untested), RiskReason::Untested),
        (input.has(RiskFact::Hotspot), RiskReason::Hotspot),
    ];
    let mut reasons = Vec::new();
    if input.callers >= rules.many_callers {
        reasons.push(RiskReason::ManyCallers {
            callers: input.callers,
        });
    }
    reasons.extend(flags.into_iter().filter(|flag| flag.0).map(|flag| flag.1));
    reasons
}
