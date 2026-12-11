//! Members that stand in for a member of a base type or an interface without saying so (ADR 0223).
//!
//! A language with the keyword `override` gives the scan a reference of kind `override` for every
//! replacing member (`SymbolFacts::overrides`). Without a keyword (TypeScript without
//! `noImplicitOverride`, Python, Go, a Java method without the annotation) nothing says it, yet a
//! call through the base type or the interface ends in the member, so "no usage found" says
//! nothing about it. The statistics find such members from what the snapshot holds, the base lists
//! and the names of the members:
//!
//! * A member of a type with a base type in the project that has the name and kind of a member of
//!   one of its bases replaces that member.
//! * A class that holds a method of the name of every method of an interface (a Python
//!   `Protocol`, a Go or TypeScript interface) implements it by structure, also without naming
//!   it. An interface that more than [`MAX_STRUCTURAL_IMPLEMENTORS`] classes match tells none of
//!   them from the others and is skipped.
//!
//! Both are read from the finished snapshot, never from a scan in progress, so an incremental scan
//! and a full scan give the same answer.

use std::collections::{HashMap, HashSet};

use crate::consts::MAX_STRUCTURAL_IMPLEMENTORS;
use crate::statistics::SymbolFacts;
use crate::symbol::{SymbolId, SymbolKind};

/// Kinds of members that a subtype can replace.
const REPLACEABLE: &[SymbolKind] = &[
    SymbolKind::Method,
    SymbolKind::Property,
    SymbolKind::Event,
    SymbolKind::TypeAlias,
];

/// Kinds of types that implement an interface by structure.
const IMPLEMENTORS: &[SymbolKind] = &[SymbolKind::Class, SymbolKind::Struct];

/// Marks the members that stand in for another member as overriding. `bases` holds the pairs
/// (type, base type) of the references of kind `inherit` and `implement`.
pub fn mark_standing_in(facts: &mut [SymbolFacts], bases: &[(SymbolId, SymbolId)]) {
    let members = Members::of(facts);
    let mut standing = members.by_inheritance(facts, bases);
    standing.extend(members.by_structure(facts));
    for position in standing {
        if let Some(fact) = facts.get_mut(position) {
            fact.overrides = true;
        }
    }
}

/// The replaceable members of the types, as positions in the facts.
struct Members {
    of_type: HashMap<SymbolId, Vec<usize>>,
}

impl Members {
    fn of(facts: &[SymbolFacts]) -> Self {
        let mut of_type: HashMap<SymbolId, Vec<usize>> = HashMap::new();
        for (position, fact) in facts.iter().enumerate() {
            if let (true, Some(parent)) = (REPLACEABLE.contains(&fact.kind), fact.parent) {
                of_type.entry(parent).or_default().push(position);
            }
        }
        Self { of_type }
    }

    /// The members of `owner`.
    fn of_owner(&self, owner: SymbolId) -> &[usize] {
        self.of_type.get(&owner).map_or(&[], Vec::as_slice)
    }

    /// The members that carry the name and kind of a member of a base type of their type.
    fn by_inheritance(&self, facts: &[SymbolFacts], bases: &[(SymbolId, SymbolId)]) -> Vec<usize> {
        let direct = direct_bases(bases);
        let mut found = Vec::new();
        for sub in direct.keys() {
            let above = closure(*sub, &direct);
            for &member in self.of_owner(*sub) {
                let replaces = above
                    .iter()
                    .flat_map(|base| self.of_owner(*base))
                    .any(|&base| is_same_member(facts, member, base));
                if replaces {
                    found.push(member);
                }
            }
        }
        found
    }

    /// The members of classes that hold a method for every method of an interface.
    fn by_structure(&self, facts: &[SymbolFacts]) -> Vec<usize> {
        let holders = self.holders_of_methods(facts);
        let mut found = Vec::new();
        for interface in facts.iter().filter(|f| f.kind == SymbolKind::Interface) {
            let methods = self.methods_of(facts, interface.id);
            for class in implementors(facts, &methods, &holders) {
                for &method in &methods {
                    let own = self.of_owner(class).iter().copied();
                    found.extend(own.filter(|&own| is_same_member(facts, own, method)));
                }
            }
        }
        found
    }

    /// The positions of the methods that `owner` declares.
    fn methods_of(&self, facts: &[SymbolFacts], owner: SymbolId) -> Vec<usize> {
        let methods = self.of_owner(owner).iter().copied();
        methods
            .filter(|&at| facts.get(at).is_some_and(|f| f.kind == SymbolKind::Method))
            .collect()
    }

    /// The classes that declare a method, by the name of the method.
    fn holders_of_methods<'f>(&self, facts: &'f [SymbolFacts]) -> HashMap<&'f str, Vec<SymbolId>> {
        let classes = facts.iter().filter(|f| IMPLEMENTORS.contains(&f.kind));
        let mut holders: HashMap<&str, Vec<SymbolId>> = HashMap::new();
        for class in classes {
            for at in self.methods_of(facts, class.id) {
                if let Some(method) = facts.get(at) {
                    holders
                        .entry(method.name.as_str())
                        .or_default()
                        .push(class.id);
                }
            }
        }
        holders
    }
}

/// The classes of the language of the first method that hold every one of `methods`; none if
/// there is no method or too many classes hold the rarest one.
fn implementors(
    facts: &[SymbolFacts],
    methods: &[usize],
    holders: &HashMap<&str, Vec<SymbolId>>,
) -> Vec<SymbolId> {
    let names: Option<Vec<&Vec<SymbolId>>> = methods
        .iter()
        .map(|&at| facts.get(at).and_then(|f| holders.get(f.name.as_str())))
        .collect();
    let Some(mut lists) = names else {
        return Vec::new();
    };
    lists.sort_by_key(|list| list.len());
    let Some((rarest, rest)) = lists.split_first() else {
        return Vec::new();
    };
    if rarest.len() > MAX_STRUCTURAL_IMPLEMENTORS {
        return Vec::new();
    }
    rarest
        .iter()
        .copied()
        .filter(|class| rest.iter().all(|list| list.contains(class)))
        .collect()
}

/// Whether two members have the same name and kind and are written in the same language.
fn is_same_member(facts: &[SymbolFacts], member: usize, other: usize) -> bool {
    match (facts.get(member), facts.get(other)) {
        (Some(own), Some(base)) => {
            own.id != base.id
                && own.kind == base.kind
                && own.name == base.name
                && own.language == base.language
        }
        _ => false,
    }
}

/// The base types of every type, by the type.
fn direct_bases(bases: &[(SymbolId, SymbolId)]) -> HashMap<SymbolId, Vec<SymbolId>> {
    let mut direct: HashMap<SymbolId, Vec<SymbolId>> = HashMap::new();
    for (sub, base) in bases {
        direct.entry(*sub).or_default().push(*base);
    }
    direct
}

/// All base types of `start`, direct or not, each once, `start` excluded.
fn closure(start: SymbolId, direct: &HashMap<SymbolId, Vec<SymbolId>>) -> Vec<SymbolId> {
    let mut seen: HashSet<SymbolId> = HashSet::from([start]);
    let mut order = Vec::new();
    let mut next = vec![start];
    while let Some(node) = next.pop() {
        for &base in direct.get(&node).map_or(&[][..], Vec::as_slice) {
            if seen.insert(base) {
                order.push(base);
                next.push(base);
            }
        }
    }
    order
}
