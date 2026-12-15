//! The shortest call path between two symbols (ADR 0217): a breadth first search over the
//! references of kind call, read, write and type use that the index holds. The search is a pure function over a closure
//! that lists the outgoing references of one symbol, so it can be tested with a fake index.

use std::collections::{BTreeMap, BTreeSet, VecDeque};

use codeskimr_domain::{Confidence, ReferenceKind, RelativePath, SymbolId};

use crate::consts::{
    PATH_DEFAULT_DEPTH, PATH_DEFAULT_PATHS, PATH_EXTRA_STEPS, PATH_MAX_CANDIDATES, PATH_MAX_DEPTH,
    PATH_MAX_EXPANSIONS, PATH_MAX_PATHS,
};
use crate::error::CodedError;
use crate::ports::{SymbolLabel, UsageEntry};
use crate::root_lookup::Layering;

/// What a search may do.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PathLimits {
    /// Most steps of a path; zero means the default, never more than the maximum.
    pub depth: u32,
    /// Most paths to list; zero means the default, never more than the maximum.
    pub paths: usize,
}

/// The value a caller asked for: the default for zero, never more than the maximum.
fn applied<T: Ord + Default + Copy>(asked: T, (default, maximum): (T, T)) -> T {
    if asked == T::default() {
        default
    } else {
        asked
    }
    .min(maximum)
}

impl PathLimits {
    /// The depth that is searched: the default for zero, never above the maximum.
    #[must_use]
    pub fn depth(self) -> u32 {
        applied(self.depth, (PATH_DEFAULT_DEPTH, PATH_MAX_DEPTH))
    }

    /// The number of paths listed: the default for zero, never above the maximum.
    #[must_use]
    pub fn paths(self) -> usize {
        applied(self.paths, (PATH_DEFAULT_PATHS, PATH_MAX_PATHS))
    }
}

/// One step of a path: a call from one symbol to the next.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PathStep {
    /// The symbol that makes the call.
    pub from: SymbolLabel,
    /// The symbol that is called.
    pub to: SymbolLabel,
    /// File of the call.
    pub path: RelativePath,
    /// Line of the call, counted from 0 as the index counts.
    pub line: u32,
    /// How the symbol is used: a call, a read or write of a field, or the use of a type.
    pub kind: ReferenceKind,
    /// Whether the resolver is sure about the call.
    pub confidence: Confidence,
    /// Whether level 2 produced the reference.
    pub verified: bool,
    /// The other symbols the same place may call, if the call is presumed.
    pub alternatives: Vec<SymbolLabel>,
}

impl PathStep {
    /// Whether the call is only presumed.
    #[must_use]
    pub fn presumed(&self) -> bool {
        self.confidence != Confidence::Certain
    }
}

/// A path from the start to the target.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FoundPath {
    /// The calls in order.
    pub steps: Vec<PathStep>,
}

impl FoundPath {
    /// The names of the layers the path crosses, in order, without a repeat in a row.
    #[must_use]
    pub fn layers(&self, project: &Layering) -> Vec<String> {
        let mut layers: Vec<String> = Vec::new();
        let ends = self.steps.first().map(|first| &first.from);
        for label in ends.into_iter().chain(self.steps.iter().map(|one| &one.to)) {
            let name = project.layer_of(label.qualified_name.as_str());
            if let Some(name) = name.filter(|name| layers.last() != Some(name)) {
                layers.push(name);
            }
        }
        layers
    }

    /// How many steps are only presumed.
    #[must_use]
    pub fn presumed_steps(&self) -> usize {
        self.steps.iter().filter(|step| step.presumed()).count()
    }
}

/// The outcome of a search.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PathOutcome {
    /// The paths, shortest first, then those with fewer presumed steps.
    pub paths: Vec<FoundPath>,
    /// The depth that was searched.
    pub depth: u32,
    /// Whether a limit stopped the search before it was done.
    pub cut: bool,
}

/// The calls out of one symbol, from the index.
type Edges = BTreeMap<SymbolId, Vec<PathStep>>;

/// The place of a call in a file: path, line and column.
type Place = (String, u32, u32);

fn place_of(entry: &UsageEntry) -> Place {
    let at = entry.reference.span.start();
    (entry.path.to_string(), at.line, at.column)
}

/// The step of one reference; a presumed one lists the other symbols its place may reach.
fn step_of(entry: UsageEntry, places: &BTreeMap<Place, Vec<SymbolLabel>>) -> PathStep {
    let alternatives = if entry.reference.confidence == Confidence::Certain {
        Vec::new()
    } else {
        places
            .get(&place_of(&entry))
            .into_iter()
            .flatten()
            .filter(|other| other.id != entry.to.id)
            .cloned()
            .collect()
    };
    PathStep {
        line: entry.reference.span.start().line,
        from: entry.from,
        to: entry.to,
        path: entry.path,
        kind: entry.reference.kind,
        confidence: entry.reference.confidence,
        verified: entry.reference.verified,
        alternatives,
    }
}

/// Whether a reference of this kind is a step of a path: a call, a read or a write of a field and
/// the use of a type. Inheritance, imports and references from tests are not (ADR 0217).
#[must_use]
pub fn is_step_kind(kind: ReferenceKind) -> bool {
    matches!(
        kind,
        ReferenceKind::Call | ReferenceKind::Read | ReferenceKind::Write | ReferenceKind::TypeUse
    )
}

/// The calls and accesses among `entries` as steps, in a fixed order (by name, then line).
fn steps_of(entries: Vec<UsageEntry>) -> Vec<PathStep> {
    let calls: Vec<UsageEntry> = entries
        .into_iter()
        .filter(|one| is_step_kind(one.reference.kind))
        .collect();
    let mut places: BTreeMap<Place, Vec<SymbolLabel>> = BTreeMap::new();
    for entry in &calls {
        places
            .entry(place_of(entry))
            .or_default()
            .push(entry.to.clone());
    }
    let mut steps: Vec<PathStep> = calls
        .into_iter()
        .map(|entry| step_of(entry, &places))
        .collect();
    steps.sort_by(|a, b| {
        (a.to.qualified_name.as_str(), a.line).cmp(&(b.to.qualified_name.as_str(), b.line))
    });
    best_per_target(steps)
}

/// One step per reached symbol: the best of several references to the same symbol is a certain
/// one, then a call before an access, then a verified one, then the first in the file, so a path
/// is not listed once per place.
fn best_per_target(steps: Vec<PathStep>) -> Vec<PathStep> {
    let mut best: BTreeMap<SymbolId, PathStep> = BTreeMap::new();
    for step in steps {
        let rank = |one: &PathStep| {
            (
                one.presumed(),
                one.kind != ReferenceKind::Call,
                !one.verified,
            )
        };
        match best.get(&step.to.id) {
            Some(kept) if rank(kept) <= rank(&step) => {}
            _ => {
                best.insert(step.to.id, step);
            }
        }
    }
    let mut kept: Vec<PathStep> = best.into_values().collect();
    kept.sort_by(|a, b| {
        (a.to.qualified_name.as_str(), a.line).cmp(&(b.to.qualified_name.as_str(), b.line))
    });
    kept
}

/// The calls of all symbols reached so far, level by level, until the target is reached or a
/// limit stops it. Returns whether a limit cut it.
fn explore<F>(
    start: &SymbolLabel,
    target: SymbolId,
    depth: u32,
    outgoing: &mut F,
    edges: &mut Edges,
) -> Result<bool, CodedError>
where
    F: FnMut(&SymbolLabel) -> Result<Vec<UsageEntry>, CodedError>,
{
    let mut seen: BTreeSet<SymbolId> = BTreeSet::from([start.id]);
    let mut queue: VecDeque<(SymbolLabel, u32)> = VecDeque::from([(start.clone(), 0)]);
    let mut expansions = usize::default();
    let mut stop_after: Option<u32> = None;
    while let Some((symbol, level)) = queue.pop_front() {
        if level >= depth || stop_after.is_some_and(|last| level > last) {
            continue;
        }
        if expansions >= PATH_MAX_EXPANSIONS {
            return Ok(true);
        }
        expansions += 1;
        let steps = steps_of(outgoing(&symbol)?);
        for step in &steps {
            if step.to.id == target && stop_after.is_none() {
                stop_after = Some(level + PATH_EXTRA_STEPS);
            }
            if seen.insert(step.to.id) {
                queue.push_back((step.to.clone(), level + 1));
            }
        }
        edges.insert(symbol.id, steps);
    }
    Ok(false)
}

/// How many steps each symbol needs to reach `target` over the explored calls (a breadth first
/// search backwards from the target). A symbol that is not in the map cannot reach it.
fn distances(target: SymbolId, edges: &Edges) -> BTreeMap<SymbolId, usize> {
    let mut back: BTreeMap<SymbolId, Vec<SymbolId>> = BTreeMap::new();
    for step in edges.values().flatten() {
        back.entry(step.to.id).or_default().push(step.from.id);
    }
    let mut dist = BTreeMap::from([(target, usize::default())]);
    let mut queue = VecDeque::from([target]);
    while let Some(at) = queue.pop_front() {
        let next = dist.get(&at).copied().unwrap_or_default() + 1;
        for before in back.get(&at).into_iter().flatten() {
            if !dist.contains_key(before) {
                dist.insert(*before, next);
                queue.push_back(*before);
            }
        }
    }
    dist
}

/// What the enumeration of paths needs besides the calls.
struct Walk<'a> {
    target: SymbolId,
    /// Most steps of a path.
    limit: usize,
    edges: &'a Edges,
    dist: &'a BTreeMap<SymbolId, usize>,
}

/// Every simple path from `at` to `target` of at most `walk.limit` steps, depth first. Only a
/// symbol that can still reach the target within the steps left is entered, so no branch is a
/// dead end. Returns whether the number of paths hit its fixed bound.
fn collect(
    at: SymbolId,
    walk: &Walk<'_>,
    (trail, found): (&mut Vec<PathStep>, &mut Vec<FoundPath>),
) -> bool {
    for step in walk.edges.get(&at).into_iter().flatten() {
        if found.len() >= PATH_MAX_CANDIDATES {
            return true;
        }
        let left = walk.dist.get(&step.to.id).copied();
        let reaches = left.is_some_and(|rest| trail.len() + 1 + rest <= walk.limit);
        let again = step.to.id == at || trail.iter().any(|one| one.from.id == step.to.id);
        if !reaches || again {
            continue;
        }
        trail.push(step.clone());
        if step.to.id == walk.target {
            found.push(FoundPath {
                steps: trail.clone(),
            });
        } else if collect(step.to.id, walk, (trail, found)) {
            return true;
        }
        trail.pop();
    }
    false
}

/// The paths among the explored calls, at most `PATH_EXTRA_STEPS` longer than the shortest;
/// also whether the enumeration was cut by its bound.
fn enumerate(
    start: SymbolId,
    target: SymbolId,
    depth: u32,
    edges: &Edges,
) -> (Vec<FoundPath>, bool) {
    let dist = distances(target, edges);
    let Some(shortest) = dist.get(&start).copied() else {
        return (Vec::new(), false);
    };
    let extra = usize::try_from(PATH_EXTRA_STEPS).unwrap_or(usize::MAX);
    let deepest = usize::try_from(depth).unwrap_or(usize::MAX);
    let walk = Walk {
        target,
        limit: shortest.saturating_add(extra).min(deepest),
        edges,
        dist: &dist,
    };
    let mut found = Vec::new();
    let cut = collect(start, &walk, (&mut Vec::new(), &mut found));
    (found, cut)
}

/// Searches the calls for paths from `start` to `target`.
///
/// # Errors
/// The error of `outgoing`, if the index cannot be read.
pub fn find_paths<F>(
    start: &SymbolLabel,
    target: SymbolId,
    limits: PathLimits,
    mut outgoing: F,
) -> Result<PathOutcome, CodedError>
where
    F: FnMut(&SymbolLabel) -> Result<Vec<UsageEntry>, CodedError>,
{
    let depth = limits.depth();
    let mut edges = Edges::new();
    let explore_cut = explore(start, target, depth, &mut outgoing, &mut edges)?;
    let (mut found, enumerate_cut) = enumerate(start.id, target, depth, &edges);
    found.sort_by(|a, b| {
        let names = |path: &FoundPath| -> Vec<String> {
            path.steps
                .iter()
                .map(|step| step.to.qualified_name.to_string())
                .collect()
        };
        (a.steps.len(), a.presumed_steps(), names(a)).cmp(&(
            b.steps.len(),
            b.presumed_steps(),
            names(b),
        ))
    });
    found.truncate(limits.paths());
    Ok(PathOutcome {
        paths: found,
        depth,
        cut: explore_cut || enumerate_cut,
    })
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;

    use codeskimr_domain::{
        FileId, Position, QualifiedName, Reference, ReferenceId, Span, SymbolKind,
    };

    pub(crate) fn label(id: u64) -> SymbolLabel {
        SymbolLabel {
            id: SymbolId::new(id),
            qualified_name: QualifiedName::new(format!("Demo.S{id}")).unwrap(),
            kind: SymbolKind::Method,
        }
    }

    pub(crate) fn call(from: u64, to: u64, confidence: Confidence, line: u32) -> UsageEntry {
        let at = |column| Position { line, column };
        UsageEntry {
            depth: 1,
            reference: Reference {
                id: ReferenceId::new(from * 100 + to),
                from: SymbolId::new(from),
                to: SymbolId::new(to),
                file: FileId::new(1),
                span: Span::new(at(1), at(5)).unwrap(),
                kind: ReferenceKind::Call,
                confidence,
                verified: false,
            },
            path: RelativePath::new("a.cs").unwrap(),
            from: label(from),
            to: label(to),
        }
    }

    fn graph(
        edges: &[(u64, u64, Confidence)],
    ) -> impl FnMut(&SymbolLabel) -> Result<Vec<UsageEntry>, CodedError> + '_ {
        move |at| {
            Ok(edges
                .iter()
                .enumerate()
                .filter(|(_, edge)| edge.0 == at.id.get())
                .map(|(row, edge)| call(edge.0, edge.1, edge.2, u32::try_from(row).unwrap()))
                .collect())
        }
    }

    fn ids(path: &FoundPath) -> Vec<u64> {
        path.steps.iter().map(|step| step.to.id.get()).collect()
    }

    /// Every symbol of 1 to `nodes` calls every other one.
    fn dense(nodes: u64) -> impl FnMut(&SymbolLabel) -> Result<Vec<UsageEntry>, CodedError> {
        move |at| {
            Ok((1..=nodes)
                .filter(|to| *to != at.id.get())
                .map(|to| call(at.id.get(), to, Confidence::Certain, 1))
                .collect())
        }
    }

    const NO_LIMITS: PathLimits = PathLimits { depth: 0, paths: 0 };

    #[test]
    fn the_shortest_path_comes_first_and_a_longer_one_follows() {
        let edges = [
            (1, 2, Confidence::Certain),
            (2, 4, Confidence::Certain),
            (1, 3, Confidence::Certain),
            (3, 5, Confidence::Certain),
            (5, 4, Confidence::Certain),
        ];
        let out = find_paths(&label(1), SymbolId::new(4), NO_LIMITS, graph(&edges)).unwrap();
        let found: Vec<Vec<u64>> = out.paths.iter().map(ids).collect();
        assert_eq!(found, vec![vec![2, 4], vec![3, 5, 4]]);
        assert!(!out.cut);
    }

    #[test]
    fn a_path_is_as_certain_as_its_weakest_step_and_a_checked_path_wins_a_tie() {
        let edges = [
            (1, 2, Confidence::Probable),
            (2, 4, Confidence::Certain),
            (1, 3, Confidence::Certain),
            (3, 4, Confidence::Certain),
        ];
        let out = find_paths(&label(1), SymbolId::new(4), NO_LIMITS, graph(&edges)).unwrap();
        assert_eq!(ids(&out.paths[0]), vec![3, 4]);
        assert_eq!(out.paths[0].presumed_steps(), 0);
        assert_eq!(out.paths[1].presumed_steps(), 1);
    }

    #[test]
    fn presumed_steps_list_the_other_candidates_of_the_same_place() {
        let one = |to| call(1, to, Confidence::Probable, 7);
        let out = find_paths(&label(1), SymbolId::new(2), NO_LIMITS, |at| {
            Ok(if at.id.get() == 1 {
                vec![one(2), one(3)]
            } else {
                Vec::new()
            })
        })
        .unwrap();
        assert_eq!(out.paths[0].steps[0].alternatives, vec![label(3)]);
    }

    #[test]
    fn a_cycle_does_not_loop_and_a_missing_path_is_an_empty_answer() {
        let edges = [(1, 2, Confidence::Certain), (2, 1, Confidence::Certain)];
        let out = find_paths(&label(1), SymbolId::new(9), NO_LIMITS, graph(&edges)).unwrap();
        assert_eq!(out.paths.len(), 0);
        assert_eq!(out.depth, PATH_DEFAULT_DEPTH);
    }

    #[test]
    fn the_depth_limits_the_search_and_never_exceeds_the_maximum() {
        let edges = [
            (1, 2, Confidence::Certain),
            (2, 3, Confidence::Certain),
            (3, 4, Confidence::Certain),
        ];
        let short = PathLimits { depth: 2, paths: 0 };
        let out = find_paths(&label(1), SymbolId::new(4), short, graph(&edges)).unwrap();
        assert_eq!(out.paths.len(), 0);
        assert_eq!(
            PathLimits {
                depth: 99,
                paths: 99
            }
            .depth(),
            PATH_MAX_DEPTH
        );
        assert_eq!(
            PathLimits {
                depth: 99,
                paths: 99
            }
            .paths(),
            PATH_MAX_PATHS
        );
    }

    #[test]
    fn a_read_a_write_and_a_type_use_are_steps_and_a_call_wins_over_an_access() {
        let with_kind = |to: u64, kind| {
            let mut entry = call(1, to, Confidence::Certain, 0);
            entry.reference.kind = kind;
            entry
        };
        let entries = vec![
            with_kind(2, ReferenceKind::Read),
            with_kind(3, ReferenceKind::Write),
            with_kind(4, ReferenceKind::TypeUse),
            with_kind(5, ReferenceKind::Read),
            with_kind(5, ReferenceKind::Call),
        ];
        for (target, kind) in [
            (2, ReferenceKind::Read),
            (3, ReferenceKind::Write),
            (4, ReferenceKind::TypeUse),
            (5, ReferenceKind::Call),
        ] {
            let out = find_paths(&label(1), SymbolId::new(target), NO_LIMITS, |_| {
                Ok(entries.clone())
            })
            .unwrap();
            assert_eq!(out.paths.len(), 1);
            assert_eq!(out.paths[0].steps[0].kind, kind);
        }
    }

    #[test]
    fn only_calls_and_accesses_are_edges() {
        let mut entry = call(1, 2, Confidence::Certain, 0);
        entry.reference.kind = ReferenceKind::Import;
        let out = find_paths(&label(1), SymbolId::new(2), NO_LIMITS, |_| {
            Ok(vec![entry.clone()])
        })
        .unwrap();
        assert_eq!(out.paths.len(), 0);
    }

    #[test]
    fn two_call_sites_of_the_same_pair_make_one_path_and_the_better_one_is_kept() {
        let out = find_paths(&label(1), SymbolId::new(2), NO_LIMITS, |at| {
            Ok(if at.id.get() == 1 {
                vec![
                    call(1, 2, Confidence::Probable, 3),
                    call(1, 2, Confidence::Certain, 9),
                ]
            } else {
                Vec::new()
            })
        })
        .unwrap();
        assert_eq!(out.paths.len(), 1);
        assert_eq!(out.paths[0].steps[0].confidence, Confidence::Certain);
    }

    #[test]
    fn a_dense_graph_without_a_way_to_the_target_ends_at_once() {
        let out = find_paths(&label(1), SymbolId::new(999), NO_LIMITS, dense(12)).unwrap();
        assert_eq!(out.paths.len(), 0);
    }

    #[test]
    fn a_dense_graph_with_a_target_lists_only_short_paths_and_stays_bounded() {
        let out = find_paths(&label(1), SymbolId::new(12), NO_LIMITS, dense(12)).unwrap();
        assert_eq!(out.paths.len(), PATH_DEFAULT_PATHS);
        assert_eq!(out.paths[0].steps.len(), 1);
    }
}
