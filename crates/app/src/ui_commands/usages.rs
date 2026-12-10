//! The command of the usages screen: who uses a symbol, what it uses and what a change reaches
//! (blueprint 9, mock 6). Every reference says whether level 2 (ADR 0033) verified it; the
//! screen shows the unchecked ones as such.

use std::collections::{BTreeMap, BTreeSet};
use std::sync::Arc;

use codeskimr_application::access;
use codeskimr_application::bridge_uses::{BridgeNeighbour, BridgeSource, neighbours};
use codeskimr_application::config::BridgeKind;
use codeskimr_application::error::CodedError;
use codeskimr_application::ports::{
    CodeIndex, ProjectRepository, ScanReportStore, SourceText, SymbolKey, SymbolLabel, UsageEntry,
    UsageIndex,
};
use codeskimr_application::registry::{Command, CommandDescriptor, CommandId, Request};
use codeskimr_application::report_view::ReportView;
use codeskimr_codes::ErrorCode;
use codeskimr_domain::{
    Confidence, Direction, Permission, Principal, Project, ProjectId, SnapshotId, SymbolId,
    UsageQuery, Visibility,
};
use serde::{Deserialize, Serialize};

use super::consts::{
    DIRECT_DEPTH, LEVEL2_ACTIVE, LEVEL2_UNAVAILABLE, LINE_OFFSET, USAGES_DESCRIPTION, USAGES_LIMIT,
    USAGES_QUERY, USAGES_TITLE,
};

/// Which way the screen walks the references.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Way {
    /// Callers and callees.
    Both,
    /// Only the symbols that use the symbol.
    Incoming,
    /// Only the symbols the symbol uses.
    Outgoing,
}

/// The input of `usages.query`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
pub struct UsagesInput {
    /// Id of the project.
    pub project: u64,
    /// Id of the symbol.
    pub symbol: u64,
    /// The directions to walk.
    pub way: Way,
    /// Steps to walk; zero means as deep as the configuration allows.
    pub depth: u32,
    /// Whether references from tests count.
    pub include_tests: bool,
}

/// A symbol on the screen.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Place {
    /// Id of the symbol.
    pub id: u64,
    /// Qualified name.
    pub qualified_name: String,
    /// Kind label.
    pub kind: &'static str,
    /// Name of the layer that owns it.
    pub layer: Option<String>,
}

/// One place where the symbol is used.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Hit {
    /// Step of the walk, from 1.
    pub depth: u32,
    /// Kind label of the use: call, read, test and so on.
    pub kind: &'static str,
    /// `certain` or `probable`.
    pub confidence: &'static str,
    /// Whether level 2 produced the reference.
    pub verified: bool,
    /// File of the occurrence.
    pub path: String,
    /// Line of the occurrence, from 1.
    pub line: u32,
    /// Symbol that contains the occurrence.
    pub from: Place,
    /// Symbol that is used.
    pub to: Place,
}

/// The references of one direction.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Walk {
    /// Number of references found, also those that were cut.
    pub total: usize,
    /// Verified references first, then by step.
    pub hits: Vec<Hit>,
}

/// How many direct usages there are and how sure they are.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Summary {
    /// Direct usages.
    pub places: usize,
    /// Files that hold them.
    pub files: usize,
    /// Layers that hold them.
    pub layers: usize,
    /// Usages that level 2 verified.
    pub verified: usize,
    /// Usages that only level 1 found.
    pub unchecked: usize,
    /// Of the unchecked ones, those that level 1 itself is unsure about.
    pub probable: usize,
    /// Symbols of other languages that use the symbol over a bridge rule (ADR 0126). They are not
    /// part of the places above: a rule declared them, no scan found them.
    pub bridged: usize,
}

/// A symbol at the other end of a bridge rule: no line, no confidence, only the rule.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct BridgeHit {
    /// Name of the rule that links the two.
    pub rule: String,
    /// What the contract is made of.
    pub kind: BridgeKind,
    /// The contract in words.
    pub contract: String,
    /// File of the symbol at the other end.
    pub path: String,
    /// The symbol at the other end.
    pub other: Place,
}

/// The bridge links of one direction.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct BridgeWalk {
    /// Number of links found, also those that were cut.
    pub total: usize,
    /// The links, in the order of the rules.
    pub hits: Vec<BridgeHit>,
}

/// A layer and the number of symbols a change reaches in it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct LayerShare {
    /// Name of the layer.
    pub layer: String,
    /// Number of symbols.
    pub count: usize,
}

/// What a change of the symbol reaches.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Impact {
    /// Number of symbols that are reached.
    pub total: usize,
    /// Public symbols among the listed ones: they are part of an interface.
    pub public_interfaces: usize,
    /// Symbols that only verified references lead to.
    pub verified: usize,
    /// Symbols that at least one unchecked reference leads to; the impact is preliminary for them.
    pub unchecked: usize,
    /// The listed symbols per layer.
    pub layers: Vec<LayerShare>,
}

/// The answer of `usages.query`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct UsagesOut {
    /// Id of the snapshot the answer is from.
    pub snapshot: u64,
    /// The symbol in focus.
    pub symbol: Place,
    /// Signature as written.
    pub signature: Option<String>,
    /// Documentation comment found in the code.
    pub doc: Option<String>,
    /// File that declares it.
    pub path: String,
    /// Steps walked.
    pub depth: u32,
    /// Callers, if the direction asked for them.
    pub incoming: Option<Walk>,
    /// Callees, if the direction asked for them.
    pub outgoing: Option<Walk>,
    /// The consumers over a bridge rule, if the direction asked for them; apart from `incoming`.
    pub bridge_incoming: Option<BridgeWalk>,
    /// The providers over a bridge rule, if the direction asked for them; apart from `outgoing`.
    pub bridge_outgoing: Option<BridgeWalk>,
    /// The direct usages counted.
    pub summary: Summary,
    /// What a change reaches.
    pub impact: Impact,
    /// `active` if an indexer verified at least one hit of this answer, else `unavailable`.
    pub level2: &'static str,
    /// Id of the language of the symbol's file, to find its line in the report.
    pub language: String,
    /// What the newest scan stored about itself (level, channel, what level 2 did per language);
    /// `None` if no scan stored it. The accuracy card tells apart checked, checked in part,
    /// skipped with a reason and failed from it (ADR 0072).
    pub scan_report: Option<ReportView>,
}

/// What the usages screen reads.
pub struct UsagesPorts {
    pub(super) projects: Arc<dyn ProjectRepository>,
    pub(super) index: Arc<dyn CodeIndex>,
    pub(super) usages: Arc<dyn UsageIndex>,
    pub(super) text: Arc<dyn SourceText>,
    pub(super) reports: Arc<dyn ScanReportStore>,
    pub(super) bridges: Arc<dyn BridgeSource>,
    pub(super) max_depth: u32,
}

// codeskimr: allow CHK-102 maps a symbol label into the place of the usages view
pub(super) fn place(project: &Project, label: &SymbolLabel) -> Place {
    Place {
        id: label.id.get(),
        qualified_name: label.qualified_name.to_string(),
        kind: label.kind.label(),
        layer: project.layer_name_of(label.qualified_name.as_str()),
    }
}

fn hit(project: &Project, entry: &UsageEntry) -> Hit {
    let reference = &entry.reference;
    Hit {
        depth: entry.depth,
        kind: reference.kind.label(),
        confidence: reference.confidence.label(),
        verified: reference.verified,
        path: entry.path.to_string(),
        line: reference.span.start().line + LINE_OFFSET,
        from: place(project, &entry.from),
        to: place(project, &entry.to),
    }
}

fn bridge_hit(project: &Project, found: BridgeNeighbour) -> BridgeHit {
    BridgeHit {
        rule: found.rule,
        kind: found.kind,
        contract: found.contract,
        path: found.path.to_string(),
        other: place(project, &found.symbol),
    }
}

impl UsagesPorts {
    /// The links of the bridge rules at `symbol` in one direction, at most `USAGES_LIMIT`.
    fn bridge_walk(
        &self,
        (project, snapshot): (&Project, SnapshotId),
        symbol: SymbolId,
        direction: Direction,
    ) -> Result<BridgeWalk, CodedError> {
        let view = self.bridges.view_of(project.id, snapshot)?;
        let (total, found) = neighbours(
            &view,
            (self.index.as_ref(), snapshot),
            (symbol, direction),
            USAGES_LIMIT as usize,
        )?;
        Ok(BridgeWalk {
            total,
            hits: found
                .into_iter()
                .map(|one| bridge_hit(project, one))
                .collect(),
        })
    }

    /// The bridge links in the directions `way` asks for, and how many consumers the symbol has
    /// over a bridge (read for the count alone if the callers are not asked for).
    fn bridges(
        &self,
        at: (&Project, SnapshotId),
        symbol: SymbolId,
        way: Way,
    ) -> Result<(Option<BridgeWalk>, Option<BridgeWalk>, usize), CodedError> {
        let walk = |wanted, direction| {
            (way == Way::Both || way == wanted)
                .then(|| self.bridge_walk(at, symbol, direction))
                .transpose()
        };
        let incoming = walk(Way::Incoming, Direction::Incoming)?;
        let outgoing = walk(Way::Outgoing, Direction::Outgoing)?;
        let consumers = match &incoming {
            Some(found) => found.total,
            None => self.bridge_walk(at, symbol, Direction::Incoming)?.total,
        };
        Ok((incoming, outgoing, consumers))
    }

    fn walk(
        &self,
        project: &Project,
        snapshot: SnapshotId,
        query: &UsageQuery,
    ) -> Result<Walk, CodedError> {
        let page = self.usages.usages(snapshot, query, USAGES_LIMIT)?;
        let hits: Vec<Hit> = page.entries.iter().map(|e| hit(project, e)).collect();
        Ok(Walk {
            total: page.total,
            hits,
        })
    }

    fn summary(incoming: &Walk, bridged: usize) -> Summary {
        let direct = || incoming.hits.iter().filter(|found| found.depth == 1);
        let verified = direct().filter(|found| found.verified).count();
        Summary {
            places: direct().count(),
            files: direct()
                .map(|found| &found.path)
                .collect::<BTreeSet<_>>()
                .len(),
            layers: direct()
                .filter_map(|found| found.from.layer.as_ref())
                .collect::<BTreeSet<_>>()
                .len(),
            verified,
            unchecked: direct().count() - verified,
            probable: direct()
                .filter(|found| !found.verified && found.confidence == Confidence::Probable.label())
                .count(),
            bridged,
        }
    }

    fn impact(
        &self,
        project: &Project,
        snapshot: SnapshotId,
        symbol: SymbolId,
    ) -> Result<Impact, CodedError> {
        let page = self
            .usages
            .impact(snapshot, symbol, self.max_depth, USAGES_LIMIT)?;
        let mut layers: BTreeMap<String, usize> = BTreeMap::new();
        for reached in &page.symbols {
            if let Some(layer) = project.layer_name_of(reached.label.qualified_name.as_str()) {
                *layers.entry(layer).or_default() += 1;
            }
        }
        let verified = page
            .symbols
            .iter()
            .filter(|reached| reached.verified)
            .count();
        Ok(Impact {
            total: page.total,
            verified,
            unchecked: page.symbols.len() - verified,
            public_interfaces: page
                .symbols
                .iter()
                .filter(|reached| reached.visibility == Some(Visibility::Public))
                .count(),
            layers: layers
                .into_iter()
                .map(|(layer, count)| LayerShare { layer, count })
                .collect(),
        })
    }
}

/// The usages, callees and impact of one symbol.
pub struct UsagesQuery {
    pub(super) ports: Arc<UsagesPorts>,
}

impl UsagesPorts {
    /// The project and the id of its newest snapshot; `ProjectNotScanned` if there is none.
    pub(super) fn current(&self, id: ProjectId) -> Result<(Project, SnapshotId), CodedError> {
        let project = self.projects.project(id)?;
        let snapshot = self
            .index
            .latest_snapshot(id)?
            .ok_or_else(|| CodedError::new(ErrorCode::ProjectNotScanned))?
            .id;
        Ok((project, snapshot))
    }

    /// The depth a request walks: the maximum if none is asked for, never more than the maximum.
    fn clamp_depth(&self, requested: u32) -> u32 {
        if requested == 0 {
            self.max_depth
        } else {
            requested.min(self.max_depth)
        }
    }

    /// Both walks the direction asks for, and the direct usages for the counts.
    pub(super) fn walks(
        &self,
        project: &Project,
        snapshot: SnapshotId,
        input: &UsagesInput,
        depth: u32,
    ) -> Result<(Option<Walk>, Option<Walk>, Walk), CodedError> {
        let query = |direction, depth| UsageQuery {
            symbol: SymbolId::new(input.symbol),
            direction,
            depth,
            include_tests: input.include_tests,
        };
        let wants = |way| input.way == Way::Both || input.way == way;
        let incoming = wants(Way::Incoming)
            .then(|| self.walk(project, snapshot, &query(Direction::Incoming, depth)))
            .transpose()?;
        let outgoing = wants(Way::Outgoing)
            .then(|| self.walk(project, snapshot, &query(Direction::Outgoing, depth)))
            .transpose()?;
        let direct = self.walk(project, snapshot, &query(Direction::Incoming, DIRECT_DEPTH))?;
        Ok((incoming, outgoing, direct))
    }
}

impl UsagesQuery {
    /// The counts of the direct usages of a symbol, nothing else: no second direction, no walk
    /// through other symbols and no impact. The HTML export asks for the counts without tests
    /// of every symbol, and the impact of each one would be computed for nothing.
    ///
    /// # Errors
    /// - `AUTH-401` if the principal lacks `read`.
    /// - `PRJ-201` and `MCP-203` as the query itself. The symbol is not looked up: an unknown one
    ///   counts nothing, the export only asks for symbols it just read.
    pub fn direct_summary(
        &self,
        principal: Principal,
        input: UsagesInput,
    ) -> Result<Summary, CodedError> {
        access::require(&principal, Permission::Read)?;
        let ports = &self.ports;
        let id = ProjectId::new(input.project);
        let (project, snapshot) = ports.current(id)?;
        let query = UsageQuery {
            symbol: SymbolId::new(input.symbol),
            direction: Direction::Incoming,
            depth: DIRECT_DEPTH,
            include_tests: input.include_tests,
        };
        let direct = ports.walk(&project, snapshot, &query)?;
        let bridged = ports
            .bridge_walk(
                (&project, snapshot),
                SymbolId::new(input.symbol),
                Direction::Incoming,
            )?
            .total;
        Ok(UsagesPorts::summary(&direct, bridged))
    }
}

impl Command for UsagesQuery {
    type Input = UsagesInput;
    type Output = UsagesOut;

    const DESCRIPTOR: CommandDescriptor = CommandDescriptor {
        id: CommandId::new(USAGES_QUERY),
        title_key: USAGES_TITLE,
        description_key: USAGES_DESCRIPTION,
        shortcut: None,
        read_only: true,
        permission: Permission::Read,
    };

    fn execute(&self, request: Request<'_, Self>) -> Result<UsagesOut, CodedError> {
        access::require(request.principal, Permission::Read)?;
        let ports = &self.ports;
        let input = request.input;
        let id = ProjectId::new(input.project);
        let (project, snapshot) = ports.current(id)?;
        let key = SymbolKey::Id(SymbolId::new(input.symbol));
        let detail = ports
            .index
            .symbol(snapshot, &key)?
            .ok_or_else(|| CodedError::new(ErrorCode::SymbolNotFound))?;
        let depth = ports.clamp_depth(input.depth);
        let (incoming, outgoing, direct) = ports.walks(&project, snapshot, &input, depth)?;
        let label = SymbolLabel {
            id: detail.symbol.id,
            qualified_name: detail.symbol.qualified_name.clone(),
            kind: detail.symbol.kind,
        };
        let (bridge_incoming, bridge_outgoing, bridged) =
            ports.bridges((&project, snapshot), detail.symbol.id, input.way)?;
        let summary = UsagesPorts::summary(&direct, bridged);
        Ok(UsagesOut {
            snapshot: snapshot.get(),
            symbol: place(&project, &label),
            signature: detail.symbol.signature.clone(),
            doc: detail.symbol.doc.clone(),
            path: detail.path.to_string(),
            depth,
            incoming,
            outgoing,
            level2: level2_state(&summary),
            language: detail.language.to_string(),
            scan_report: ReportView::stored(ports.reports.as_ref(), id),
            bridge_incoming,
            bridge_outgoing,
            summary,
            impact: ports.impact(&project, snapshot, detail.symbol.id)?,
        })
    }
}

/// `active` once an indexer verified a direct usage of the answer.
fn level2_state(summary: &Summary) -> &'static str {
    if summary.verified > 0 {
        LEVEL2_ACTIVE
    } else {
        LEVEL2_UNAVAILABLE
    }
}

#[cfg(test)]
mod level2_tests {
    use super::*;

    #[test]
    fn the_state_follows_the_verified_hits() {
        let none = Summary {
            places: 3,
            files: 1,
            layers: 1,
            verified: 0,
            unchecked: 3,
            probable: 0,
            bridged: 0,
        };
        assert_eq!(level2_state(&none), LEVEL2_UNAVAILABLE);
        let some = Summary {
            verified: 1,
            ..none
        };
        assert_eq!(level2_state(&some), LEVEL2_ACTIVE);
    }
}
