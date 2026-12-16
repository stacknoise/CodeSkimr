//! The namespace graph with the dependencies that only `probable` references show (issue #1844).
//!
//! The certain graph leaves out every reference whose target the resolver is not sure about. In
//! Rust and Python that is most of what crosses a file (a path call, an imported function), so
//! rings between modules stayed invisible. This graph adds the places that are a dependency
//! whichever candidate is meant: all candidates sit in one module and it is not the module of the
//! caller. A place with candidates in several modules, or one of them in the module of the caller,
//! may be no dependency at all and adds nothing (the rule of ADR 0148, for modules).

use std::collections::HashMap;

use codeskimr_domain::{FileOf, NamespaceGraph, SymbolId, namespace_graph_with_files};
use rusqlite::Connection;

use crate::answers::{Named, named_symbols};
use crate::codec::id_from;
use crate::error::StorageResult;
use crate::probable_edges::{Place, for_each_probable_end};
use crate::references::certain_ends;

/// The probable ends of a snapshot grouped by place: the caller and the candidates of each.
fn probable_places(
    conn: &Connection,
    snapshot: i64,
) -> StorageResult<Vec<(SymbolId, Vec<SymbolId>)>> {
    let mut places: Vec<(Place, SymbolId, Vec<SymbolId>)> = Vec::new();
    for_each_probable_end(conn, snapshot, |place, from, to| {
        let to = SymbolId::new(id_from(to)?);
        match places.last_mut() {
            Some((key, _, targets)) if *key == place => targets.push(to),
            _ => places.push((place, SymbolId::new(id_from(from)?), vec![to])),
        }
        Ok(())
    })?;
    Ok(places
        .into_iter()
        .map(|(_, from, targets)| (from, targets))
        .collect())
}

/// The namespace graph with the places that are a dependency whichever candidate is meant.
pub(crate) fn possible_namespaces(
    conn: &Connection,
    snapshot: i64,
) -> StorageResult<NamespaceGraph> {
    let symbols = named_symbols(conn, snapshot)?;
    let files: FileOf = symbols.iter().map(|found| (found.id, found.file)).collect();
    let places = probable_places(conn, snapshot)?;
    let mut ends = certain_ends(conn, snapshot)?;
    let everything: Vec<(SymbolId, SymbolId)> = ends
        .iter()
        .copied()
        .chain(
            places
                .iter()
                .flat_map(|(from, to)| to.iter().map(|&to| (*from, to))),
        )
        .collect();
    let all = graph_of(&symbols, &files, everything);
    let owners = all.owners();
    let names: HashMap<SymbolId, &str> = symbols
        .iter()
        .map(|found| (found.id, found.name.as_str()))
        .collect();
    let owner_of = |id: &SymbolId| names.get(id).and_then(|name| owners.owner_of(name));
    for (from, targets) in &places {
        let Some(source) = owner_of(from) else {
            continue;
        };
        let modules: Vec<Option<usize>> = targets.iter().map(owner_of).collect();
        if let Some(&Some(target)) = modules.first()
            && target != source
            && modules.iter().all(|module| *module == Some(target))
            && let Some(&to) = targets.first()
        {
            ends.push((*from, to));
        }
    }
    Ok(graph_of(&symbols, &files, ends))
}

fn graph_of(symbols: &[Named], files: &FileOf, ends: Vec<(SymbolId, SymbolId)>) -> NamespaceGraph {
    namespace_graph_with_files(
        symbols
            .iter()
            .map(|found| (found.id, found.kind, &found.name)),
        files,
        ends,
    )
}
