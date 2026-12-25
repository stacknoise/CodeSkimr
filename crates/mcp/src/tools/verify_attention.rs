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
#[derive(Debug, Default, Clone, Deserialize, Serialize)]
pub(super) struct RiskView {
    #[serde(default)]
    qualified_name: String,
    #[serde(default)]
    level: String,
    #[serde(default)]
    reasons: Vec<ReasonView>,
}

/// How many listed symbols are on each level, and which ones are not routine.
#[derive(Debug, Serialize)]
pub(super) struct Attention {
    high: usize,
    medium: usize,
    routine: usize,
    /// The high symbols, then the medium ones, at most as many as the answer lists.
    look_first: Vec<RiskView>,
}

impl Attention {
    /// The levels of the listed symbols of a comparison; `None` if it lists none.
    pub(super) fn of(risk: &[RiskView], limit: usize) -> Option<Self> {
        if risk.is_empty() {
            return None;
        }
        let on = move |level: RiskLevel| risk.iter().filter(move |one| one.level == level.label());
        Some(Self {
            high: on(RiskLevel::High).count(),
            medium: on(RiskLevel::Medium).count(),
            routine: on(RiskLevel::Routine).count(),
            look_first: on(RiskLevel::High)
                .chain(on(RiskLevel::Medium))
                .take(limit)
                .cloned()
                .collect(),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn view(name: &str, level: RiskLevel) -> RiskView {
        RiskView {
            qualified_name: name.to_owned(),
            level: level.label().to_owned(),
            reasons: Vec::new(),
        }
    }

    fn named(attention: &Attention) -> Vec<&str> {
        attention
            .look_first
            .iter()
            .map(|one| one.qualified_name.as_str())
            .collect()
    }

    #[test]
    fn no_listed_symbol_gives_no_attention() {
        assert!(Attention::of(&[], 5).is_none());
    }

    #[test]
    fn the_high_symbols_come_before_the_medium_ones_and_the_list_is_cut_by_the_limit() {
        let risk = [
            view("A.calm", RiskLevel::Routine),
            view("A.medium", RiskLevel::Medium),
            view("A.high", RiskLevel::High),
            view("A.higher", RiskLevel::High),
        ];
        let all = Attention::of(&risk, 5).unwrap();
        assert_eq!((all.high, all.medium, all.routine), (2, 1, 1));
        assert_eq!(named(&all), ["A.high", "A.higher", "A.medium"]);
        let cut = Attention::of(&risk, 2).unwrap();
        assert_eq!((cut.high, cut.medium, cut.routine), (2, 1, 1));
        assert_eq!(named(&cut), ["A.high", "A.higher"]);
    }
}
