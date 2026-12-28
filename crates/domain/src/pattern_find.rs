//! Finding design patterns in the facts of a scan (ADR 0152). The facts are types with their
//! direct bases, the types their members use and the shape of their members; the rules of
//! [`PatternRule`] say which structure is a pattern. Only direct relations count. A place is
//! `certain` when a name hint agrees with the structure and `probable` otherwise.
//!
//! The result is a hint, not a verdict. Nothing here reads a file or a database.

use std::collections::HashMap;

use crate::consts::{HINT_IGNORED, PATTERN_PLACE_LIMIT};
use crate::glob::glob_matches;
use crate::pattern_rule::{
    PatternCertainty, PatternDemand, PatternRole, PatternRule, PatternShape,
};
use crate::symbol::{SymbolId, SymbolKind, Visibility};

/// The shape of one member of a type.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MemberFacts {
    /// The member.
    pub id: SymbolId,
    /// Its simple name.
    pub name: String,
    /// Its kind.
    pub kind: SymbolKind,
    /// Whether it is static.
    pub is_static: bool,
    /// Its visibility, if the language has one.
    pub visibility: Option<Visibility>,
    /// The members it overrides by a reference of the scan.
    pub overrides: Vec<SymbolId>,
    /// The types its declared return type names.
    pub returns: Vec<SymbolId>,
}

/// One type with what the rules ask about it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TypeFacts {
    /// The type.
    pub id: SymbolId,
    /// Its simple name.
    pub name: String,
    /// Its qualified name.
    pub qualified_name: String,
    /// Its kind.
    pub kind: SymbolKind,
    /// The path of its file.
    pub path: String,
    /// Whether it is static: a Kotlin `object` or a static class.
    pub is_static: bool,
    /// The types it extends or implements directly.
    pub bases: Vec<SymbolId>,
    /// The types that its members use (fields, parameters, return types).
    pub held: Vec<SymbolId>,
    /// The types of its fields and of the parameters of its constructors: what an instance keeps.
    pub kept: Vec<SymbolId>,
    /// The types written in the declarations of its fields where the symbol of the field starts at
    /// its name (Java, C#), so that the use is assigned to the type and `kept` does not hold it.
    /// Only the rules that look for a wrapper count it as kept; a holder of a family needs `kept`.
    pub declared: Vec<SymbolId>,
    /// Whether a member of the type uses the type itself (a list of its own children).
    pub holds_itself: bool,
    /// Its members.
    pub members: Vec<MemberFacts>,
}

/// One symbol in the role it plays in a pattern.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PatternPlace {
    /// The id of the pattern.
    pub pattern: &'static str,
    /// The part the symbol plays.
    pub role: PatternRole,
    /// The symbol.
    pub symbol: SymbolId,
    /// Its qualified name.
    pub qualified_name: String,
    /// Its kind.
    pub kind: SymbolKind,
    /// The path of its file.
    pub path: String,
    /// How sure the place is.
    pub certainty: PatternCertainty,
    /// Whether the rule of the pattern is not measured yet (ADR 0152).
    pub experimental: bool,
    /// Whether a name hint of the rule matched.
    pub named: bool,
    /// The base (or the type) that the places of one find have in common.
    pub group: SymbolId,
}

/// The answer of one search.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct PatternsFound {
    /// The places, ordered by pattern and qualified name.
    pub places: Vec<PatternPlace>,
    /// How many places were left out at the limit.
    pub left_out: usize,
}

/// What a find needs at hand: the types by id and the direct variants of each type.
struct Index<'a> {
    by_id: HashMap<SymbolId, &'a TypeFacts>,
    variants: HashMap<SymbolId, Vec<&'a TypeFacts>>,
    holders: HashMap<SymbolId, Vec<&'a TypeFacts>>,
}

impl<'a> Index<'a> {
    fn of(types: &'a [TypeFacts]) -> Self {
        let mut variants: HashMap<SymbolId, Vec<&TypeFacts>> = HashMap::new();
        let mut holders: HashMap<SymbolId, Vec<&TypeFacts>> = HashMap::new();
        for found in types {
            for base in &found.bases {
                variants.entry(*base).or_default().push(found);
            }
            for held in &found.held {
                holders.entry(*held).or_default().push(found);
            }
        }
        Self {
            by_id: types.iter().map(|found| (found.id, found)).collect(),
            variants,
            holders,
        }
    }

    fn variants_of(&self, base: SymbolId) -> &[&'a TypeFacts] {
        self.variants.get(&base).map_or(&[], Vec::as_slice)
    }

    fn holders_of(&self, held: SymbolId) -> &[&'a TypeFacts] {
        self.holders.get(&held).map_or(&[], Vec::as_slice)
    }
}

/// Whether `name` matches one of the globs, ignoring case and the character `_`.
fn hinted(name: &str, globs: &[&str]) -> bool {
    let plain = |text: &str| -> String {
        text.chars()
            .filter(|sign| *sign != HINT_IGNORED)
            .flat_map(char::to_lowercase)
            .collect()
    };
    let name = plain(name);
    globs.iter().any(|glob| glob_matches(&plain(glob), &name))
}

/// Whether a member list holds a member that the rule's member hints ask for.
fn has_hinted_member(rule: &PatternRule, members: &[MemberFacts]) -> bool {
    rule.member_hints.is_empty()
        || members
            .iter()
            .any(|member| hinted(&member.name, rule.member_hints))
}

fn certainty(sure: bool) -> PatternCertainty {
    if sure {
        PatternCertainty::Certain
    } else {
        PatternCertainty::Probable
    }
}

fn place(
    rule: &PatternRule,
    part: PatternRole,
    found: &TypeFacts,
    group: SymbolId,
    sure: bool,
) -> PatternPlace {
    PatternPlace {
        pattern: rule.id,
        role: part,
        symbol: found.id,
        qualified_name: found.qualified_name.clone(),
        kind: found.kind,
        path: found.path.clone(),
        certainty: certainty(sure && rule.measured),
        experimental: !rule.measured,
        named: sure,
        group,
    }
}

/// The members of a type that carry behaviour: methods and functions that are not static.
fn behaviour(found: &TypeFacts) -> Vec<&MemberFacts> {
    found
        .members
        .iter()
        .filter(|member| matches!(member.kind, SymbolKind::Method | SymbolKind::Function))
        .filter(|member| !member.is_static)
        .collect()
}

/// The direct variants of `base` that replace a method of it, if the rule asks for that (ADR
/// 0227); all variants otherwise. A base without a method has no behaviour to replace.
fn replacing<'a>(
    rule: &PatternRule,
    base: &TypeFacts,
    variants: &[&'a TypeFacts],
) -> Vec<&'a TypeFacts> {
    if !rule.demands(PatternDemand::Override) {
        return variants.to_vec();
    }
    let own = behaviour(base);
    variants
        .iter()
        .copied()
        .filter(|variant| overrides_member(variant, &own))
        .collect()
}

/// Whether a base of this kind may start a place: a plain class needs a type hint if the rule
/// says so.
fn may_base(rule: &PatternRule, base: &TypeFacts) -> bool {
    rule.base_kinds.contains(&base.kind)
        && !(rule.demands(PatternDemand::HintedClass)
            && base.kind == SymbolKind::Class
            && !hinted(&base.name, rule.type_hints))
}

/// The places of a base and of its variants, as one group around the base.
fn base_with_variants<V: std::borrow::Borrow<TypeFacts>>(
    rule: &PatternRule,
    base: &TypeFacts,
    variants: &[V],
    sure: bool,
) -> Vec<PatternPlace> {
    let mut places = vec![place(rule, PatternRole::Base, base, base.id, sure)];
    places.extend(
        variants
            .iter()
            .map(|found| place(rule, PatternRole::Variant, found.borrow(), base.id, sure)),
    );
    places
}

/// A base with enough direct variants and a holder outside the family.
fn family(rule: &PatternRule, types: &[TypeFacts], index: &Index<'_>) -> Vec<PatternPlace> {
    let mut places = Vec::new();
    for base in types.iter().filter(|found| may_base(rule, found)) {
        let variants = replacing(rule, base, index.variants_of(base.id));
        let variants = variants.as_slice();
        let named = rule.demands(PatternDemand::NamedBase) && hinted(&base.name, rule.type_hints);
        let holders: Vec<&TypeFacts> = index
            .holders_of(base.id)
            .iter()
            .copied()
            .filter(|found| found.id != base.id)
            .filter(|found| !index.variants_of(base.id).iter().any(|v| v.id == found.id))
            .filter(|found| named || has_hinted_member(rule, &found.members))
            .filter(|found| {
                (!named && !rule.member_hints.is_empty())
                    || !rule.demands(PatternDemand::Override)
                    || found.kept.contains(&base.id)
            })
            .collect();
        if variants.len() < rule.min_variants || (holders.is_empty() && !named) {
            continue;
        }
        let sure = hinted(&base.name, rule.type_hints);
        places.extend(base_with_variants(rule, base, variants, sure));
        places.extend(
            holders
                .iter()
                .map(|found| place(rule, PatternRole::Holder, found, base.id, sure)),
        );
    }
    places
}

/// A variant that keeps another one of its own base as a member.
fn wrapper(rule: &PatternRule, types: &[TypeFacts], index: &Index<'_>) -> Vec<PatternPlace> {
    let mut places = Vec::new();
    for found in types {
        let kept = if rule.demands(PatternDemand::Override) {
            &found.kept
        } else {
            &found.held
        };
        let keeps = |base: &SymbolId| kept.contains(base) || found.declared.contains(base);
        for base in found.bases.iter().filter(|base| keeps(base)) {
            let Some(base) = index
                .by_id
                .get(base)
                .filter(|b| rule.base_kinds.contains(&b.kind))
            else {
                continue;
            };
            if rule.demands(PatternDemand::Override) && !overrides_member(found, &behaviour(base)) {
                continue;
            }
            let sure = hinted(&found.name, rule.type_hints) || hinted(&base.name, rule.type_hints);
            places.push(place(rule, PatternRole::Wrapper, found, base.id, sure));
            places.push(place(rule, PatternRole::Base, base, base.id, sure));
        }
    }
    places
}

/// Whether the member is a hidden constructor.
fn hides_constructor(member: &MemberFacts) -> bool {
    member.kind == SymbolKind::Constructor
        && matches!(
            member.visibility,
            Some(Visibility::Private | Visibility::Protected)
        )
}

/// Whether the member is a static accessor that the rule's member hints name.
fn hands_out(rule: &PatternRule, member: &MemberFacts) -> bool {
    member.is_static
        && member.kind != SymbolKind::Constructor
        && (rule.member_hints.is_empty() || hinted(&member.name, rule.member_hints))
}

/// Whether the member is a field or a constant that the rule's member hints name: the place where
/// the instance is kept.
fn keeps_instance(rule: &PatternRule, member: &MemberFacts) -> bool {
    matches!(member.kind, SymbolKind::Field | SymbolKind::Constant)
        && !rule.member_hints.is_empty()
        && hinted(&member.name, rule.member_hints)
}

/// Whether a type is one instance by its structure (ADR 0227, amendment 2026-12-16): a hidden constructor and an
/// accessor; an accessor next to the field that keeps the instance (Python has no hidden
/// constructor); or a static type of the kind of a Kotlin `object` whose name says so.
fn is_single(rule: &PatternRule, found: &TypeFacts) -> bool {
    let accessor = found.members.iter().any(|member| hands_out(rule, member));
    let hidden = found.members.iter().any(hides_constructor);
    let kept = found
        .members
        .iter()
        .any(|member| keeps_instance(rule, member));
    (accessor && (hidden || kept)) || (found.is_static && hinted(&found.name, rule.type_hints))
}

/// A type that is one instance of its own, with an accessor that hands it out.
fn single_instance(rule: &PatternRule, types: &[TypeFacts]) -> Vec<PatternPlace> {
    types
        .iter()
        .filter(|found| rule.base_kinds.contains(&found.kind))
        .filter(|found| is_single(rule, found))
        .map(|found| {
            place(
                rule,
                PatternRole::Instance,
                found,
                found.id,
                hinted(&found.name, rule.type_hints),
            )
        })
        .collect()
}

/// Whether `variant` overrides a member of `base`: by a reference of the scan or by the same name.
fn overrides_member(variant: &TypeFacts, base: &[&MemberFacts]) -> bool {
    variant.members.iter().any(|member| {
        base.iter()
            .any(|own| member.overrides.contains(&own.id) || member.name == own.name)
    })
}

/// A base with a hinted member that enough direct variants override.
fn override_family(
    rule: &PatternRule,
    types: &[TypeFacts],
    index: &Index<'_>,
) -> Vec<PatternPlace> {
    let mut places = Vec::new();
    for base in types
        .iter()
        .filter(|found| rule.base_kinds.contains(&found.kind))
    {
        let own: Vec<&MemberFacts> = base
            .members
            .iter()
            .filter(|member| !member.is_static && hinted(&member.name, rule.member_hints))
            .collect();
        let changing: Vec<&TypeFacts> = index
            .variants_of(base.id)
            .iter()
            .copied()
            .filter(|variant| overrides_member(variant, &own))
            .collect();
        if own.is_empty() || changing.len() < rule.min_variants {
            continue;
        }
        let sure = hinted(&base.name, rule.type_hints);
        places.push(place(rule, PatternRole::Creator, base, base.id, sure));
        places.extend(
            changing
                .iter()
                .map(|found| place(rule, PatternRole::Variant, found, base.id, sure)),
        );
    }
    places
}

/// A hinted variant that keeps a type outside its own bases: the wrapper of another interface.
fn delegator(rule: &PatternRule, types: &[TypeFacts], index: &Index<'_>) -> Vec<PatternPlace> {
    let mut places = Vec::new();
    for found in types.iter().filter(|t| hinted(&t.name, rule.type_hints)) {
        let adapts = found
            .held
            .iter()
            .any(|held| *held != found.id && !found.bases.contains(held));
        if !adapts {
            continue;
        }
        let bases: Vec<&TypeFacts> = found
            .bases
            .iter()
            .filter_map(|id| index.by_id.get(id).copied())
            .filter(|base| rule.base_kinds.contains(&base.kind))
            .collect();
        // An adapter that implements no interface of the project gives its callers a plain class
        // over the foreign type: the type alone is the place.
        if bases.is_empty() && found.bases.is_empty() {
            places.push(place(rule, PatternRole::Wrapper, found, found.id, true));
        }
        for base in bases {
            places.push(place(rule, PatternRole::Wrapper, found, base.id, true));
            places.push(place(rule, PatternRole::Base, base, base.id, true));
        }
    }
    places
}

/// A type with a hinted name that has a hinted member, such as a builder with a `build` method.
fn named_type(rule: &PatternRule, types: &[TypeFacts]) -> Vec<PatternPlace> {
    types
        .iter()
        .filter(|found| rule.base_kinds.contains(&found.kind))
        .filter(|found| hinted(&found.name, rule.type_hints))
        .filter(|found| has_hinted_member(rule, &found.members))
        .map(|found| place(rule, PatternRole::Base, found, found.id, true))
        .collect()
}

/// A base that keeps its own type as a member and has enough direct variants: a composite whose
/// children are held by the base (`List<Letter>` in `Letter`), as Java writes it.
fn container(rule: &PatternRule, types: &[TypeFacts], index: &Index<'_>) -> Vec<PatternPlace> {
    let mut places = Vec::new();
    for base in types
        .iter()
        .filter(|found| found.holds_itself && rule.base_kinds.contains(&found.kind))
    {
        let variants = index.variants_of(base.id);
        if variants.len() < rule.min_variants {
            continue;
        }
        let sure = hinted(&base.name, rule.type_hints);
        places.extend(base_with_variants(rule, base, variants, sure));
    }
    places
}

/// A hinted type that keeps at least `min_variants` other types as members.
fn hub(rule: &PatternRule, types: &[TypeFacts]) -> Vec<PatternPlace> {
    types
        .iter()
        .filter(|found| hinted(&found.name, rule.type_hints))
        .filter(|found| {
            let mut held: Vec<SymbolId> = found
                .held
                .iter()
                .copied()
                .filter(|h| *h != found.id)
                .collect();
            held.sort();
            held.dedup();
            held.len() >= rule.min_variants
        })
        .map(|found| place(rule, PatternRole::Holder, found, found.id, true))
        .collect()
}

/// A type with a hinted member whose return type is a base with enough direct variants: a factory
/// that hands out one of several replaceable types (ADR 0227). The registry or the branch inside
/// is not looked at.
fn producer(rule: &PatternRule, types: &[TypeFacts], index: &Index<'_>) -> Vec<PatternPlace> {
    let mut places = Vec::new();
    for maker in types.iter().filter(|found| {
        matches!(
            found.kind,
            SymbolKind::Class | SymbolKind::Struct | SymbolKind::Function
        )
    }) {
        let returned = maker
            .members
            .iter()
            .filter(|member| hinted(&member.name, rule.member_hints))
            .flat_map(|member| member.returns.iter().copied());
        for product in returned
            .filter(|id| *id != maker.id)
            .filter_map(|id| index.by_id.get(&id))
        {
            let variants = index.variants_of(product.id);
            if variants.len() < rule.min_variants {
                continue;
            }
            let sure = hinted(&maker.name, rule.type_hints);
            places.push(place(rule, PatternRole::Creator, maker, product.id, sure));
            places.push(place(rule, PatternRole::Base, product, product.id, sure));
            places.extend(
                variants
                    .iter()
                    .map(|found| place(rule, PatternRole::Variant, found, product.id, sure)),
            );
        }
    }
    places
}

fn find_one(rule: &PatternRule, types: &[TypeFacts], index: &Index<'_>) -> Vec<PatternPlace> {
    let mut places = find_shape(rule, rule.shape, types, index);
    if let Some(also) = rule.also {
        places.extend(find_shape(rule, also, types, index));
    }
    if rule.hint_required {
        places.retain(|place| place.named);
    }
    places
}

fn find_shape(
    rule: &PatternRule,
    shape: PatternShape,
    types: &[TypeFacts],
    index: &Index<'_>,
) -> Vec<PatternPlace> {
    match shape {
        PatternShape::Family => family(rule, types, index),
        PatternShape::Wrapper => wrapper(rule, types, index),
        PatternShape::SingleInstance => single_instance(rule, types),
        PatternShape::OverrideFamily => override_family(rule, types, index),
        PatternShape::Delegator => delegator(rule, types, index),
        PatternShape::Hub => hub(rule, types),
        PatternShape::Container => container(rule, types, index),
        PatternShape::NamedType => named_type(rule, types),
        PatternShape::Producer => producer(rule, types, index),
    }
}

/// Finds the places of every rule in `types`. The places are ordered by pattern, qualified name
/// and role; a symbol that plays the same role twice in one pattern shows once. The answer is cut
/// at the limit and says how many places it left out.
#[must_use]
pub fn find_patterns(rules: &[PatternRule], types: &[TypeFacts]) -> PatternsFound {
    cut_at_limit(all_places(rules, types))
}

/// Every place of every rule, ordered by pattern, qualified name and role, before the cut.
pub(crate) fn all_places(rules: &[PatternRule], types: &[TypeFacts]) -> Vec<PatternPlace> {
    let index = Index::of(types);
    let mut places: Vec<PatternPlace> = rules
        .iter()
        .flat_map(|rule| find_one(rule, types, &index))
        .collect();
    places.sort_by(|a, b| {
        (a.pattern, &a.qualified_name, a.role, a.group).cmp(&(
            b.pattern,
            &b.qualified_name,
            b.role,
            b.group,
        ))
    });
    places.dedup_by(|a, b| {
        (a.pattern, a.symbol, a.role, a.group) == (b.pattern, b.symbol, b.role, b.group)
    });
    places
}

/// Cuts the places at the limit and says how many it left out.
pub(crate) fn cut_at_limit(mut places: Vec<PatternPlace>) -> PatternsFound {
    let left_out = places.len().saturating_sub(PATTERN_PLACE_LIMIT);
    places.truncate(PATTERN_PLACE_LIMIT);
    PatternsFound { places, left_out }
}
