//! The symbols behind the names of the violations of the screen "Rules", so that a click on a
//! name can open the symbol in the explorer.

use std::collections::HashMap;

use codeskimr_application::ports::{CodeIndex, SymbolDetail, SymbolKey};
use codeskimr_codes::Coded;
use codeskimr_domain::{QualifiedName, SnapshotId};

use super::rules::{RuleOut, SymbolRef};

/// Looks one name up in the snapshot. A name that no symbol carries (a namespace that only the
/// layers know, a symbol the scan did not see) or a failed read gives `None`: the name is then
/// shown as plain text.
pub(super) fn resolve(
    index: &dyn CodeIndex,
    snapshot: SnapshotId,
    name: &str,
) -> Option<SymbolRef> {
    resolve_detail(index, snapshot, name)
        .as_ref()
        .map(symbol_ref)
}

/// As [`resolve`], with everything the snapshot knows of the symbol.
pub(super) fn resolve_detail(
    index: &dyn CodeIndex,
    snapshot: SnapshotId,
    name: &str,
) -> Option<SymbolDetail> {
    let key = SymbolKey::Qualified(QualifiedName::new(name).ok()?);
    index
        .symbol(snapshot, &key)
        .inspect_err(|error| tracing::warn!(code = error.code().id()))
        .ok()
        .flatten()
}

/// The reference to a symbol that the screens carry.
pub(super) fn symbol_ref(detail: &SymbolDetail) -> SymbolRef {
    SymbolRef {
        id: detail.symbol.id.get(),
        kind: detail.symbol.kind.label(),
    }
}

/// Fills `from_symbol` and `to_symbol` of every violation. Each name is looked up once.
pub(super) fn attach_symbols(index: &dyn CodeIndex, snapshot: SnapshotId, rules: &mut [RuleOut]) {
    let mut known: HashMap<String, Option<SymbolRef>> = HashMap::new();
    let mut lookup = |name: &str| {
        known
            .entry(name.to_owned())
            .or_insert_with(|| resolve(index, snapshot, name))
            .clone()
    };
    for violation in rules.iter_mut().flat_map(|rule| rule.violations.iter_mut()) {
        violation.from_symbol = lookup(&violation.from);
        violation.to_symbol = lookup(&violation.to);
    }
}
