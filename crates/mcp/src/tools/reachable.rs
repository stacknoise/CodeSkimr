//! `find_reachable` (ADR 0217): the symbols a walk over the calls reaches from one symbol, or
//! the symbols that reach it.

use codeskimr_application::access;
use codeskimr_application::path_reach::{
    ReachOutcome, Reached as ReachedSymbol, Way, find_reachable,
};
use codeskimr_application::ports::{SymbolDetail, SymbolKey, SymbolLabel};
use codeskimr_domain::{Confidence, Direction, Principal, UsageQuery};
use serde::Serialize;
use serde_json::Value;

use super::usages::{Place, direction_label, parse_direction, place, place_of};
use super::{Scope, SnapshotInfo, Tools, parse_key, to_json};
use crate::args::ReachableArgs;
use crate::consts::{ARG_DEPTH, READ_TOOL_PERMISSION};
use crate::error::{CodeReport, McpError};

#[derive(Serialize)]
struct Reached {
    #[serde(flatten)]
    symbol: Place,
    /// The file that declares the symbol.
    file: Option<String>,
    /// Steps of the shortest path.
    distance: u32,
    /// `certain` only if every step of that path is.
    confidence: &'static str,
}

#[derive(Serialize)]
struct Answer {
    snapshot: SnapshotInfo,
    symbol: Place,
    direction: &'static str,
    /// Steps deep that were searched.
    depth: u32,
    total: usize,
    /// The `offset` of the next page of `symbols`; nothing if the last symbol is listed.
    next_offset: Option<usize>,
    symbols: Vec<Reached>,
    /// `true` if a limit stopped the walk before it was done.
    cut: bool,
    notice: Option<CodeReport>,
}

impl Tools {
    /// The symbols reached from one symbol over the calls (`outgoing`, the default) or the symbols
    /// that reach it (`incoming`), nearest first, each with the length of its shortest path.
    ///
    /// # Errors
    /// `AUTH-401` if the principal may not read, `MCP-101` for an invalid symbol, direction or a
    /// depth of zero, `MCP-202` if the symbol does not exist, `MCP-201` and `MCP-203` for the
    /// project, or the code of a failing port.
    pub fn find_reachable(
        &self,
        principal: &Principal,
        args: &ReachableArgs,
    ) -> Result<Value, McpError> {
        access::require(principal, READ_TOOL_PERMISSION)?;
        parse_key(&args.symbol)?;
        if args.depth == Some(0) {
            return Err(McpError::ArgumentsInvalid(ARG_DEPTH.to_owned()));
        }
        let direction = parse_direction(args.direction.as_deref(), Direction::Outgoing)?;
        let scope = self.scope(args.project)?;
        let start = self.find_symbol(&scope, &args.symbol)?;
        let outcome = self.walk_calls(&scope, &start, direction, args)?;
        let window = self.list_window(args.offset, args.limit);
        let total = outcome.reached.len();
        let next_offset = window.next_offset(total);
        let mut symbols = Vec::new();
        for reached in window.take(&outcome.reached) {
            symbols.push(self.describe(&scope, reached)?);
        }
        to_json(&Answer {
            snapshot: scope.info.clone(),
            symbol: place_of(&start.symbol),
            direction: direction_label(direction),
            depth: outcome.depth,
            total,
            next_offset,
            notice: window.notice(next_offset, Some(total)),
            symbols,
            cut: outcome.cut,
        })
    }

    /// Follows the calls one step at a time from `start`.
    fn walk_calls(
        &self,
        scope: &Scope,
        start: &SymbolDetail,
        direction: Direction,
        args: &ReachableArgs,
    ) -> Result<ReachOutcome, McpError> {
        let label = SymbolLabel {
            id: start.symbol.id,
            qualified_name: start.symbol.qualified_name.clone(),
            kind: start.symbol.kind,
        };
        let way = match direction {
            Direction::Outgoing => Way::Forward,
            Direction::Incoming => Way::Backward,
        };
        let include_tests = args.include_tests.unwrap_or(false);
        Ok(find_reachable(
            &label,
            way,
            args.depth.unwrap_or_default(),
            |at| {
                let query = UsageQuery {
                    symbol: at.id,
                    direction,
                    depth: 1,
                    include_tests,
                };
                Ok(self
                    .usage_index()
                    .usages(scope.snapshot.id, &query, self.max_limit())?
                    .entries)
            },
        )?)
    }

    /// One reached symbol with the file that declares it.
    fn describe(&self, scope: &Scope, reached: &ReachedSymbol) -> Result<Reached, McpError> {
        let file = self
            .index()
            .symbol(scope.snapshot.id, &SymbolKey::Id(reached.symbol.id))?
            .map(|detail| detail.path.to_string());
        let confidence = if reached.presumed {
            Confidence::Probable
        } else {
            Confidence::Certain
        };
        Ok(Reached {
            symbol: place(&reached.symbol),
            file,
            distance: reached.distance,
            confidence: confidence.label(),
        })
    }
}
