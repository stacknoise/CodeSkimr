//! The numbers of the `CodeLens` of one symbol (ADR 0261): the checked and the presumed uses, the layer
//! and the layers that use it, the tests that reach it, whether it is unused, whether it is critical.

use std::collections::HashSet;

use codeskimr_application::error::CodedError;
use codeskimr_application::ports::{AnnotationFilter, StatisticsSetup};
use codeskimr_application::root_lookup::Layering;
use codeskimr_domain::{
    Annotation, AnnotationKind, Assessment, Direction, Project, SnapshotId, Symbol, SymbolFacts,
    SymbolKind, UsageQuery,
};
use serde::Serialize;

use super::EditorQueryPorts;
use crate::consts::{DIRECT_DEPTH, USAGES_LIMIT};

/// One symbol of a file with the numbers of its `CodeLens`. Lines and columns are zero-based.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct SymbolOut {
    /// Id of the symbol in the newest scan.
    pub id: u64,
    /// Its simple name.
    pub name: String,
    /// Its qualified name.
    pub qualified_name: String,
    /// Kind label.
    pub kind: &'static str,
    /// The symbol that holds it, `null` for a top-level symbol.
    pub parent: Option<u64>,
    /// First line of the declaration.
    pub line: u32,
    /// Column where it starts.
    pub column: u32,
    /// Last line of the declaration.
    pub end_line: u32,
    /// Column where it ends.
    pub end_column: u32,
    /// Uses that are certain or confirmed by level 2.
    pub uses_checked: u32,
    /// Uses that are only presumed.
    pub uses_presumed: u32,
    /// The layer that holds the symbol; `null` if the project has no layer for it.
    pub layer: Option<String>,
    /// How many layers use the symbol; `null` if the project has no layers or the file has more
    /// symbols than the answer walks for.
    pub used_in_layers: Option<u32>,
    /// How many tests reach the symbol; `null` for test code, for a symbol that is neither a type
    /// nor a callable, and if the file has more symbols than the answer walks for.
    pub tests: Option<u32>,
    /// `likely`, `public` or `approximate` if no code uses the symbol (how sure that is), else `null`.
    pub unused: Option<&'static str>,
    /// Whether the symbol carries a critical mark.
    pub critical: bool,
}

/// What the numbers of a file are counted against.
pub(crate) struct Lens<'a> {
    ports: &'a EditorQueryPorts,
    snapshot: SnapshotId,
    layering: Layering,
    critical: HashSet<(SymbolKind, String)>,
}

/// The facts the statistics hold for each symbol of a file, in the order of the symbols.
pub(crate) type FileRows = Vec<(Symbol, Option<SymbolFacts>)>;

impl EditorQueryPorts {
    /// What the statistics are counted by.
    pub(crate) fn setup(&self) -> StatisticsSetup<'_> {
        StatisticsSetup {
            test_names: &self.test_names,
            approximate: &self.approximate,
        }
    }

    /// The symbols of a file of the snapshot, each with its facts if the statistics hold any.
    pub(crate) fn file_rows(
        &self,
        snapshot: SnapshotId,
        path: &codeskimr_domain::RelativePath,
    ) -> Result<FileRows, CodedError> {
        let symbols = self.index.file_symbols(snapshot, path)?;
        let mut facts = self.statistics.file_facts(snapshot, path, self.setup())?;
        Ok(symbols
            .into_iter()
            .map(|symbol| {
                let at = facts.iter().position(|fact| fact.id == symbol.id);
                let fact = at.map(|at| facts.swap_remove(at));
                (symbol, fact)
            })
            .collect())
    }
}

/// How sure the finding "unused" is for a symbol, `None` if some code uses it or it is reached
/// without a direct use.
fn unused_label(fact: &SymbolFacts, approximate: &[String]) -> Option<&'static str> {
    let idle = fact.usage.total == 0 && fact.test_usage.total == 0 && !fact.is_indirect();
    if !idle || fact.test {
        return None;
    }
    let approximate = approximate
        .iter()
        .any(|language| language == fact.language.as_str());
    Some(Assessment::of(fact.visibility, approximate).label())
}

fn is_critical(annotation: &Annotation) -> (SymbolKind, String) {
    (annotation.target.kind, annotation.target.name.to_string())
}

impl<'a> Lens<'a> {
    /// The numbers of the symbols of `project` in `snapshot`.
    pub(crate) fn new(
        ports: &'a EditorQueryPorts,
        project: Project,
        snapshot: SnapshotId,
    ) -> Result<Self, CodedError> {
        let marks = ports.annotations.list_annotations(&AnnotationFilter {
            project: project.id,
            target: None,
            kind: Some(AnnotationKind::Critical),
        })?;
        Ok(Self {
            ports,
            snapshot,
            critical: marks.iter().map(is_critical).collect(),
            layering: Layering::load(project, ports.index.as_ref(), snapshot)?,
        })
    }

    /// The layers that use the symbol through a direct reference of production code.
    fn used_in_layers(&self, symbol: &Symbol) -> Result<u32, CodedError> {
        let query = UsageQuery {
            symbol: symbol.id,
            direction: Direction::Incoming,
            depth: DIRECT_DEPTH,
            include_tests: false,
        };
        let page = self
            .ports
            .usages
            .usages(self.snapshot, &query, USAGES_LIMIT)?;
        let layers: HashSet<String> = page
            .entries
            .iter()
            .filter_map(|entry| self.layering.layer_of(entry.from.qualified_name.as_str()))
            .collect();
        Ok(u32::try_from(layers.len()).unwrap_or(u32::MAX))
    }

    /// The tests that reach the symbol, over certain or presumed ways.
    fn tests_reaching(&self, symbol: &Symbol) -> Result<u32, CodedError> {
        let (total, _) = self
            .ports
            .reach
            .tests_for(self.snapshot, symbol.id, (false, 0))?;
        Ok(u32::try_from(total).unwrap_or(u32::MAX))
    }

    /// The symbol with its numbers. The numbers that cost a walk of their own (`used_in_layers`,
    /// `tests`) are read only with `deep`.
    pub(crate) fn symbol(
        &self,
        (symbol, fact): (&Symbol, Option<&SymbolFacts>),
        deep: bool,
    ) -> Result<SymbolOut, CodedError> {
        let usage = fact.map(|fact| fact.usage).unwrap_or_default();
        let name = symbol.qualified_name.as_str();
        let own_tests = fact.is_some_and(|fact| fact.test);
        let has_layers = !self.layering.layers.is_empty();
        let counts_tests = symbol.kind.is_type() || symbol.kind.is_callable();
        let start = symbol.span.start();
        let end = symbol.span.end();
        Ok(SymbolOut {
            id: symbol.id.get(),
            name: symbol.name.to_string(),
            qualified_name: name.to_owned(),
            kind: symbol.kind.label(),
            parent: symbol.parent.map(codeskimr_domain::SymbolId::get),
            line: start.line,
            column: start.column,
            end_line: end.line,
            end_column: end.column,
            uses_checked: usage.certain,
            uses_presumed: usage.total.saturating_sub(usage.certain),
            layer: self.layering.layer_of(name),
            used_in_layers: (deep && has_layers)
                .then(|| self.used_in_layers(symbol))
                .transpose()?,
            tests: (deep && counts_tests && !own_tests)
                .then(|| self.tests_reaching(symbol))
                .transpose()?,
            unused: fact.and_then(|fact| unused_label(fact, &self.ports.approximate)),
            critical: self.critical.contains(&(symbol.kind, name.to_owned())),
        })
    }
}
