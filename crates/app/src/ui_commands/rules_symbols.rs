//! The symbols behind the names of the violations of the screen "Rules", so that a click on a
//! name can open the symbol in the explorer.

use std::collections::HashMap;

use codeskimr_application::{locate, ports::CodeIndex};
use codeskimr_domain::SnapshotId;

use super::rules::{RuleOut, SymbolRef};

/// Fills the symbols of the violations and of the rings, each name looked up once. A name that no
/// symbol carries (a namespace only the layers know) or a failed read stays plain text.
pub(super) fn attach_symbols(index: &dyn CodeIndex, snapshot: SnapshotId, rules: &mut [RuleOut]) {
    let mut known: HashMap<String, Option<SymbolRef>> = HashMap::new();
    let mut lookup = |name: &str| {
        known
            .entry(name.to_owned())
            .or_insert_with(|| locate::locate(index, snapshot, name).map(SymbolRef::from))
            .clone()
    };
    for violation in rules.iter_mut().flat_map(|rule| rule.violations.iter_mut()) {
        violation.from_symbol = lookup(&violation.from);
        violation.to_symbol = lookup(&violation.to);
        if let Some(ring) = violation.ring.as_mut() {
            ring.chain_symbols = ring.chain.iter().map(|name| lookup(name)).collect();
        }
    }
}
