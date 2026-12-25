//! The part of `verify_change` that says which changed symbols need a closer look (ADR 0291).
//!
//! The level and the reasons are those of the comparison; this part only counts the levels and
//! names the symbols that are not routine, the highest level first, so that the agent says them to
//! the person who reviews the change.

use codeskimr_domain::RiskLevel;
use serde::{Deserialize, Serialize};

/// One reason as the comparison writes it.
#[derive(Debug, Default, Clone, Deserialize, Serialize)]
pub(super) struct ReasonView {
    #[serde(default)]
    reason: String,
    #[serde(default)]
    hard: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    count: Option<usize>,
}

/// One listed symbol with its level as the comparison writes it.
#[derive(Debug, Default, Deserialize)]
pub(super) struct RiskView {
    #[serde(default)]
    qualified_name: String,
    #[serde(default)]
    level: String,
    #[serde(default)]
    reasons: Vec<ReasonView>,
}

/// A symbol that is not routine.
#[derive(Debug, Serialize)]
struct LookFirst {
    qualified_name: String,
    level: String,
    reasons: Vec<ReasonView>,
}

/// How many listed symbols are on each level, and which ones are not routine.
#[derive(Debug, Serialize)]
pub(super) struct Attention {
    high: usize,
    medium: usize,
    routine: usize,
    /// The high symbols, then the medium ones, at most as many as the answer lists.
    look_first: Vec<LookFirst>,
}

impl Attention {
    /// The levels of the listed symbols of a comparison; `None` if it lists none.
    pub(super) fn of(risk: &[RiskView], limit: usize) -> Option<Self> {
        if risk.is_empty() {
            return None;
        }
        let count = |level: RiskLevel| risk.iter().filter(move |one| one.level == level.label());
        let first = |level: RiskLevel| {
            count(level).map(|one| LookFirst {
                qualified_name: one.qualified_name.clone(),
                level: one.level.clone(),
                reasons: one.reasons.clone(),
            })
        };
        Some(Self {
            high: count(RiskLevel::High).count(),
            medium: count(RiskLevel::Medium).count(),
            routine: count(RiskLevel::Routine).count(),
            look_first: first(RiskLevel::High)
                .chain(first(RiskLevel::Medium))
                .take(limit)
                .collect(),
        })
    }
}
