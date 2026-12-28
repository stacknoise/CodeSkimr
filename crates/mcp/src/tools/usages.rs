//! `find_usages` and `impact_of_change`.

use std::collections::BTreeMap;

use codeskimr_application::access;
use codeskimr_application::ports::{ImpactedSymbol, SymbolLabel, UsageEntry};
use codeskimr_application::root_lookup::Layering;
use codeskimr_domain::{
    Direction, Principal, QualifiedName, Symbol, SymbolId, UsageQuery, Visibility,
};
use serde::Serialize;
use serde_json::Value;

use super::bridges::BridgeAnswer;
use super::reliability::Reliability;
use super::{PageWindow, Scope, SnapshotInfo, Tools, parse_key, to_json, truncation_notice};
use crate::args::{ImpactArgs, UsagesArgs};
use crate::consts::{
    ARG_DIRECTION, COLUMN_OFFSET, DIRECTION_INCOMING, DIRECTION_OUTGOING, LINE_OFFSET, PARAM_DEPTH,
    READ_TOOL_PERMISSION,
};
use crate::error::{CodeReport, McpError};

/// A symbol as one line of an answer.
#[derive(Serialize)]
pub(super) struct Place {
    pub id: u64,
    pub qualified_name: String,
    pub kind: &'static str,
}

pub(super) fn place_of(symbol: &Symbol) -> Place {
    Place {
        id: symbol.id.get(),
        qualified_name: symbol.qualified_name.as_str().to_owned(),
        kind: symbol.kind.label(),
    }
}

pub(super) fn place(label: &SymbolLabel) -> Place {
    Place {
        id: label.id.get(),
        qualified_name: label.qualified_name.as_str().to_owned(),
        kind: label.kind.label(),
    }
}

/// Where and how a symbol is used: what both `find_usages` and `get_context` say of a reference.
#[derive(Serialize)]
pub(super) struct Site {
    kind: &'static str,
    /// `certain` or `probable`; a probable usage is the resolver's best guess.
    confidence: &'static str,
    /// `true` only if level 2 (an index of the language's own tooling) produced the usage.
    verified: bool,
    path: String,
    line: u32,
    column: u32,
}

pub(super) fn site(entry: &UsageEntry) -> Site {
    let start = entry.reference.span.start();
    Site {
        kind: entry.reference.kind.label(),
        confidence: entry.reference.confidence.label(),
        verified: entry.reference.verified,
        path: entry.path.as_str().to_owned(),
        line: start.line + LINE_OFFSET,
        column: start.column + COLUMN_OFFSET,
    }
}

#[derive(Serialize)]
struct Usage {
    depth: u32,
    #[serde(flatten)]
    site: Site,
    from: Place,
    to: Place,
}

fn usage(entry: &UsageEntry) -> Usage {
    Usage {
        depth: entry.depth,
        site: site(entry),
        from: place(&entry.from),
        to: place(&entry.to),
    }
}

#[derive(Serialize)]
struct UsagesAnswer {
    snapshot: SnapshotInfo,
    symbol: Place,
    direction: &'static str,
    depth: u32,
    include_tests: bool,
    total: usize,
    /// Of the listed usages, those that level 2 verified.
    verified: usize,
    /// Of the listed usages, those that only level 1 found; they may be wrong or incomplete.
    unchecked: usize,
    /// `true` if any listed usage is unchecked: the answer is preliminary.
    preliminary: bool,
    /// The `offset` of the next page of `usages`; nothing if the last usage is listed.
    next_offset: Option<usize>,
    usages: Vec<Usage>,
    notice: Option<CodeReport>,
    /// What the bridge rules of the project add: usages across languages that a rule declared.
    /// They are not in `usages` and never count as `verified`.
    via_bridge: BridgeAnswer,
    /// How far the answer can be trusted (ADR 0233).
    reliability: Reliability,
}

/// The question of `find_usages` for the symbol.
fn usage_query(
    args: &UsagesArgs,
    symbol: SymbolId,
    (direction, depth): (Direction, u32),
) -> UsageQuery {
    UsageQuery {
        symbol,
        direction,
        depth,
        include_tests: args.include_tests.unwrap_or(false),
    }
}

/// The direction a caller named, or `default` if it named none.
pub(super) fn parse_direction(
    text: Option<&str>,
    default: Direction,
) -> Result<Direction, McpError> {
    match text {
        None => Ok(default),
        Some(DIRECTION_INCOMING) => Ok(Direction::Incoming),
        Some(DIRECTION_OUTGOING) => Ok(Direction::Outgoing),
        Some(_) => Err(McpError::ArgumentsInvalid(ARG_DIRECTION.to_owned())),
    }
}

pub(super) const fn direction_label(direction: Direction) -> &'static str {
    match direction {
        Direction::Incoming => DIRECTION_INCOMING,
        Direction::Outgoing => DIRECTION_OUTGOING,
    }
}

/// The notice that tells a caller its request was cut or reduced, if it was.
pub(super) fn cut_notice(
    window: PageWindow,
    total: usize,
    depth_clamped: Option<u32>,
) -> Option<CodeReport> {
    let next = window.next_offset(total);
    let mut report = match (window.notice(next, Some(total)), depth_clamped) {
        (Some(report), _) => report,
        (None, Some(_)) => {
            truncation_notice(u32::try_from(window.limit).unwrap_or(u32::MAX), Some(total))
        }
        (None, None) => return None,
    };
    if let Some(depth) = depth_clamped {
        report.params.insert(PARAM_DEPTH, depth.to_string());
    }
    Some(report)
}

#[derive(Serialize)]
struct Affected {
    id: u64,
    qualified_name: String,
    kind: &'static str,
    depth: u32,
    path: String,
    visibility: Option<&'static str>,
    /// Whether the symbol is public and so part of an interface others may build on.
    public_interface: bool,
    /// `true` only if every reference on the way to the symbol is verified by level 2.
    verified: bool,
    layer: Option<String>,
}

fn affected(project: &Layering, symbol: &ImpactedSymbol) -> Affected {
    Affected {
        id: symbol.label.id.get(),
        qualified_name: symbol.label.qualified_name.as_str().to_owned(),
        kind: symbol.label.kind.label(),
        depth: symbol.depth,
        path: symbol.path.as_str().to_owned(),
        visibility: symbol.visibility.map(Visibility::label),
        public_interface: symbol.visibility == Some(Visibility::Public),
        verified: symbol.verified,
        layer: project.layer_of(symbol.label.qualified_name.as_str()),
    }
}

/// How many of the listed symbols each layer owns.
#[derive(Serialize)]
struct LayerCount {
    layer: String,
    count: usize,
}

/// How many of the reached symbols each layer owns; `names` holds every reached symbol, not only
/// the listed page.
fn count_layers(project: &Layering, names: &[QualifiedName]) -> Vec<LayerCount> {
    let mut counts: BTreeMap<String, usize> = BTreeMap::new();
    for layer in names
        .iter()
        .filter_map(|name| project.layer_of(name.as_str()))
    {
        *counts.entry(layer).or_default() += 1;
    }
    counts
        .into_iter()
        .map(|(layer, count)| LayerCount { layer, count })
        .collect()
}

/// One page of the symbols a change reaches.
struct AffectedPage {
    symbols: Vec<Affected>,
    /// The layers of all reached symbols with their numbers, also of those not on the page.
    layers: Vec<LayerCount>,
    next_offset: Option<usize>,
    total: usize,
    probable_end: usize,
}

#[derive(Serialize)]
struct ImpactAnswer {
    snapshot: SnapshotInfo,
    symbol: Place,
    depth: u32,
    total: usize,
    /// Of all reached symbols, those the walk did not go on from because only a probable
    /// reference reached them (ADR 0300): more may follow behind them; level 2 closes the gap.
    probable_end: usize,
    /// Layers of all reached symbols (not only the listed ones), with the number of symbols in
    /// each.
    layers: Vec<LayerCount>,
    public_interfaces: usize,
    /// Of the listed symbols, those that only verified references lead to.
    verified: usize,
    /// Of the listed symbols, those that at least one unchecked reference leads to.
    unchecked: usize,
    /// `true` if any listed symbol is unchecked: the analysis is preliminary.
    preliminary: bool,
    /// The `offset` of the next page of `symbols`; nothing if the last symbol is listed.
    next_offset: Option<usize>,
    symbols: Vec<Affected>,
    notice: Option<CodeReport>,
    /// The symbols that use the changed symbol over a bridge rule, one step only.
    via_bridge: BridgeAnswer,
    /// How far the answer can be trusted (ADR 0233).
    reliability: Reliability,
}

impl Tools {
    /// The references that use a symbol or that it uses, nearest step first.
    ///
    /// # Errors
    /// `AUTH-401` if the principal may not read, `MCP-101` for an invalid symbol, direction or
    /// depth, `MCP-202` if the symbol does not exist, `MCP-201` and `MCP-203` for the project,
    /// or the code of a failing port.
    pub fn find_usages(&self, principal: &Principal, args: &UsagesArgs) -> Result<Value, McpError> {
        access::require(principal, READ_TOOL_PERMISSION)?;
        parse_key(&args.symbol)?;
        let direction = parse_direction(args.direction.as_deref(), Direction::Incoming)?;
        let depth = self.apply_depth(args.depth)?;
        let scope = self.scope(args.project)?;
        let window = self.list_window(args.offset, args.limit);
        let found = self.find_symbol(&scope, &args.symbol)?;
        let query = usage_query(args, found.symbol.id, (direction, depth.value));
        let page = self
            .usage_index()
            .usages(scope.snapshot.id, &query, window.fetch_limit())?;
        let notice = cut_notice(window, page.total, depth.clamped.then_some(depth.value));
        let (entries, next_offset) = window.page_of(page.entries);
        let via_bridge =
            self.bridge_answer(&scope, found.symbol.id, direction, window.limit_u32())?;
        let reliability =
            self.reliability(scope.project.id, (page.total == 0, Some(&found.language)))?;
        let usages: Vec<Usage> = entries.iter().map(usage).collect();
        let verified = usages.iter().filter(|found| found.site.verified).count();
        to_json(&UsagesAnswer {
            snapshot: scope.info.clone(),
            symbol: place_of(&found.symbol),
            direction: direction_label(direction),
            depth: depth.value,
            include_tests: query.include_tests,
            total: page.total,
            verified,
            unchecked: usages.len() - verified,
            preliminary: verified < usages.len(),
            next_offset,
            usages,
            notice,
            via_bridge,
            reliability,
        })
    }

    /// One page of the symbols a change of `symbol` can reach, the `offset` of the next page and
    /// the number of all symbols.
    fn affected_page(
        &self,
        scope: &Scope,
        symbol: SymbolId,
        window: PageWindow,
    ) -> Result<AffectedPage, McpError> {
        let page = self.usage_index().impact(
            scope.snapshot.id,
            symbol,
            self.max_depth(),
            window.fetch_limit(),
        )?;
        let (shown, next_offset) = window.page_of(page.symbols);
        let layering = self.layering(scope)?;
        Ok(AffectedPage {
            symbols: shown.iter().map(|one| affected(&layering, one)).collect(),
            layers: count_layers(&layering, &page.names),
            next_offset,
            total: page.total,
            probable_end: page.probable_end,
        })
    }

    /// The symbols a change of one symbol can reach, grouped by layer, with the public
    /// interfaces among them marked. References from tests count; the walk goes as deep as
    /// `mcp.max_depth` allows.
    ///
    /// # Errors
    /// `AUTH-401` if the principal may not read, `MCP-101` for an invalid symbol, `MCP-202`
    /// if it does not exist, `MCP-201` and `MCP-203` for the project, or the code of a failing
    /// port.
    pub fn impact_of_change(
        &self,
        principal: &Principal,
        args: &ImpactArgs,
    ) -> Result<Value, McpError> {
        access::require(principal, READ_TOOL_PERMISSION)?;
        parse_key(&args.symbol)?;
        let scope = self.scope(args.project)?;
        let window = self.list_window(args.offset, args.limit);
        let found = self.find_symbol(&scope, &args.symbol)?;
        let page = self.affected_page(&scope, found.symbol.id, window)?;
        let verified = page.symbols.iter().filter(|symbol| symbol.verified).count();
        let notice = cut_notice(window, page.total, None);
        let via_bridge = self.bridge_answer(
            &scope,
            found.symbol.id,
            Direction::Incoming,
            window.limit_u32(),
        )?;
        let reliability =
            self.reliability(scope.project.id, (page.total == 0, Some(&found.language)))?;
        to_json(&ImpactAnswer {
            snapshot: scope.info.clone(),
            symbol: place_of(&found.symbol),
            depth: self.max_depth(),
            total: page.total,
            probable_end: page.probable_end,
            layers: page.layers,
            public_interfaces: page.symbols.iter().filter(|s| s.public_interface).count(),
            verified,
            unchecked: page.symbols.len() - verified,
            preliminary: verified < page.symbols.len(),
            next_offset: page.next_offset,
            symbols: page.symbols,
            notice,
            via_bridge,
            reliability,
        })
    }
}
