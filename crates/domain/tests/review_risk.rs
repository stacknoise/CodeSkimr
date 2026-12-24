//! The level of attention of a changed symbol (ADR 0291).

use codeskimr_domain::{RiskFact, RiskInput, RiskLevel, RiskReason, RiskRules, assess};

const RULES: RiskRules = RiskRules {
    many_callers: 10,
    soft_for_medium: 2,
};

fn with(facts: &[RiskFact]) -> RiskInput<'_> {
    RiskInput {
        facts,
        ..RiskInput::default()
    }
}

#[test]
fn a_symbol_with_no_reason_is_routine() {
    let result = assess(&RiskInput::default(), &RULES);
    assert_eq!(result.level, RiskLevel::Routine);
    assert_eq!(result.reasons, Vec::<RiskReason>::new());
}

#[test]
fn one_hard_reason_makes_a_symbol_high() {
    let result = assess(&with(&[RiskFact::Critical]), &RULES);
    assert_eq!(result.level, RiskLevel::High);
    assert_eq!(result.reasons, vec![RiskReason::Critical]);
}

#[test]
fn a_changed_interface_is_hard_only_with_open_usages() {
    let adapted = with(&[RiskFact::InterfaceChanged]);
    assert_eq!(assess(&adapted, &RULES).level, RiskLevel::Routine);
    let open = RiskInput {
        open_usages: 3,
        ..adapted
    };
    let result = assess(&open, &RULES);
    assert_eq!(result.level, RiskLevel::High);
    assert_eq!(result.reasons, vec![RiskReason::OpenUsages { open: 3 }]);
}

#[test]
fn two_soft_reasons_make_a_symbol_medium_and_one_does_not() {
    assert_eq!(
        assess(&with(&[RiskFact::Untested]), &RULES).level,
        RiskLevel::Routine
    );
    let result = assess(&with(&[RiskFact::Untested, RiskFact::Hotspot]), &RULES);
    assert_eq!(result.level, RiskLevel::Medium);
    assert_eq!(
        result.reasons,
        vec![RiskReason::Untested, RiskReason::Hotspot]
    );
}

#[test]
fn many_callers_count_from_the_threshold() {
    let facts = [RiskFact::Complexity];
    let below = RiskInput {
        callers: 9,
        ..with(&facts)
    };
    assert_eq!(assess(&below, &RULES).level, RiskLevel::Routine);
    let at = RiskInput {
        callers: 10,
        ..below
    };
    let result = assess(&at, &RULES);
    assert_eq!(result.level, RiskLevel::Medium);
    assert_eq!(result.reasons[0], RiskReason::ManyCallers { callers: 10 });
}

#[test]
fn a_calm_change_stays_routine_unless_a_hard_reason_holds() {
    let calm = [RiskFact::Calm, RiskFact::Untested, RiskFact::Hotspot];
    assert_eq!(assess(&with(&calm), &RULES).level, RiskLevel::Routine);
    let marked = [RiskFact::Calm, RiskFact::Untested, RiskFact::Critical];
    assert_eq!(assess(&with(&marked), &RULES).level, RiskLevel::High);
}

#[test]
fn hard_reasons_come_before_soft_ones_and_levels_are_ordered() {
    let reasons = assess(&with(&[RiskFact::Untested, RiskFact::LayerBreak]), &RULES).reasons;
    assert!(reasons[0].is_hard() && !reasons[1].is_hard());
    assert!(RiskLevel::High > RiskLevel::Medium && RiskLevel::Medium > RiskLevel::Routine);
    assert_eq!(RiskLevel::High.label(), "high");
    assert_eq!(reasons[0].label(), "layer_break");
}
