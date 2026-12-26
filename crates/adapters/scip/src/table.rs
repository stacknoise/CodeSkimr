//! Looks up project symbols by file and position.

use std::cmp::Reverse;
use std::collections::HashMap;

use codeskimr_domain::{FileId, Position, Span, Symbol, SymbolId, SymbolKind};

use crate::consts::{
    ACCESSOR_PREFIXES, CONSTRUCTOR_NAMES, FILE_EXTENSION_SEPARATOR, FILE_START,
    MAX_BEHIND_CANDIDATES, MAX_LINE_CANDIDATES, NAME_CONNECTOR, NAME_DOLLAR,
    NAME_SEGMENT_SEPARATOR, NEXT_LINE, ROOT_NAMESPACES,
};
use crate::interval::IntervalIndex;
use crate::symbol::{Descriptor, DescriptorKind};

/// The symbols of a snapshot, grouped by file.
pub(crate) struct SymbolTable<'a> {
    by_file: HashMap<FileId, Vec<&'a Symbol>>,
    /// By file, the spans of its symbols, to find those around a position.
    spans: HashMap<FileId, IntervalIndex<&'a Symbol>>,
    /// By file, line of the start and name; each list in the order of the starts.
    by_line_name: HashMap<(FileId, u32, &'a str), Vec<&'a Symbol>>,
}

/// The names under which a project symbol can bear the SCIP name (see `name_matches`), without
/// the constructor case, which has no declaration behind a name.
fn name_keys(scip_name: &str) -> Vec<&str> {
    let stripped = ACCESSOR_PREFIXES
        .iter()
        .find_map(|prefix| scip_name.strip_prefix(prefix))
        .unwrap_or(scip_name);
    let last = stripped
        .rsplit(NAME_SEGMENT_SEPARATOR)
        .next()
        .unwrap_or(stripped);
    let mut keys = vec![scip_name];
    for key in [stripped, last] {
        if !keys.contains(&key) {
            keys.push(key);
        }
    }
    keys
}

fn contains(span: Span, at: Position) -> bool {
    span.start() <= at && at < span.end()
}

/// Whether the project symbol bears the name the SCIP symbol gives. A qualified name written as
/// one escaped descriptor (explicit interface implementation) matches by its last segment, and
/// a variable name that starts with `$` (PHP properties) matches the name without it, and
/// constructors match the constructor names of the indexers, as the project names them like
/// their type.
pub(crate) fn name_matches(symbol: &Symbol, scip_name: &str) -> bool {
    let name = symbol.name.as_str();
    let scip_name = ACCESSOR_PREFIXES
        .iter()
        .find_map(|prefix| scip_name.strip_prefix(prefix))
        .unwrap_or(scip_name);
    name == scip_name
        || scip_name.rsplit(NAME_SEGMENT_SEPARATOR).next() == Some(name)
        || scip_name.strip_prefix(NAME_DOLLAR) == Some(name)
        || (symbol.kind == SymbolKind::Constructor && CONSTRUCTOR_NAMES.contains(&scip_name))
}

/// Whether a library's namespaces (`process/` of `std process/id().`) fit a project symbol: one
/// of them is a segment of the path that holds the symbol (cut at any separator, case ignored), or
/// there is none to compare. Namespaces that only name the root of a crate or module
/// (`crate`, `self`, `super`) say nothing. A symbol that no namespace of the library holds is
/// no stand-in for it (ADR 0277). Where a pack names symbols after the path of their file
/// (`web.src.features.path.types.Item`), that path holds no namespace: a folder `path` is no
/// stand-in for `node:path`, so the segments that only repeat the path of `file` are left out;
/// a pack that names after namespaces keeps all its holders (`names_after_file` is false, issue
/// #2247).
pub(crate) fn in_namespaces(
    symbol: &Symbol,
    file: &str,
    namespaces: &[String],
    names_after_file: bool,
) -> bool {
    let mut named = namespaces
        .iter()
        .flat_map(|namespace| path_segments(namespace))
        .filter(|segment| !ROOT_NAMESPACES.contains(&segment.as_str()))
        .peekable();
    if named.peek().is_none() {
        return true;
    }
    let holders: Vec<String> = symbol
        .qualified_name
        .split_last()
        .map(|(holders, _, _)| path_segments(holders).collect())
        .unwrap_or_default();
    let named_by_path = if names_after_file {
        path_prefix_len(&holders, file)
    } else {
        0
    };
    named.any(|segment| {
        holders
            .iter()
            .skip(named_by_path)
            .any(|holder| *holder == segment)
    })
}

/// How many leading holders only repeat the path of the file, without its extension: all of its
/// segments or none, because a part of the path could as well be a namespace of the same name.
/// Only used for a pack that names after the path of the file: a pack that names after namespaces
/// could match by chance (`Demo/Calculator.cs` with `namespace Demo` and `class Calculator`).
fn path_prefix_len(holders: &[String], file: &str) -> usize {
    let stem = file
        .rsplit_once(FILE_EXTENSION_SEPARATOR)
        .map_or(file, |(stem, _)| stem);
    let segments: Vec<String> = path_segments(stem).collect();
    if !segments.is_empty() && holders.starts_with(&segments) {
        segments.len()
    } else {
        0
    }
}

/// The segments of a path in lower case, cut at everything that is no part of a name.
fn path_segments(path: &str) -> impl Iterator<Item = String> + '_ {
    path.split(|c: char| !c.is_alphanumeric() && c != NAME_CONNECTOR)
        .filter(|segment| !segment.is_empty())
        .map(str::to_lowercase)
}

/// Whether the kind of a project symbol fits the suffix of the descriptor. Only a tie-break:
/// indexers differ (a Rust enum variant is a type descriptor, a project enum member is not).
const fn kind_fits(kind: SymbolKind, descriptor: DescriptorKind) -> bool {
    match descriptor {
        DescriptorKind::Method => kind.is_callable(),
        DescriptorKind::Type => kind.is_type() || matches!(kind, SymbolKind::TypeAlias),
        DescriptorKind::Term => !kind.is_callable() && !kind.is_type(),
        DescriptorKind::Namespace => matches!(kind, SymbolKind::Module | SymbolKind::Namespace),
        _ => false,
    }
}

/// Smaller spans win: the one that starts last, and among equal starts the one that ends first.
fn tightness(symbol: &Symbol) -> (Position, Reverse<Position>) {
    (symbol.span.start(), Reverse(symbol.span.end()))
}

impl<'a> SymbolTable<'a> {
    /// Groups `symbols` by file.
    pub(crate) fn new(symbols: &'a [Symbol]) -> Self {
        let mut by_file: HashMap<FileId, Vec<&Symbol>> = HashMap::new();
        for symbol in symbols {
            by_file.entry(symbol.file).or_default().push(symbol);
        }
        let mut by_line_name: HashMap<(FileId, u32, &str), Vec<&Symbol>> = HashMap::new();
        for symbol in symbols {
            let key = (symbol.file, symbol.span.start().line, symbol.name.as_str());
            by_line_name.entry(key).or_default().push(symbol);
        }
        for list in by_line_name.values_mut() {
            list.sort_by_key(|symbol| tightness(symbol));
        }
        let spans = by_file
            .iter()
            .map(|(file, list)| {
                let items = list
                    .iter()
                    .map(|symbol| (symbol.span.start(), symbol.span.end(), *symbol));
                (*file, IntervalIndex::new(items))
            })
            .collect();
        Self {
            by_file,
            spans,
            by_line_name,
        }
    }

    /// The symbols of the file that bear one of the names and start on `line`.
    fn named_on_line<'t>(
        &'t self,
        file: FileId,
        line: u32,
        descriptor: &'t Descriptor,
    ) -> impl Iterator<Item = &'t [&'a Symbol]> {
        name_keys(&descriptor.name)
            .into_iter()
            .filter_map(move |name| self.by_line_name.get(&(file, line, name)))
            .map(Vec::as_slice)
    }

    fn enclosing(&self, file: FileId, at: Position) -> impl Iterator<Item = &'a Symbol> {
        // Symbols in the order of the snapshot, as before, so that ties break the same way.
        self.spans
            .get(&file)
            .map(|index| index.containing(at, |end| at < end))
            .unwrap_or_default()
            .into_iter()
            .copied()
    }

    /// All symbols of all files.
    pub(crate) fn all(&self) -> impl Iterator<Item = &'a Symbol> + '_ {
        self.by_file.values().flatten().copied()
    }

    /// The symbols of one file.
    pub(crate) fn symbols_of(&self, file: FileId) -> &[&'a Symbol] {
        self.by_file.get(&file).map_or(&[], Vec::as_slice)
    }

    /// The symbol of the file with this id.
    pub(crate) fn find(&self, file: FileId, id: SymbolId) -> Option<&'a Symbol> {
        self.symbols_of(file).iter().copied().find(|s| s.id == id)
    }

    /// The smallest symbol of the file whose span contains `at`.
    pub(crate) fn innermost(&self, file: FileId, at: Position) -> Option<&'a Symbol> {
        self.enclosing(file, at)
            .max_by_key(|symbol| tightness(symbol))
    }

    /// The project symbol that a SCIP definition at `range` stands for: the smallest symbol of the
    /// file that contains the position and bears the name of the descriptor; among equal spans
    /// the one whose kind fits the descriptor, then the lowest id. If none contains it, a symbol
    /// whose span starts behind the name on the same line (`const f = () => ...`, whose span
    /// starts at the function and not at the name; the indexer calls it a variable) counts.
    pub(crate) fn definition(
        &self,
        file: FileId,
        range: Span,
        descriptor: &Descriptor,
    ) -> Option<SymbolId> {
        let at = range.start();
        self.enclosing(file, at)
            .filter(|symbol| name_matches(symbol, &descriptor.name))
            .max_by_key(|symbol| {
                (
                    tightness(symbol),
                    kind_fits(symbol.kind, descriptor.kind),
                    Reverse(symbol.id),
                )
            })
            .map(|symbol| symbol.id)
            .or_else(|| self.after_name(file, range, descriptor))
    }

    /// The level 1 module symbol of the file that a definition at `range` stands for, if the range
    /// is the whole file: it starts at the first position of the file and reaches the end of the
    /// module symbol, which spans the file (ADR 0061). The name plays no part. With more than one
    /// module symbol of that shape the lowest id wins.
    pub(crate) fn file_root(&self, file: FileId, range: Span) -> Option<SymbolId> {
        if range.start() != FILE_START {
            return None;
        }
        self.symbols_of(file)
            .iter()
            .filter(|symbol| {
                symbol.kind == SymbolKind::Module
                    && symbol.span.start() == FILE_START
                    && symbol.span.end() <= range.end()
            })
            .map(|symbol| symbol.id)
            .min()
    }

    /// The symbol of that name that starts on the line of `range`, behind it, or else on the next
    /// line (a formatter puts a nested arrow function there: `const f =\n  (a) => (b) => ...`).
    /// Several of them on the first line that has any are not told apart: nothing is returned.
    fn after_name(&self, file: FileId, range: Span, descriptor: &Descriptor) -> Option<SymbolId> {
        let line = range.start().line;
        let found = [line, line.saturating_add(NEXT_LINE)]
            .into_iter()
            .map(|candidate| self.behind_on_line(file, candidate, range, descriptor))
            .find(|ids| !ids.is_empty())?;
        match found.as_slice() {
            [only] => Some(*only),
            _ => None,
        }
    }

    /// The ids of up to two symbols of that name that start on `line` behind `range` (two are
    /// enough to tell "exactly one" from "several").
    fn behind_on_line(
        &self,
        file: FileId,
        line: u32,
        range: Span,
        descriptor: &Descriptor,
    ) -> Vec<SymbolId> {
        let end = range.end();
        self.named_on_line(file, line, descriptor)
            .flat_map(|list| {
                list.iter()
                    .skip(list.partition_point(|s| s.span.start() < end))
            })
            .map(|symbol| symbol.id)
            .take(MAX_BEHIND_CANDIDATES)
            .collect()
    }

    /// The symbol of the file that is declared at `at`: its span starts on that line at or before
    /// the position, it is callable and bears the name. Only if exactly one does, and if no
    /// more than `MAX_LINE_CANDIDATES` symbols of that name start in front of the place.
    pub(crate) fn declared_at(
        &self,
        file: FileId,
        at: Position,
        descriptor: &Descriptor,
    ) -> Option<&'a Symbol> {
        let before = self
            .named_on_line(file, at.line, descriptor)
            .flat_map(|list| {
                let count = list.partition_point(|s| s.span.start() <= at);
                list.iter().take(count).rev().copied()
            });
        // One more than allowed is taken, to tell "exactly the limit" from "too many".
        let weighed: Vec<&'a Symbol> = before.take(MAX_LINE_CANDIDATES.saturating_add(1)).collect();
        if weighed.len() > MAX_LINE_CANDIDATES {
            return None;
        }
        let mut declared = weighed
            .into_iter()
            .filter(|symbol| contains(symbol.span, at) && symbol.kind.is_callable());
        let first = declared.next()?;
        declared.next().is_none().then_some(first)
    }
}
