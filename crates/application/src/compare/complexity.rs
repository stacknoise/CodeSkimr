//! Which symbols of a comparison got noticeably more complex or are too complex (ADR 0291).
//!
//! The measured values of both sides are read once per pair of base and targets: a review reads the
//! comparison page by page, and the values do not change between the pages.

use std::collections::{HashMap, HashSet};
use std::sync::{Arc, PoisonError};

use codeskimr_domain::{MetricFact, MetricLevel, MoveLimits, SnapshotId, SymbolIdentity};

use super::{ScanComparer, combine};
use crate::error::CodedError;

/// The symbols that are named complex.
pub(super) type ComplexSymbols = Arc<HashSet<SymbolIdentity>>;

/// The complex symbols of the pair of the base and the targets it was read for.
pub(super) struct ComplexCache {
    base: SnapshotId,
    targets: Vec<SnapshotId>,
    symbols: ComplexSymbols,
}

/// The members whose cyclomatic complexity rose by at least `limits.cc` since the base, or that are
/// over `limits.poor_cc_above` and did not get simpler. A symbol without a measured value in the
/// target never counts. Types and modules are left out: their value is the sum over their members,
/// which is over the limit almost always.
pub(super) fn complex_symbols(
    before: &[MetricFact],
    after: &[MetricFact],
    limits: &MoveLimits,
) -> HashSet<SymbolIdentity> {
    let members = |fact: &&MetricFact| MetricLevel::of(fact.kind) == Some(MetricLevel::Member);
    let base: HashMap<SymbolIdentity, f64> = before
        .iter()
        .filter(members)
        .filter_map(|fact| Some((fact.identity(), fact.values.cc?)))
        .collect();
    after
        .iter()
        .filter(members)
        .filter_map(|fact| Some((fact.identity(), fact.values.cc?)))
        .filter(|(identity, now)| {
            let was = base.get(identity).copied();
            let rose = was.is_some_and(|was| now - was >= limits.cc);
            let too_much = *now > limits.poor_cc_above && was.is_none_or(|was| *now >= was);
            rose || too_much
        })
        .map(|(identity, _)| identity)
        .collect()
}

impl ScanComparer {
    /// The complex symbols between the base and the targets, read again only for another pair.
    pub(super) fn complex_between(
        &self,
        base: SnapshotId,
        targets: &[SnapshotId],
    ) -> Result<ComplexSymbols, CodedError> {
        let mut cache = self
            .complex_cache
            .lock()
            .unwrap_or_else(PoisonError::into_inner);
        if let Some(held) = cache
            .as_ref()
            .filter(|held| held.base == base && held.targets == targets)
        {
            return Ok(held.symbols.clone());
        }
        let source = &self.ports.source;
        let before = source.metric_facts(base)?;
        let lists = targets
            .iter()
            .map(|snapshot| source.metric_facts(*snapshot))
            .collect::<Result<Vec<_>, _>>()?;
        let after = combine::combine_metrics(lists);
        let symbols = Arc::new(complex_symbols(&before, &after, &self.rules.limits));
        *cache = Some(ComplexCache {
            base,
            targets: targets.to_vec(),
            symbols: symbols.clone(),
        });
        Ok(symbols)
    }
}

#[cfg(test)]
mod tests {
    use codeskimr_domain::{MetricValues, QualifiedName, RelativePath, SymbolKind};

    use super::*;

    const RISE: f64 = 3.0;
    const LIMIT: f64 = 10.0;

    fn limits() -> MoveLimits {
        MoveLimits {
            cc: RISE,
            mi: 0.0,
            ce: 0.0,
            instability: 0.0,
            loc_growth: 0.0,
            busy_dependents: 0.0,
            poor_cc_above: LIMIT,
            poor_mi_below: 0.0,
            poor_instability_above: 0.0,
        }
    }

    fn measured(name: &str, cc: Option<f64>) -> MetricFact {
        MetricFact {
            kind: SymbolKind::Method,
            qualified_name: QualifiedName::new(name).unwrap(),
            signature: None,
            path: RelativePath::new("src/a.rs").unwrap(),
            values: MetricValues {
                cc,
                ..MetricValues::default()
            },
        }
    }

    fn complex(before: &[(&str, f64)], after: &[(&str, Option<f64>)]) -> Vec<String> {
        let before: Vec<MetricFact> = before
            .iter()
            .map(|(name, cc)| measured(name, Some(*cc)))
            .collect();
        let after: Vec<MetricFact> = after.iter().map(|(name, cc)| measured(name, *cc)).collect();
        let mut names: Vec<String> = complex_symbols(&before, &after, &limits())
            .into_iter()
            .map(|identity| identity.name.as_str().to_owned())
            .collect();
        names.sort();
        names
    }

    #[test]
    fn a_rise_from_the_threshold_counts_and_a_smaller_one_does_not() {
        let found = complex(
            &[("A.up", 2.0), ("A.little", 2.0)],
            &[("A.up", Some(5.0)), ("A.little", Some(4.0))],
        );
        assert_eq!(found, vec!["A.up".to_owned()]);
    }

    #[test]
    fn a_symbol_over_the_limit_counts_unless_it_got_simpler() {
        let found = complex(
            &[("A.same", 12.0), ("A.better", 15.0)],
            &[
                ("A.same", Some(12.0)),
                ("A.better", Some(12.0)),
                ("A.new", Some(11.0)),
                ("A.fine", Some(10.0)),
            ],
        );
        assert_eq!(found, vec!["A.new".to_owned(), "A.same".to_owned()]);
    }

    #[test]
    fn a_symbol_without_a_measured_value_never_counts() {
        assert_eq!(
            complex(&[("A.x", 1.0)], &[("A.x", None)]),
            Vec::<String>::new()
        );
    }

    #[test]
    fn a_type_never_counts_because_its_value_is_a_sum() {
        let mut type_fact = measured("A.Big", Some(40.0));
        type_fact.kind = SymbolKind::Class;
        assert_eq!(
            complex_symbols(&[], &[type_fact], &limits()),
            HashSet::new()
        );
    }
}
