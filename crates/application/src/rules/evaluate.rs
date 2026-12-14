//! Looks at every certain reference once and sorts it into the rules it breaks (ADR 0104).

use std::collections::BTreeMap;

use codeskimr_domain::{Layer, NamespaceGraph, NamespaceOwners, QualifiedName, is_within};

use super::consts::{ID_ARROW, ID_CYCLES, ID_FORBID, ID_LAYERS, ID_PUBLIC_API, ID_SEPARATOR};
use super::cycles::Rings;
use super::model::{Outcome, Place, RuleKind, Violation};
use crate::config::{CycleRule, ForbidRule, PublicApiRule, Rules};
use crate::error::CodedError;
use crate::ports::{ReferencePlace, ReferencePlaces};
use codeskimr_domain::SnapshotId;

/// What a rule has found so far: the places of each pair of symbols.
type Found = BTreeMap<(QualifiedName, QualifiedName), Vec<Place>>;

/// A rule of the project file, ready to look at a reference.
enum Rule<'a> {
    /// The layers and, if one of them lists `(root)`, the lookup of the root symbols (ADR 0201).
    Layers(&'a [Layer], Option<&'a NamespaceOwners<'a>>),
    Forbid(&'a ForbidRule),
    PublicApi(&'a PublicApiRule),
}

impl Rule<'_> {
    fn id(&self) -> String {
        match self {
            Self::Layers(..) => ID_LAYERS.to_owned(),
            Self::Forbid(rule) => format!(
                "{ID_FORBID}{ID_SEPARATOR}{}{ID_ARROW}{}",
                rule.from, rule.to
            ),
            Self::PublicApi(rule) => format!("{ID_PUBLIC_API}{ID_SEPARATOR}{}", rule.module),
        }
    }

    const fn kind(&self) -> RuleKind {
        match self {
            Self::Layers(..) => RuleKind::Layers,
            Self::Forbid(_) => RuleKind::Forbid,
            Self::PublicApi(_) => RuleKind::PublicApi,
        }
    }

    /// Whether a reference from `from` is one the rule is about, whatever it points to: the
    /// references the rule can only judge when they are certain (the share bars of ADR 0184).
    fn concerns(&self, from: &str) -> bool {
        match self {
            Self::Layers(layers, owners) => layers.iter().any(|layer| owns(layer, *owners, from)),
            Self::Forbid(rule) => is_within(&rule.from, from),
            Self::PublicApi(rule) => !is_within(&rule.module, from),
        }
    }

    /// Whether the reference breaks the rule.
    fn breaks(&self, from: &str, to: &str) -> bool {
        match self {
            Self::Layers(layers, owners) => crosses(layers, *owners, from, to),
            Self::Forbid(rule) => is_within(&rule.from, from) && is_within(&rule.to, to),
            Self::PublicApi(rule) => {
                !is_within(&rule.module, from)
                    && rule.internal.iter().any(|inside| is_within(inside, to))
            }
        }
    }
}

/// Whether a reference leaves what the layer of its source allows (ADR 0082): both ends belong to
/// a layer, the layers differ and the first does not list the second. The first layer that owns a
/// name wins, as in the layer graph.
fn crosses(layers: &[Layer], owners: Option<&NamespaceOwners<'_>>, from: &str, to: &str) -> bool {
    let owner = |name: &str| layers.iter().find(|layer| owns(layer, owners, name));
    match (owner(from), owner(to)) {
        (Some(source), Some(target)) => source.name != target.name && !source.allows(&target.name),
        _ => false,
    }
}

/// Whether the layer owns the name; with the lookup of the snapshot a layer that lists `(root)`
/// also owns the symbols that sit in no namespace.
fn owns(layer: &Layer, owners: Option<&NamespaceOwners<'_>>, name: &str) -> bool {
    owners.map_or_else(
        || layer.owns(name),
        |owners| layer.owns_in(name, |n| owners.is_root(n)),
    )
}

/// The namespaces of the snapshot, if the cycle rule or a layer that lists `(root)` needs them.
fn graph_for(
    rules: &Rules,
    layers: &[Layer],
    references: &dyn ReferencePlaces,
    snapshot: SnapshotId,
) -> Result<Option<NamespaceGraph>, CodedError> {
    let needed = rules.cycles == CycleRule::Deny || layers.iter().any(Layer::lists_root);
    needed.then(|| references.namespaces(snapshot)).transpose()
}

/// The rules in the order the screen shows them: the layers (only if one of them limits what it
/// may use, otherwise nothing can be violated), then `forbid` and `public_api` of the project file.
fn rules_of<'a>(
    rules: &'a Rules,
    layers: &'a [Layer],
    owners: Option<&'a NamespaceOwners<'a>>,
) -> Vec<Rule<'a>> {
    let restricted = layers.iter().any(|layer| layer.may_use.is_some());
    let layered = restricted.then_some(Rule::Layers(layers, owners));
    layered
        .into_iter()
        .chain(rules.forbid.iter().map(Rule::Forbid))
        .chain(rules.public_api.iter().map(Rule::PublicApi))
        .collect()
}

/// Evaluates the layers and the rules of `rules` against the certain references of `snapshot`. A
/// rule without a violation is in the answer with an empty list, so the screen can say "kept".
///
/// # Errors
/// A coded failure of the `STO` group.
pub fn evaluate(
    rules: &Rules,
    layers: &[Layer],
    references: &dyn ReferencePlaces,
    snapshot: SnapshotId,
) -> Result<Vec<Outcome>, CodedError> {
    Ok(evaluate_counted(rules, layers, references, snapshot)?.outcomes)
}

/// What `evaluate_counted` knows besides the outcomes.
struct Counted {
    outcomes: Vec<Outcome>,
    /// The certain references it looked at.
    checked: u64,
    /// The certain references each rule is about, by the id of the rule.
    by_rule: Vec<RuleCoverage>,
}

/// `evaluate` and how many certain references it looked at.
fn evaluate_counted(
    rules: &Rules,
    layers: &[Layer],
    references: &dyn ReferencePlaces,
    snapshot: SnapshotId,
) -> Result<Counted, CodedError> {
    let graph = graph_for(rules, layers, references, snapshot)?;
    let owners = graph.as_ref().map(NamespaceGraph::owners);
    let mut rings = graph
        .as_ref()
        .filter(|_| rules.cycles == CycleRule::Deny)
        .map(Rings::new);
    let rules = rules_of(rules, layers, owners.as_ref());
    let walked = walk(&rules, rings.as_mut(), references, snapshot)?;
    let mut by_rule = shares_of(&rules, &walked.concerned, true);
    let mut judged = outcomes_of(&rules, walked.found);
    let cycles = rings.map(Rings::into_outcome);
    if cycles.is_some() {
        by_rule.push(RuleCoverage::new(ID_CYCLES, walked.looked_at));
    }
    let layered = judged
        .first()
        .is_some_and(|outcome| outcome.kind == RuleKind::Layers);
    let rest = judged.split_off(usize::from(layered));
    let all = judged.into_iter().chain(cycles).chain(rest).collect();
    Ok(Counted {
        outcomes: all,
        checked: walked.looked_at,
        by_rule,
    })
}

/// The ids of the rules with the counts of their references, as the certain or the uncertain side.
fn shares_of(rules: &[Rule<'_>], counts: &[u64], certain: bool) -> Vec<RuleCoverage> {
    rules
        .iter()
        .zip(counts)
        .map(|(rule, many)| {
            let mut share = RuleCoverage::new(&rule.id(), 0);
            if certain {
                share.checked = *many;
            } else {
                share.uncertain = *many;
            }
            share
        })
        .collect()
}

fn outcomes_of(rules: &[Rule<'_>], found: Vec<Found>) -> Vec<Outcome> {
    rules
        .iter()
        .zip(found)
        .map(|(rule, hits)| Outcome {
            id: rule.id(),
            kind: rule.kind(),
            violations: hits
                .into_iter()
                .map(|((from, to), places)| Violation {
                    from,
                    to,
                    places,
                    old: false,
                    ring: None,
                })
                .collect(),
        })
        .collect()
}

/// What the rules looked at and what they left out (ADR 0140).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Coverage {
    /// Certain references the rules judged.
    pub checked: u64,
    /// References the rules left out because the resolver was not sure about them.
    pub uncertain: u64,
    /// Pairs of symbols among those that would break a rule if they were certain.
    pub possible: usize,
    /// Places where the name matches several symbols and at least one of them is allowed by a
    /// rule that the others break: they are not counted as possible (ADR 0148).
    pub narrowed: u64,
}

/// How many references one rule is about and how many of them it could judge (ADR 0184).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RuleCoverage {
    /// The id of the rule, as in its outcome.
    pub id: String,
    /// References the rule is about that are certain: judged.
    pub checked: u64,
    /// References the rule is about that are only presumed: not judged.
    pub uncertain: u64,
}

impl RuleCoverage {
    fn new(id: &str, checked: u64) -> Self {
        Self {
            id: id.to_owned(),
            checked,
            uncertain: 0,
        }
    }
}

/// The answer of the rules with what they did not check.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Evaluated {
    /// What `evaluate` gives.
    pub outcomes: Vec<Outcome>,
    /// The rules again, over the uncertain references: only those with a possible violation.
    pub possible: Vec<Outcome>,
    /// The numbers behind both.
    pub coverage: Coverage,
    /// The same per rule, in the order of the outcomes.
    pub by_rule: Vec<RuleCoverage>,
}

/// `evaluate` with the coverage: the same rules once more over the uncertain references (not for
/// the cycle rule, which has no single reference to blame).
///
/// # Errors
/// A coded failure of the `STO` group.
pub fn evaluate_covered(
    rules: &Rules,
    layers: &[Layer],
    references: &dyn ReferencePlaces,
    snapshot: SnapshotId,
) -> Result<Evaluated, CodedError> {
    let Counted {
        outcomes,
        checked,
        mut by_rule,
    } = evaluate_counted(rules, layers, references, snapshot)?;
    let graph = graph_for(rules, layers, references, snapshot)?;
    let owners = graph.as_ref().map(NamespaceGraph::owners);
    let reading = rules_of(rules, layers, owners.as_ref());
    let walked = walk_uncertain(&reading, references, snapshot)?;
    add_uncertain(&mut by_rule, &reading, &walked);
    let possible: Vec<Outcome> = outcomes_of(&reading, walked.found)
        .into_iter()
        .filter(|outcome| !outcome.violations.is_empty())
        .collect();
    let pairs = possible
        .iter()
        .map(|outcome| outcome.violations.len())
        .sum();
    Ok(Evaluated {
        outcomes,
        possible,
        coverage: Coverage {
            checked,
            uncertain: walked.looked_at,
            possible: pairs,
            narrowed: walked.narrowed,
        },
        by_rule,
    })
}

/// Puts the uncertain references each rule is about next to the certain ones; the cycle rule is
/// about all of them.
fn add_uncertain(by_rule: &mut [RuleCoverage], rules: &[Rule<'_>], walked: &Walked) {
    // The first entries are the rules in their order, so two rules with the same id keep their
    // own counts; what follows (the cycle rule) is about all references.
    let own = shares_of(rules, &walked.concerned, false);
    for (index, share) in by_rule.iter_mut().enumerate() {
        share.uncertain = own
            .get(index)
            .map_or(walked.looked_at, |other| other.uncertain);
    }
}

/// What a walk found: the pairs that break each rule and how many references it looked at.
struct Walked {
    found: Vec<Found>,
    looked_at: u64,
    narrowed: u64,
    /// Per rule, how many references (occurrences, for the uncertain walk) it is about.
    concerned: Vec<u64>,
}

/// Counts a reference for every rule that concerns it, and keeps it where it breaks the rule.
fn record(
    rules: &[Rule<'_>],
    (found, concerned): (&mut [Found], &mut [u64]),
    reference: &ReferencePlace,
) {
    for ((rule, hits), seen) in rules.iter().zip(found).zip(concerned) {
        *seen += u64::from(rule.concerns(reference.from.as_str()));
        if reference.from != reference.to
            && rule.breaks(reference.from.as_str(), reference.to.as_str())
        {
            hits.entry((reference.from.clone(), reference.to.clone()))
                .or_default()
                .push(Place {
                    path: reference.path.clone(),
                    span: reference.span,
                });
        }
    }
}

/// Looks at every certain reference once: the rings note the places of their weakest edges and
/// each rule collects the pairs of symbols that break it.
fn walk(
    rules: &[Rule<'_>],
    mut rings: Option<&mut Rings<'_>>,
    references: &dyn ReferencePlaces,
    snapshot: SnapshotId,
) -> Result<Walked, CodedError> {
    let mut found: Vec<Found> = rules.iter().map(|_| Found::new()).collect();
    let mut looked_at = 0;
    let mut concerned = vec![0; rules.len()];
    if rules.is_empty() && rings.is_none() {
        // Nothing to look for: the walk over millions of references would only cost time.
        return Ok(Walked {
            found,
            looked_at,
            narrowed: 0,
            concerned,
        });
    }
    let mut visit = |reference: ReferencePlace| {
        looked_at += 1;
        if let Some(rings) = rings.as_deref_mut() {
            rings.visit(&reference);
        }
        record(rules, (&mut found, &mut concerned), &reference);
    };
    references.for_each_reference(snapshot, &mut visit)?;
    Ok(Walked {
        found,
        looked_at,
        narrowed: 0,
        concerned,
    })
}

/// The rows of one occurrence: same file, range and referring symbol, one row per candidate
/// target (the rows come in this order from the store).
fn same_occurrence(first: &ReferencePlace, next: &ReferencePlace) -> bool {
    first.path == next.path && first.span == next.span && first.from == next.from
}

/// Collects the candidates of one occurrence and judges them together (ADR 0148).
struct Occurrences<'a, 'r> {
    rules: &'a [Rule<'r>],
    found: Vec<Found>,
    narrowed: u64,
    looked_at: u64,
    concerned: Vec<u64>,
    candidates: Vec<ReferencePlace>,
}

impl Occurrences<'_, '_> {
    fn push(&mut self, reference: ReferencePlace) {
        self.looked_at += 1;
        if self
            .candidates
            .first()
            .is_some_and(|first| !same_occurrence(first, &reference))
        {
            self.settle();
        }
        self.candidates.push(reference);
    }

    /// An occurrence is a possible violation of a rule only if every candidate breaks it. If one
    /// candidate is allowed, the occurrence may well be fine: it is only counted as narrowed.
    fn settle(&mut self) {
        let Self {
            rules,
            found,
            concerned,
            narrowed,
            candidates,
            ..
        } = self;
        if let Some(first) = candidates.first() {
            for ((rule, hits), seen) in rules.iter().zip(found).zip(concerned) {
                *seen += u64::from(rule.concerns(first.from.as_str()));
                *narrowed += judge_candidates(rule, hits, candidates);
            }
        }
        candidates.clear();
    }
}

/// Files the candidates of one occurrence under the rule they break; 1 if the occurrence only
/// narrows down, 0 otherwise.
fn judge_candidates(rule: &Rule<'_>, hits: &mut Found, candidates: &[ReferencePlace]) -> u64 {
    let breaking: Vec<&ReferencePlace> = candidates
        .iter()
        .filter(|c| c.from != c.to && rule.breaks(c.from.as_str(), c.to.as_str()))
        .collect();
    if breaking.is_empty() {
        return 0;
    }
    if breaking.len() < candidates.len() {
        return 1;
    }
    for candidate in breaking {
        hits.entry((candidate.from.clone(), candidate.to.clone()))
            .or_default()
            .push(Place {
                path: candidate.path.clone(),
                span: candidate.span,
            });
    }
    0
}

/// The walk over the uncertain references: like `walk`, but the candidates of one occurrence are
/// judged together, so that a name with an allowed candidate is not a possible violation.
fn walk_uncertain(
    rules: &[Rule<'_>],
    references: &dyn ReferencePlaces,
    snapshot: SnapshotId,
) -> Result<Walked, CodedError> {
    let mut seen = Occurrences {
        rules,
        found: rules.iter().map(|_| Found::new()).collect(),
        narrowed: 0,
        looked_at: 0,
        concerned: vec![0; rules.len()],
        candidates: Vec::new(),
    };
    if rules.is_empty() {
        return Ok(Walked {
            found: seen.found,
            looked_at: 0,
            narrowed: 0,
            concerned: seen.concerned,
        });
    }
    references.for_each_uncertain_reference(snapshot, &mut |reference| seen.push(reference))?;
    seen.settle();
    Ok(Walked {
        found: seen.found,
        looked_at: seen.looked_at,
        narrowed: seen.narrowed,
        concerned: seen.concerned,
    })
}
