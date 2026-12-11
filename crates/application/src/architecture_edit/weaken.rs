//! What a change of the layers and rules does to them: which entries are added, removed or
//! changed, and which of those loosen the architecture (ADR 0188, point 7).

use codeskimr_domain::is_within;
use serde::Serialize;

use super::consts::FORBID_ARROW;
use crate::config::{CycleRule, ForbidRule, LayerRule, PublicApiRule, Rules};

/// The layers and rules of a project file.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct State {
    /// The layers, outermost first.
    pub layers: Vec<LayerRule>,
    /// The architecture rules.
    pub rules: Rules,
}

/// What kind of entry a change is about.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Item {
    /// A layer.
    Layer,
    /// A `[[rules.forbid]]` entry.
    Forbid,
    /// A `[[rules.public_api]]` entry.
    PublicApi,
    /// The cycle rule.
    Cycles,
}

/// What happened to the entry.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Kind {
    /// The entry is new.
    Added,
    /// The entry is gone.
    Removed,
    /// The entry stays and something in it differs.
    Changed,
}

/// One change of one entry.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Change {
    /// What kind of entry.
    pub item: Item,
    /// What happened to it.
    pub kind: Kind,
    /// Which entry: the name of a layer, `from -> to` of a rule, the module of a public interface.
    pub name: String,
    /// Whether the change loosens the architecture.
    pub weakens: bool,
}

fn change(item: Item, kind: Kind, name: &str, weakens: bool) -> Change {
    Change {
        item,
        kind,
        name: name.to_owned(),
        weakens,
    }
}

/// Whether the may-use of a layer got wider: no limit where there was one, or a layer that was
/// not allowed before.
fn widened(old: Option<&Vec<String>>, new: Option<&Vec<String>>) -> bool {
    match (old, new) {
        (Some(_), None) => true,
        (Some(before), Some(after)) => after.iter().any(|name| !before.contains(name)),
        _ => false,
    }
}

/// How an item is named.
type NameOf<T> = fn(&T) -> &str;
/// Whether the new form of an item loosens what the old one held.
type Loosened<T> = fn(&T, &T) -> bool;

/// The differences of two lists of items that have a name: a removed item always loosens, a
/// changed one if `loosened` says so for the old and the new form, an added one never.
fn named_changes<T: PartialEq>(
    item: Item,
    (old, new): (&[T], &[T]),
    (name, loosened): (NameOf<T>, Loosened<T>),
) -> Vec<Change> {
    let mut found = Vec::new();
    for before in old {
        match new.iter().find(|one| name(one) == name(before)) {
            None => found.push(change(item, Kind::Removed, name(before), true)),
            Some(after) if after != before => {
                let weakens = loosened(before, after);
                found.push(change(item, Kind::Changed, name(before), weakens));
            }
            Some(_) => {}
        }
    }
    for after in new
        .iter()
        .filter(|a| old.iter().all(|b| name(b) != name(a)))
    {
        found.push(change(item, Kind::Added, name(after), false));
    }
    found
}

fn layer_changes(old: &[LayerRule], new: &[LayerRule]) -> Vec<Change> {
    named_changes(
        Item::Layer,
        (old, new),
        (
            |layer| layer.name.as_str(),
            |before, after| {
                let shrunk = before
                    .namespaces
                    .iter()
                    .any(|n| !after.namespaces.contains(n));
                shrunk || widened(before.may_use.as_ref(), after.may_use.as_ref())
            },
        ),
    )
}

/// The layer that owns `name`: the first one with a namespace that holds it, as the judge decides.
fn owner<'a>(layers: &'a [LayerRule], name: &str) -> Option<&'a str> {
    layers
        .iter()
        .find(|layer| layer.namespaces.iter().any(|space| is_within(space, name)))
        .map(|layer| layer.name.as_str())
}

/// Layers that lose a name to another layer, or to none: the first layer that owns a name wins,
/// so a new layer in front, a new order or a namespace that moves takes names away from the layer
/// that held them in check. Every namespace of either state is tried as a name.
fn owner_changes(old: &[LayerRule], new: &[LayerRule]) -> Vec<Change> {
    let probes = old
        .iter()
        .chain(new)
        .flat_map(|layer| layer.namespaces.iter());
    let mut found: Vec<Change> = Vec::new();
    for probe in probes {
        let Some(before) = owner(old, probe) else {
            continue;
        };
        if owner(new, probe) != Some(before) && found.iter().all(|c| c.name != before) {
            found.push(change(Item::Layer, Kind::Changed, before, true));
        }
    }
    found
}

fn forbid_name(rule: &ForbidRule) -> String {
    [rule.from.as_str(), rule.to.as_str()].join(FORBID_ARROW)
}

/// Whether a rule of `new` forbids at least what `old` forbids: it names a module that holds
/// the one of `old` on both sides.
fn forbid_covered(old: &ForbidRule, new: &[ForbidRule]) -> bool {
    new.iter()
        .any(|rule| is_within(&rule.from, &old.from) && is_within(&rule.to, &old.to))
}

fn forbid_changes(old: &[ForbidRule], new: &[ForbidRule]) -> Vec<Change> {
    let same = |a: &ForbidRule, b: &ForbidRule| a.from == b.from && a.to == b.to;
    let mut found = Vec::new();
    for before in old {
        match new.iter().find(|rule| same(rule, before)) {
            None => {
                let weakens = !forbid_covered(before, new);
                found.push(change(
                    Item::Forbid,
                    Kind::Removed,
                    &forbid_name(before),
                    weakens,
                ));
            }
            Some(after) if after != before => {
                found.push(change(
                    Item::Forbid,
                    Kind::Changed,
                    &forbid_name(before),
                    false,
                ));
            }
            Some(_) => {}
        }
    }
    for after in new.iter().filter(|a| old.iter().all(|b| !same(a, b))) {
        found.push(change(
            Item::Forbid,
            Kind::Added,
            &forbid_name(after),
            false,
        ));
    }
    found
}

fn public_api_changes(old: &[PublicApiRule], new: &[PublicApiRule]) -> Vec<Change> {
    named_changes(
        Item::PublicApi,
        (old, new),
        (
            |rule| rule.module.as_str(),
            |before, after| before.internal.iter().any(|n| !after.internal.contains(n)),
        ),
    )
}

fn cycle_changes(old: CycleRule, new: CycleRule) -> Option<Change> {
    let kind = match (old, new) {
        (CycleRule::Off, CycleRule::Deny) => Kind::Added,
        (CycleRule::Deny, CycleRule::Off) => Kind::Removed,
        _ => return None,
    };
    Some(Change {
        item: Item::Cycles,
        kind,
        name: String::new(),
        weakens: kind == Kind::Removed,
    })
}

/// Every difference between two states, the loosening ones marked.
#[must_use]
pub fn changes(old: &State, new: &State) -> Vec<Change> {
    let mut found = layer_changes(&old.layers, &new.layers);
    for moved in owner_changes(&old.layers, &new.layers) {
        match found
            .iter_mut()
            .find(|c| c.name == moved.name && c.item == Item::Layer)
        {
            Some(known) => known.weakens = true,
            None => found.push(moved),
        }
    }
    found.extend(forbid_changes(&old.rules.forbid, &new.rules.forbid));
    found.extend(public_api_changes(
        &old.rules.public_api,
        &new.rules.public_api,
    ));
    found.extend(cycle_changes(old.rules.cycles, new.rules.cycles));
    found
}
