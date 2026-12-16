//! The comparison of the symbols of two snapshots of one project (ADR 0097).
//!
//! Pure logic on facts that a store hands over: no database, no snapshot ids. Two symbols are the
//! same symbol when kind, qualified name and parameter types are equal (the key of ADR 0068).
//! The result tells which symbols were *added*, *removed*, *changed* (signature, visibility or
//! content) or *moved* (the same key in another file). A renamed symbol has another key, so it is
//! removed and added. What is left after that is paired once more by name and shape, but only
//! where the pair is unique (ADR 0225); anything less clear stays removed and added. A callable
//! whose parameter list changed (one removed and one added of the same name) is a changed
//! signature, not a removal and an addition (ADR 0247).

use std::collections::{HashMap, HashSet};

use crate::compare_value::differs_in_value_only;
use crate::consts::NAME_SEPARATOR;
use crate::file::{ContentHash, RelativePath};
use crate::qualified_name::QualifiedName;
use crate::signature::signature_parameters;
use crate::symbol::{SymbolId, SymbolKind, Visibility};

/// What the comparison knows of one symbol of one snapshot.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SymbolFact {
    /// Identity within its snapshot.
    pub id: SymbolId,
    /// Kind.
    pub kind: SymbolKind,
    /// Fully qualified name.
    pub qualified_name: QualifiedName,
    /// Signature as written, if any; the parameter types are taken from it.
    pub signature: Option<String>,
    /// Visibility, `None` where the language has no such concept or it is unknown.
    pub visibility: Option<Visibility>,
    /// The file that declares it.
    pub path: RelativePath,
    /// Hash over its tokens; `None` for a symbol that has none (level 2 symbols, for instance).
    pub content_hash: Option<ContentHash>,
}

/// Whether symbols of this kind take part in a comparison: types, callables, properties, fields,
/// constants, events and enum members (ADR 0097, decision 2).
#[must_use]
pub const fn compares_kind(kind: SymbolKind) -> bool {
    kind.is_type()
        || kind.is_callable()
        || matches!(
            kind,
            SymbolKind::Property
                | SymbolKind::Field
                | SymbolKind::Constant
                | SymbolKind::Event
                | SymbolKind::EnumMember
        )
}

/// The key that names a symbol across snapshots: kind, qualified name and parameter types.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct SymbolIdentity {
    /// Kind.
    pub kind: SymbolKind,
    /// Fully qualified name.
    pub name: QualifiedName,
    /// The parameter types as written, in order; tells overloads apart.
    pub parameters: Vec<String>,
}

impl SymbolIdentity {
    /// The key of a symbol of `kind` named `name` with the signature as written, if it has one.
    #[must_use]
    pub fn of(kind: SymbolKind, name: &QualifiedName, signature: Option<&str>) -> Self {
        Self {
            kind,
            name: name.clone(),
            parameters: signature.map(signature_parameters).unwrap_or_default(),
        }
    }
}

impl SymbolFact {
    /// The key of the symbol.
    #[must_use]
    pub fn identity(&self) -> SymbolIdentity {
        SymbolIdentity::of(self.kind, &self.qualified_name, self.signature.as_deref())
    }

    /// Whether the symbol takes part in a comparison: a type, a callable, a property, a field, a
    /// constant, an event or an enum member. Namespaces, modules, parameters and type aliases do
    /// not (ADR 0097, decision 2).
    #[must_use]
    pub const fn takes_part(&self) -> bool {
        compares_kind(self.kind)
    }

    /// The key under which the comparison pairs the symbol: the identity, but only a callable has
    /// parameter types. The brackets in the initializer of a constant (`LIMITS = f(1)`) are no
    /// parameters, and a changed value must not make the constant a removed and a new one.
    fn pairing_key(&self) -> SymbolIdentity {
        let mut key = self.identity();
        if !self.kind.is_callable() {
            key.parameters.clear();
        }
        key
    }

    /// The place of the symbol in the output: file, name, then id.
    fn place(&self) -> (&str, &str, SymbolId) {
        (self.path.as_str(), self.qualified_name.as_str(), self.id)
    }
}

/// Why a symbol counts as changed.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ChangeReason {
    /// The signature text differs.
    Signature,
    /// The visibility differs; `narrowed` is set when the symbol is less visible than before.
    Visibility {
        /// Whether the new visibility is narrower than the old one.
        narrowed: bool,
    },
    /// Only the content hash differs: the signature and the visibility are the same.
    Content,
    /// A constant has another value of the same kind and nothing else differs (ADR 0225): its
    /// usages cannot break, and are a hint at most.
    Value,
}

impl ChangeReason {
    /// Whether usages of the symbol can break by this reason: a signature or a visibility
    /// change does, a change of the body or of the value of a constant does not.
    #[must_use]
    pub const fn can_break_usages(self) -> bool {
        !matches!(self, Self::Content | Self::Value)
    }
}

/// One symbol that exists in both snapshots, with what differs.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Matched {
    /// The symbol in the base snapshot.
    pub base: SymbolFact,
    /// The symbol in the target snapshot.
    pub target: SymbolFact,
    /// What differs; empty for a symbol that only moved.
    pub reasons: Vec<ChangeReason>,
    /// Whether the pair was found by name and shape, not by the key (ADR 0225): the qualified
    /// name differs, so the pair is a well-founded guess and the screens say so.
    pub by_shape: bool,
}

/// Why the usages of a base symbol are looked at (ADR 0097, decision 4).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ImpactCause {
    /// The symbol is gone.
    Removed,
    /// The signature or the visibility changed.
    Changed(Vec<ChangeReason>),
    /// The symbol moved to another name by name and shape and changed in nothing else (ADR 0225):
    /// its usages must still find it, which the target scan tells.
    Moved,
}

/// A symbol of the base snapshot whose usages a change can break.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ImpactSubject {
    /// The symbol as the base snapshot has it.
    pub symbol: SymbolFact,
    /// Why its usages are looked at.
    pub cause: ImpactCause,
    /// The symbol as the target snapshot has it, for the cause [`ImpactCause::Moved`].
    pub moved_to: Option<SymbolFact>,
}

/// The difference between two snapshots, every list in the order of file, name and id.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Comparison {
    /// Symbols only the target has.
    pub added: Vec<SymbolFact>,
    /// Symbols only the base has.
    pub removed: Vec<SymbolFact>,
    /// Symbols of both that differ in place, with the reasons.
    pub changed: Vec<Matched>,
    /// Symbols with the same key in another file.
    pub moved: Vec<Matched>,
}

impl Comparison {
    /// The symbols of the base snapshot that the comparison changed, moved or removed: a usage
    /// that sits in one of them counts as adapted.
    #[must_use]
    pub fn touched_in_base(&self) -> HashSet<SymbolId> {
        let removed = self.removed.iter().map(|fact| fact.id);
        let changed = self.changed.iter().map(|matched| matched.base.id);
        let moved = self.moved.iter().map(|moved| moved.base.id);
        removed.chain(changed).chain(moved).collect()
    }

    /// The symbols whose usages a change can break: the removed ones and those
    /// that changed in signature or visibility (also when they moved). Content-only changes and
    /// added symbols have none.
    #[must_use]
    pub fn impact_subjects(&self) -> Vec<ImpactSubject> {
        let removed = self.removed.iter().map(|fact| ImpactSubject {
            symbol: fact.clone(),
            cause: ImpactCause::Removed,
            moved_to: None,
        });
        let changed = self.changed.iter().filter_map(breaking);
        let moved = self.moved.iter().filter_map(|matched| {
            breaking(matched).or_else(|| matched.by_shape.then(|| moved_by_shape(matched)))
        });
        removed.chain(changed).chain(moved).collect()
    }

    /// Whether the two snapshots have the same symbols in the same state.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.added.is_empty()
            && self.removed.is_empty()
            && self.changed.is_empty()
            && self.moved.is_empty()
    }

    fn sort(&mut self) {
        self.added.sort_by(|a, b| a.place().cmp(&b.place()));
        self.removed.sort_by(|a, b| a.place().cmp(&b.place()));
        self.changed
            .sort_by(|a, b| a.target.place().cmp(&b.target.place()));
        self.moved
            .sort_by(|a, b| a.target.place().cmp(&b.target.place()));
    }
}

/// The subject of a pair whose signature or visibility changed, if it did.
fn breaking(matched: &Matched) -> Option<ImpactSubject> {
    let reasons: Vec<ChangeReason> = matched
        .reasons
        .iter()
        .copied()
        .filter(|reason| reason.can_break_usages())
        .collect();
    (!reasons.is_empty()).then(|| ImpactSubject {
        symbol: matched.base.clone(),
        cause: ImpactCause::Changed(reasons),
        moved_to: None,
    })
}

/// The subject of a pair found by name and shape that changed in nothing a usage can break.
fn moved_by_shape(matched: &Matched) -> ImpactSubject {
    ImpactSubject {
        symbol: matched.base.clone(),
        cause: ImpactCause::Moved,
        moved_to: Some(matched.target.clone()),
    }
}

/// Whether `to` shows the symbol to fewer than `from` did; the order of [`Visibility::ALL`] runs
/// from the most to the least visible one. Unknown visibilities are not compared.
fn narrows(from: Option<Visibility>, to: Option<Visibility>) -> bool {
    let rank = |visibility: Visibility| Visibility::ALL.iter().position(|v| *v == visibility);
    match (from.and_then(rank), to.and_then(rank)) {
        (Some(before), Some(after)) => after > before,
        _ => false,
    }
}

/// `Value` for a constant that has another value of the same kind, else `Signature`.
fn signature_reason(base: &SymbolFact, target: &SymbolFact) -> ChangeReason {
    match (&base.signature, &target.signature) {
        (Some(before), Some(after)) if differs_in_value_only(base.kind, before, after) => {
            ChangeReason::Value
        }
        _ => ChangeReason::Signature,
    }
}

/// What differs between the two sides of a pair.
fn reasons_of(base: &SymbolFact, target: &SymbolFact) -> Vec<ChangeReason> {
    let mut reasons = Vec::new();
    if base.signature != target.signature {
        reasons.push(signature_reason(base, target));
    }
    if base.visibility != target.visibility {
        reasons.push(ChangeReason::Visibility {
            narrowed: narrows(base.visibility, target.visibility),
        });
    }
    let both_hashed = base.content_hash.is_some() && target.content_hash.is_some();
    if reasons.is_empty() && both_hashed && base.content_hash != target.content_hash {
        reasons.push(ChangeReason::Content);
    }
    reasons
}

type Group<'a> = Vec<&'a SymbolFact>;

/// The participating symbols by key, each group in the order of the ids.
fn group_by_identity(facts: &[SymbolFact]) -> HashMap<SymbolIdentity, Group<'_>> {
    let mut groups: HashMap<SymbolIdentity, Group<'_>> = HashMap::new();
    for fact in facts.iter().filter(|fact| fact.takes_part()) {
        groups.entry(fact.pairing_key()).or_default().push(fact);
    }
    for group in groups.values_mut() {
        group.sort_by_key(|fact| fact.id);
    }
    groups
}

/// The symbols of the groups that no key pairs, and the pairs.
#[derive(Default)]
struct Paired<'a> {
    pairs: Vec<(&'a SymbolFact, &'a SymbolFact)>,
    removed: Group<'a>,
    added: Group<'a>,
}

/// Pairs the symbols of one key: first those in the same file, in the order of the ids, then the
/// two that are left if there is exactly one on each side (it moved). More than that is not
/// guessed: the rest stays removed and added.
fn pair_group<'a>(bases: Group<'a>, mut targets: Group<'a>) -> Paired<'a> {
    let mut paired = Paired::default();
    let mut open = Vec::new();
    for base in bases {
        match targets.iter().position(|target| target.path == base.path) {
            Some(at) => paired.pairs.push((base, targets.remove(at))),
            None => open.push(base),
        }
    }
    match (open.pop(), targets.pop()) {
        (Some(base), Some(target)) if open.is_empty() && targets.is_empty() => {
            paired.pairs.push((base, target));
        }
        (base, target) => {
            paired.removed.extend(open.into_iter().chain(base));
            paired.added.extend(targets.into_iter().chain(target));
        }
    }
    paired
}

/// Compares the symbols of a base snapshot with those of a target snapshot.
///
/// Only the symbols that [`SymbolFact::takes_part`] are looked at. The result lists every
/// symbol once: a moved symbol is not also removed and added.
#[must_use]
pub fn compare_symbols(base: &[SymbolFact], target: &[SymbolFact]) -> Comparison {
    let mut targets = group_by_identity(target);
    let mut paired = Paired::default();
    for (key, bases) in group_by_identity(base) {
        let found = pair_group(bases, targets.remove(&key).unwrap_or_default());
        paired.pairs.extend(found.pairs);
        paired.removed.extend(found.removed);
        paired.added.extend(found.added);
    }
    paired.added.extend(targets.into_values().flatten());
    let by_shape = pair_by_shape(&mut paired.removed, &mut paired.added);
    paired
        .pairs
        .extend(pair_by_name(&mut paired.removed, &mut paired.added));
    let mut comparison = Comparison {
        added: paired.added.into_iter().cloned().collect(),
        removed: paired.removed.into_iter().cloned().collect(),
        ..Comparison::default()
    };
    for (base, target) in paired.pairs {
        sort_pair(&mut comparison, base, target);
    }
    for (base, target) in by_shape {
        comparison.moved.push(Matched {
            base: base.clone(),
            target: target.clone(),
            reasons: reasons_of(base, target),
            by_shape: true,
        });
    }
    comparison.sort();
    comparison
}

/// Files a pair under moved (another file) or changed (reasons), or drops it if the
/// two sides are the same.
fn sort_pair(comparison: &mut Comparison, base: &SymbolFact, target: &SymbolFact) {
    let matched = Matched {
        base: base.clone(),
        target: target.clone(),
        reasons: reasons_of(base, target),
        by_shape: false,
    };
    if base.path != target.path {
        comparison.moved.push(matched);
    } else if !matched.reasons.is_empty() {
        comparison.changed.push(matched);
    }
}

/// What a type or a function has to share with its other side to be paired by shape: its kind, its
/// last name, its parameter types and its signature text.
#[derive(PartialEq, Eq, Hash)]
struct ShapeKey<'a> {
    kind: SymbolKind,
    name: &'a str,
    parameters: Vec<String>,
    signature: Option<&'a str>,
}

/// The last segment of a qualified name.
fn simple_name(name: &QualifiedName) -> &str {
    name.as_str()
        .rsplit_once(NAME_SEPARATOR)
        .map_or(name.as_str(), |(_, last)| last)
}

/// Whether a symbol of this kind is paired on its own; a member is paired through its holder.
const fn pairs_alone(kind: SymbolKind) -> bool {
    kind.is_type() || matches!(kind, SymbolKind::Function)
}

fn shape_key(fact: &SymbolFact) -> ShapeKey<'_> {
    ShapeKey {
        kind: fact.kind,
        name: simple_name(&fact.qualified_name),
        parameters: fact.pairing_key().parameters,
        signature: fact.signature.as_deref(),
    }
}

/// The types and functions that exist once among `removed` and once among `added` under the same
/// shape: the pairs, taken out of both lists.
fn unique_by_shape<'a>(
    removed: &mut Group<'a>,
    added: &mut Group<'a>,
) -> Vec<(&'a SymbolFact, &'a SymbolFact)> {
    let mut counts: HashMap<ShapeKey<'_>, (Group<'a>, Group<'a>)> = HashMap::new();
    for fact in removed
        .iter()
        .copied()
        .filter(|fact| pairs_alone(fact.kind))
    {
        counts.entry(shape_key(fact)).or_default().0.push(fact);
    }
    for fact in added.iter().copied().filter(|fact| pairs_alone(fact.kind)) {
        counts.entry(shape_key(fact)).or_default().1.push(fact);
    }
    let pairs: Vec<_> = counts
        .into_values()
        .filter_map(|sides| match sides {
            (before, after) if before.len() == 1 && after.len() == 1 => {
                before.first().copied().zip(after.first().copied())
            }
            _ => None,
        })
        .collect();
    removed.retain(|fact| !pairs.iter().any(|(base, _)| base.id == fact.id));
    added.retain(|fact| !pairs.iter().any(|(_, target)| target.id == fact.id));
    pairs
}

/// The callables that exist once among `removed` and once among `added` under the same kind and
/// the same qualified name (ADR 0247): their parameter list changed, so the key no longer matches,
/// but nothing else could be meant. The pairs are taken out of both lists.
fn pair_by_name<'a>(
    removed: &mut Group<'a>,
    added: &mut Group<'a>,
) -> Vec<(&'a SymbolFact, &'a SymbolFact)> {
    let mut sides: HashMap<(SymbolKind, &str), (Group<'a>, Group<'a>)> = HashMap::new();
    for fact in removed
        .iter()
        .copied()
        .filter(|fact| fact.kind.is_callable())
    {
        sides
            .entry((fact.kind, fact.qualified_name.as_str()))
            .or_default()
            .0
            .push(fact);
    }
    for fact in added.iter().copied().filter(|fact| fact.kind.is_callable()) {
        sides
            .entry((fact.kind, fact.qualified_name.as_str()))
            .or_default()
            .1
            .push(fact);
    }
    let pairs: Vec<_> = sides
        .into_values()
        .filter_map(|sides| match sides {
            (before, after) if before.len() == 1 && after.len() == 1 => {
                before.first().copied().zip(after.first().copied())
            }
            _ => None,
        })
        .collect();
    removed.retain(|fact| !pairs.iter().any(|(base, _)| base.id == fact.id));
    added.retain(|fact| !pairs.iter().any(|(_, target)| target.id == fact.id));
    pairs
}

/// The pair for a symbol whose holder was paired: the added symbol of the same kind and parameters
/// that has the name the member would have in the holder's new home.
fn follow_holder<'a>(
    base: &SymbolFact,
    homes: &HashMap<&'a str, &'a str>,
    added: &Group<'a>,
) -> Option<&'a SymbolFact> {
    let home = homes.get(base.qualified_name.enclosing()?)?;
    let name = format!(
        "{home}{NAME_SEPARATOR}{}",
        simple_name(&base.qualified_name)
    );
    let parameters = base.pairing_key().parameters;
    added.iter().copied().find(|target| {
        target.kind == base.kind
            && target.qualified_name.as_str() == name
            && target.pairing_key().parameters == parameters
    })
}

/// Pairs what the key left over (ADR 0225): a type or function that is unique by name and shape,
/// then, over and over, the members and nested types of the pairs, by the name they have in the
/// new home. A pair is a move; the lists lose both symbols.
fn pair_by_shape<'a>(
    removed: &mut Group<'a>,
    added: &mut Group<'a>,
) -> Vec<(&'a SymbolFact, &'a SymbolFact)> {
    let mut pairs = unique_by_shape(removed, added);
    loop {
        let homes: HashMap<&str, &str> = pairs
            .iter()
            .filter(|(base, _)| base.kind.is_type())
            .map(|(base, target)| (base.qualified_name.as_str(), target.qualified_name.as_str()))
            .collect();
        let found: Vec<_> = removed
            .iter()
            .copied()
            .filter_map(|base| Some((base, follow_holder(base, &homes, added)?)))
            .collect();
        if found.is_empty() {
            return pairs;
        }
        removed.retain(|fact| !found.iter().any(|(base, _)| base.id == fact.id));
        added.retain(|fact| !found.iter().any(|(_, target)| target.id == fact.id));
        pairs.extend(found);
    }
}
