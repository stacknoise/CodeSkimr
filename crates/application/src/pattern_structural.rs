//! Types that match by the shape of their members (ADR 0225). Python `Protocol` and TypeScript
//! interfaces are satisfied without a declared base: a class that has the methods of an interface
//! is one of its variants. The pattern rules only know direct bases, so these matches are added
//! to the bases of the facts before the rules run.

use std::collections::{BTreeSet, HashMap};

use codeskimr_domain::{MemberFacts, SymbolId, SymbolKind, TypeFacts};

/// The names of the methods of a type.
fn method_names(found: &TypeFacts) -> BTreeSet<&str> {
    found
        .members
        .iter()
        .filter(|member: &&MemberFacts| {
            matches!(member.kind, SymbolKind::Method | SymbolKind::Function) && !member.is_static
        })
        .map(|member| member.name.as_str())
        .collect()
}

/// Adds every interface of a structural language to the bases of each class of the same language
/// that has all its methods and does not name it. An interface without a method claims nothing.
pub(crate) fn add_structural_bases(
    types: &mut [TypeFacts],
    language_of: &HashMap<SymbolId, String>,
    structural: &BTreeSet<String>,
) {
    let in_scope = |id: &SymbolId| language_of.get(id).is_some_and(|l| structural.contains(l));
    let contracts: Vec<(SymbolId, String, BTreeSet<String>)> = types
        .iter()
        .filter(|found| found.kind == SymbolKind::Interface && in_scope(&found.id))
        .map(|found| {
            (
                found.id,
                language_of[&found.id].clone(),
                owned(&method_names(found)),
            )
        })
        .filter(|(_, _, methods)| !methods.is_empty())
        .collect();
    for candidate in types
        .iter_mut()
        .filter(|found| matches!(found.kind, SymbolKind::Class | SymbolKind::Struct))
    {
        let has = owned(&method_names(candidate));
        for (contract, language, methods) in &contracts {
            let same = language_of.get(&candidate.id) == Some(language);
            if same && methods.is_subset(&has) && !candidate.bases.contains(contract) {
                candidate.bases.push(*contract);
            }
        }
    }
}

fn owned(names: &BTreeSet<&str>) -> BTreeSet<String> {
    names.iter().map(|name| (*name).to_owned()).collect()
}
