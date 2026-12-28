//! The overloads of an extension method that the indexer writes all uses of on the first
//! overload (ADR 0312, issue #2475). scip-dotnet 0.2.16 defines every overload (`Name().`,
//! `Name(+1).`, ...) but writes each call of an extension method in instance syntax
//! (`guard.Name(x)`) as a use of `Name().`; the other overloads stay without a use. The index
//! cannot be trusted at such places, so they are left to level 1, which picks the overload by the
//! number of arguments (ADR 0191). The rule is narrow on purpose: it needs a group of two or more
//! extension methods of one name and holder, uses on the first and none on any other. It ends by
//! itself once an indexer writes a use on any other overload.

use std::collections::{HashMap, HashSet};

use codeskimr_domain::{CallForm, Symbol, SymbolId};

use crate::consts::{DISAMBIGUATOR_START, FIRST_OVERLOAD_END, MIN_OVERLOAD_GROUP};
use crate::model::{ScipIndex, SymbolRef};

/// The symbols of the first overloads whose uses the index cannot tell from those of the others.
///
/// `targets` are the project symbols of every defined SCIP symbol; `symbols` are all project
/// symbols of the snapshot.
pub(super) fn first_overloads_of_extensions(
    index: &ScipIndex,
    targets: &HashMap<SymbolRef, Vec<SymbolId>>,
    symbols: &[Symbol],
) -> HashSet<SymbolRef> {
    let extensions: HashSet<SymbolId> = symbols
        .iter()
        .filter(|s| s.form == CallForm::Extension)
        .map(|s| s.id)
        .collect();
    let uses = uses_by_symbol(index);
    let mut groups: HashMap<&str, Vec<SymbolRef>> = HashMap::new();
    for symbol in targets.keys().copied() {
        if let Some(group) = index.symbol(symbol).and_then(group_text) {
            groups.entry(group).or_default().push(symbol);
        }
    }
    let all_extensions = |group: &[SymbolRef]| {
        group.iter().all(|symbol| {
            targets
                .get(symbol)
                .is_some_and(|ids| !ids.is_empty() && ids.iter().all(|id| extensions.contains(id)))
        })
    };
    groups
        .into_values()
        .filter(|group| group.len() >= MIN_OVERLOAD_GROUP && all_extensions(group))
        .filter_map(|group| first_only(index, &uses, &group))
        .collect()
}

/// The first overload of the group if every use of the group is on it.
fn first_only(
    index: &ScipIndex,
    uses: &HashMap<SymbolRef, usize>,
    group: &[SymbolRef],
) -> Option<SymbolRef> {
    let busy: Vec<SymbolRef> = group
        .iter()
        .copied()
        .filter(|symbol| uses.get(symbol).copied().unwrap_or_default() > usize::default())
        .collect();
    match busy.as_slice() {
        [only] if index.symbol(*only)?.ends_with(FIRST_OVERLOAD_END) => Some(*only),
        _ => None,
    }
}

/// The text of a method symbol without its disambiguator: the holder and the name, which the
/// overloads of one method share.
fn group_text(symbol: &str) -> Option<&str> {
    let open = symbol.rfind(DISAMBIGUATOR_START)?;
    symbol.get(..open)
}

/// The number of occurrences that are no definition, by symbol.
fn uses_by_symbol(index: &ScipIndex) -> HashMap<SymbolRef, usize> {
    let mut uses: HashMap<SymbolRef, usize> = HashMap::new();
    for occurrence in index
        .documents
        .iter()
        .flat_map(|document| &document.occurrences)
        .filter(|occurrence| !occurrence.is_definition())
    {
        let count = uses.entry(occurrence.symbol).or_default();
        *count = count.saturating_add(1);
    }
    uses
}
