//! The command `scans.ambiguous_places`: the places of the newest snapshot that level 1 could not
//! narrow down to one target (`RES-301`), so that the scan tab can show what the warning counts.
//! They are made from the stored references when asked; nothing more is stored for them.

use std::collections::HashMap;
use std::sync::Arc;

use codeskimr_application::access;
use codeskimr_application::current::current_snapshot;
use codeskimr_application::error::CodedError;
use codeskimr_application::ports::SymbolKey;
use codeskimr_application::registry::{Command, Request};
use codeskimr_application::resolve::{AmbiguousCollector, AmbiguousSite};
use codeskimr_domain::{
    COLUMN_OFFSET, LINE_OFFSET, Permission, ProjectId, QualifiedName, SnapshotId,
};
use serde::{Deserialize, Serialize};

use crate::consts::{
    AMBIGUOUS_PLACES_SHOWN, SCANS_AMBIGUOUS_PLACES, SCANS_AMBIGUOUS_PLACES_DESCRIPTION,
    SCANS_AMBIGUOUS_PLACES_TITLE,
};
use crate::diff_descriptor;
use crate::ports::AmbiguousPorts;

/// The input of `scans.ambiguous_places`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct AmbiguousInput {
    /// Id of the project.
    pub project: u64,
}

/// One place that could mean several symbols.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct AmbiguousPlaceOut {
    /// The file, relative to the root of the project.
    pub path: String,
    /// Line of the occurrence, one-based.
    pub line: u32,
    /// Column of the occurrence, one-based.
    pub column: u32,
    /// The symbol that contains the occurrence.
    pub from: SymbolOut,
    /// The symbols it could mean, in name order.
    pub candidates: Vec<SymbolOut>,
}

/// A symbol of the list: the name, and the key and kind that a jump to the explorer needs.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct SymbolOut {
    /// Id within the snapshot; 0 for a name the snapshot does not hold (no jump then).
    pub id: u64,
    /// The qualified name.
    pub qualified_name: String,
    /// The kind of the symbol, empty if it is not known.
    pub kind: String,
}

/// The answer of `scans.ambiguous_places`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct AmbiguousOut {
    /// All places with several unchecked targets.
    pub total: u64,
    /// How many of them are in tests, test data and examples: ambiguous on purpose, often.
    pub examples: u64,
    /// The first places, real code first and then tests and examples, each in the order of file
    /// and line; fewer than `total` when the list is cut.
    pub places: Vec<AmbiguousPlaceOut>,
}

/// The symbols of the list with their id and kind, looked up by name in the snapshot once for each
/// name: the same names come back in many places.
struct Symbols<'a> {
    ports: &'a AmbiguousPorts,
    snapshot: SnapshotId,
    known: HashMap<String, SymbolOut>,
}

impl Symbols<'_> {
    fn get(&mut self, name: &QualifiedName) -> Result<SymbolOut, CodedError> {
        if let Some(found) = self.known.get(name.as_str()) {
            return Ok(found.clone());
        }
        let found = self
            .ports
            .index
            .symbol(self.snapshot, &SymbolKey::Qualified(name.clone()))?;
        let out = SymbolOut {
            id: found.as_ref().map_or(0, |detail| detail.symbol.id.get()),
            qualified_name: name.as_str().to_owned(),
            kind: found.map_or_else(String::new, |detail| detail.symbol.kind.label().to_owned()),
        };
        self.known.insert(name.as_str().to_owned(), out.clone());
        Ok(out)
    }

    fn place(&mut self, site: &AmbiguousSite) -> Result<AmbiguousPlaceOut, CodedError> {
        let candidates = site
            .targets
            .iter()
            .map(|target| self.get(target))
            .collect::<Result<_, _>>()?;
        Ok(AmbiguousPlaceOut {
            path: site.path.as_str().to_owned(),
            line: site.span.start().line.saturating_add(LINE_OFFSET),
            column: site.span.start().column.saturating_add(COLUMN_OFFSET),
            from: self.get(&site.from)?,
            candidates,
        })
    }
}

/// Lists the places of the newest snapshot that level 1 left ambiguous.
pub struct ScansAmbiguousPlaces {
    pub(crate) ports: Arc<AmbiguousPorts>,
}

impl Command for ScansAmbiguousPlaces {
    type Input = AmbiguousInput;
    type Output = AmbiguousOut;

    const DESCRIPTOR: codeskimr_application::registry::CommandDescriptor = diff_descriptor(
        SCANS_AMBIGUOUS_PLACES,
        SCANS_AMBIGUOUS_PLACES_TITLE,
        SCANS_AMBIGUOUS_PLACES_DESCRIPTION,
    );

    /// # Errors
    /// `AUTH-401` without the right to read, `PRJ-201` for an unknown project, `MCP-203` before
    /// the first scan, otherwise a coded failure of the `STO` group.
    fn execute(&self, request: Request<'_, Self>) -> Result<AmbiguousOut, CodedError> {
        access::require(request.principal, Permission::Read)?;
        let ports = &self.ports;
        let (_, snapshot) = current_snapshot(
            ports.projects.as_ref(),
            ports.index.as_ref(),
            ProjectId::new(request.input.project),
        )?;
        let mut collector = AmbiguousCollector::new(AMBIGUOUS_PLACES_SHOWN);
        ports
            .places
            .for_each_ambiguous_reference(snapshot, &mut |row| collector.push(row))?;
        let found = collector.finish();
        let mut symbols = Symbols {
            ports,
            snapshot,
            known: HashMap::new(),
        };
        Ok(AmbiguousOut {
            total: found.total,
            examples: found.examples,
            places: found
                .shown
                .iter()
                .map(|site| symbols.place(site))
                .collect::<Result<_, _>>()?,
        })
    }
}
