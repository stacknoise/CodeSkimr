//! Local functions: `const has = (id) => ...` inside another function. An indexer gives such a
//! name a local symbol (`local 12`), which has no name to look up, so the definition is matched
//! to the project symbol by its place and its name. Only one shape is certain enough: the
//! function starts behind its name on the same line, the name is the last definition on that line
//! in front of it, and the text of the definition reads exactly as the name of the function. The
//! text is known only where the columns are bytes (see `convert_columns`); without it nothing
//! is mapped.

use std::collections::{HashMap, HashSet};
use std::sync::Arc;

use codeskimr_domain::{Symbol, SymbolId, SymbolKind};

use crate::model::{Occurrence, SymbolRef};

/// The one-line definitions of a document by the line they are on, in the order of their ends.
fn by_line<'a>(defs: &[&'a Occurrence]) -> HashMap<u32, Vec<&'a Occurrence>> {
    let mut lines: HashMap<u32, Vec<&Occurrence>> = HashMap::new();
    for def in defs {
        if def.range.start().line == def.range.end().line {
            lines.entry(def.range.end().line).or_default().push(def);
        }
    }
    for list in lines.values_mut() {
        list.sort_by_key(|def| def.range.end());
    }
    lines
}

/// The local symbols of a document that are the local functions among `symbols` (those of the
/// file), with their targets. `names` reads what each local symbol is called. A definition that
/// two functions claim is left out.
pub(crate) fn match_functions(
    symbols: &[&Symbol],
    defs: &[&Occurrence],
    names: &HashMap<SymbolRef, Arc<str>>,
) -> HashMap<SymbolRef, Vec<SymbolId>> {
    let lines = by_line(defs);
    let mut found: HashMap<SymbolRef, Vec<SymbolId>> = HashMap::new();
    for symbol in symbols.iter().filter(|symbol| symbol.kind.is_callable()) {
        let start = symbol.span.start();
        let Some(list) = lines.get(&start.line) else {
            continue;
        };
        let before = list.partition_point(|def| def.range.end() <= start);
        let nearest = before.checked_sub(1).and_then(|at| list.get(at));
        if let Some(def) = nearest
            .filter(|def| names.get(&def.symbol).map(AsRef::as_ref) == Some(symbol.name.as_str()))
        {
            found.entry(def.symbol).or_default().push(symbol.id);
        }
    }
    found.retain(|_, targets| targets.len() == 1);
    found
}

/// Members that an indexer writes as local symbols because their class has no name (a method or
/// a field of an anonymous class, of the body of an enum constant; Java, issue #366). The
/// project has such a member as a symbol that contains its own definition. The local symbol
/// belongs to it if the text of the definition is the name of the member and the definition is
/// the first one of that text inside the span of the member (the declaration comes before the
/// parameters and locals of its body). A member that a global symbol already stands for (`owned`)
/// is left out, so the local of a lambda in a field of that name is not taken for it; a
/// definition that two members claim is left out.
pub(crate) fn match_members(
    symbols: &[&Symbol],
    defs: &[&Occurrence],
    names: &HashMap<SymbolRef, Arc<str>>,
    owned: &HashSet<SymbolId>,
) -> HashMap<SymbolRef, Vec<SymbolId>> {
    let mut by_name: HashMap<&str, Vec<&Occurrence>> = HashMap::new();
    for def in defs {
        if let Some(name) = names.get(&def.symbol) {
            by_name.entry(name.as_ref()).or_default().push(def);
        }
    }
    let mut found: HashMap<SymbolRef, Vec<SymbolId>> = HashMap::new();
    for symbol in symbols.iter().filter(|symbol| is_member(symbol.kind)) {
        if owned.contains(&symbol.id) {
            continue;
        }
        let first = by_name
            .get(symbol.name.as_str())
            .into_iter()
            .flatten()
            .filter(|def| {
                let at = def.range.start();
                symbol.span.start() <= at && at < symbol.span.end()
            })
            .min_by_key(|def| def.range.start());
        if let Some(def) = first {
            found.entry(def.symbol).or_default().push(symbol.id);
        }
    }
    found.retain(|_, targets| targets.len() == 1);
    found
}

/// The kinds of members that sit in a class body.
fn is_member(kind: SymbolKind) -> bool {
    matches!(
        kind,
        SymbolKind::Method | SymbolKind::Field | SymbolKind::Property | SymbolKind::Constant
    )
}
