//! The command behind the choice of an end of the tab "Path" (ADR 0217): the symbols that a
//! path can lead to from a symbol, or can start from to reach it, over the calls in the index.

use std::sync::Arc;

use codeskimr_application::access;
use codeskimr_application::error::CodedError;
use codeskimr_application::path_reach::{Reached, Way, find_reachable};
use codeskimr_application::ports::{SymbolKey, SymbolLabel};
use codeskimr_application::registry::{Command, CommandDescriptor, CommandId, Request};
use codeskimr_codes::ErrorCode;
use codeskimr_domain::{Direction, Permission, ProjectId, SymbolId, UsageQuery};
use serde::{Deserialize, Serialize};

use crate::consts::{
    DIRECT_DEPTH, SYMBOLS_PATH_REACH, SYMBOLS_PATH_REACH_DESCRIPTION, SYMBOLS_PATH_REACH_TITLE,
    USAGES_LIMIT,
};
use crate::ports::PathPorts;

/// The way the calls are followed from the symbol that is set.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ReachWay {
    /// The symbol is the start: list what it can reach, the candidates for the target.
    Forward,
    /// The symbol is the target: list what can reach it, the candidates for the start.
    Backward,
}

/// The input of `symbols.path_reach`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
pub struct ReachInput {
    /// Id of the project.
    pub project: u64,
    /// Id of the symbol that is set.
    pub symbol: u64,
    /// Which end of the path the symbol is.
    pub way: ReachWay,
    /// Most steps; zero or absent means the default, never more than the maximum.
    #[serde(default)]
    pub depth: u32,
    /// Whether calls from test code count.
    #[serde(default)]
    pub include_tests: bool,
}

/// One symbol a path can lead to or from.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Reach {
    /// Id of the symbol.
    pub id: u64,
    /// Simple name.
    pub name: String,
    /// Qualified name.
    pub qualified_name: String,
    /// Kind label.
    pub kind: &'static str,
    /// File that declares it.
    pub path: String,
    /// Id of the enclosing symbol.
    pub parent: Option<u64>,
    /// Steps of the shortest path.
    pub distance: u32,
    /// `certain` if every step of that path is, else `probable`.
    pub confidence: &'static str,
}

/// The answer of `symbols.path_reach`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct ReachOut {
    /// Id of the snapshot the answer is from.
    pub snapshot: u64,
    /// Steps deep that were searched.
    pub depth: u32,
    /// The symbols, nearest first.
    pub symbols: Vec<Reach>,
    /// Whether a limit stopped the search or cut the list.
    pub cut: bool,
}

/// The symbols a call path can start from or lead to.
pub struct SymbolPathReach {
    /// What the command reads.
    pub ports: Arc<PathPorts>,
}

impl SymbolPathReach {
    fn describe(
        &self,
        snapshot: codeskimr_domain::SnapshotId,
        reached: &Reached,
    ) -> Result<Option<Reach>, CodedError> {
        let key = SymbolKey::Id(reached.symbol.id);
        let Some(detail) = self.ports.index.symbol(snapshot, &key)? else {
            return Ok(None);
        };
        let certain = codeskimr_domain::Confidence::Certain.label();
        let probable = codeskimr_domain::Confidence::Probable.label();
        Ok(Some(Reach {
            id: detail.symbol.id.get(),
            name: detail.symbol.name.to_string(),
            qualified_name: detail.symbol.qualified_name.to_string(),
            kind: detail.symbol.kind.label(),
            path: detail.path.to_string(),
            parent: detail.symbol.parent.map(SymbolId::get),
            distance: reached.distance,
            confidence: if reached.presumed { probable } else { certain },
        }))
    }

    fn reach(&self, input: ReachInput) -> Result<ReachOut, CodedError> {
        let ports = &self.ports;
        let (_, snapshot) = ports.current(ProjectId::new(input.project))?;
        let detail = ports
            .index
            .symbol(snapshot, &SymbolKey::Id(SymbolId::new(input.symbol)))?
            .ok_or_else(|| CodedError::new(ErrorCode::SymbolNotFound))?;
        let start = SymbolLabel {
            id: detail.symbol.id,
            qualified_name: detail.symbol.qualified_name.clone(),
            kind: detail.symbol.kind,
        };
        let (way, direction) = match input.way {
            ReachWay::Forward => (Way::Forward, Direction::Outgoing),
            ReachWay::Backward => (Way::Backward, Direction::Incoming),
        };
        let outcome = find_reachable(&start, way, input.depth, |at| {
            let query = UsageQuery {
                symbol: at.id,
                direction,
                depth: DIRECT_DEPTH,
                include_tests: input.include_tests,
            };
            Ok(ports.usages.usages(snapshot, &query, USAGES_LIMIT)?.entries)
        })?;
        let mut symbols = Vec::with_capacity(outcome.reached.len());
        for reached in &outcome.reached {
            symbols.extend(self.describe(snapshot, reached)?);
        }
        Ok(ReachOut {
            snapshot: snapshot.get(),
            depth: outcome.depth,
            symbols,
            cut: outcome.cut,
        })
    }
}

impl Command for SymbolPathReach {
    type Input = ReachInput;
    type Output = ReachOut;

    const DESCRIPTOR: CommandDescriptor = CommandDescriptor {
        id: CommandId::new(SYMBOLS_PATH_REACH),
        title_key: SYMBOLS_PATH_REACH_TITLE,
        description_key: SYMBOLS_PATH_REACH_DESCRIPTION,
        shortcut: None,
        read_only: true,
        permission: Permission::Read,
    };

    fn execute(&self, request: Request<'_, Self>) -> Result<ReachOut, CodedError> {
        access::require(request.principal, Permission::Read)?;
        self.reach(request.input)
    }
}
