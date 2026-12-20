//! `editor.symbol_at`: the innermost symbol of a file that holds a line and a column (ADR 0261).

use std::cmp::Reverse;
use std::sync::Arc;

use codeskimr_application::error::CodedError;
use codeskimr_application::registry::{Command, CommandDescriptor, CommandId, Request};
use codeskimr_domain::{Permission, Position, Symbol};
use serde::{Deserialize, Serialize};

use super::lens::{Lens, SymbolOut};
use super::{EditorQueryPorts, Header};
use crate::consts::{
    EDITOR_QUERY_SCHEMA, EDITOR_SYMBOL_AT, EDITOR_SYMBOL_AT_DESCRIPTION, EDITOR_SYMBOL_AT_TITLE,
};

/// The input of `editor.symbol_at`.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PlaceInput {
    /// Id of the project, from `editor.projects`.
    pub project: u64,
    /// The path of the file relative to the root of the working copy.
    pub path: String,
    /// Zero-based line.
    pub line: u32,
    /// Zero-based column.
    pub column: u32,
}

/// The answer of `editor.symbol_at`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct SymbolAtOut {
    /// `schema`, `stale` and `preliminary`.
    #[serde(flatten)]
    pub header: Header,
    /// Id of the project.
    pub project: u64,
    /// Id of the newest snapshot.
    pub snapshot: u64,
    /// The BLAKE3 hash of the file as the scan read it.
    pub file_hash: String,
    /// The symbol, `null` if none holds the place.
    pub symbol: Option<SymbolOut>,
}

/// The innermost of the symbols that hold `place`: the one that starts last, and the one that ends
/// first of those.
pub(crate) fn innermost(symbols: &[Symbol], place: Position) -> Option<&Symbol> {
    let holds = |symbol: &&Symbol| {
        let span = symbol.span;
        let at = (place.line, place.column);
        (span.start().line, span.start().column) <= at && at <= (span.end().line, span.end().column)
    };
    symbols.iter().filter(holds).max_by_key(|symbol| {
        let (start, end) = (symbol.span.start(), symbol.span.end());
        ((start.line, start.column), Reverse((end.line, end.column)))
    })
}

/// Gives the symbol at a place of a file.
pub struct EditorSymbolAt {
    /// What the command reads.
    pub ports: Arc<EditorQueryPorts>,
}

impl Command for EditorSymbolAt {
    type Input = PlaceInput;
    type Output = SymbolAtOut;

    const DESCRIPTOR: CommandDescriptor = CommandDescriptor {
        id: CommandId::new(EDITOR_SYMBOL_AT),
        title_key: EDITOR_SYMBOL_AT_TITLE,
        description_key: EDITOR_SYMBOL_AT_DESCRIPTION,
        shortcut: None,
        read_only: true,
        permission: Permission::Read,
    };
    const EDITOR_KEY: bool = true;

    /// # Errors
    /// The same as `editor.file_overview`.
    fn execute(&self, request: Request<'_, Self>) -> Result<SymbolAtOut, CodedError> {
        let ports = &self.ports;
        let input = &request.input;
        let file = ports.scanned_file(input.project, &input.path)?;
        let rows = ports.file_rows(file.snapshot.id, &file.path)?;
        let symbols: Vec<Symbol> = rows.iter().map(|(symbol, _)| symbol.clone()).collect();
        let place = Position {
            line: input.line,
            column: input.column,
        };
        let symbol = match innermost(&symbols, place) {
            Some(found) => {
                let lens = Lens::new(ports, file.project.clone(), file.snapshot.id)?;
                let fact = rows
                    .iter()
                    .find(|(symbol, _)| symbol.id == found.id)
                    .and_then(|(_, fact)| fact.as_ref());
                Some(lens.symbol((found, fact), true)?)
            }
            None => None,
        };
        Ok(SymbolAtOut {
            header: Header {
                schema: EDITOR_QUERY_SCHEMA,
                stale: ports.stale(file.project.id),
                preliminary: symbol
                    .as_ref()
                    .is_some_and(|symbol| symbol.uses_presumed > 0),
            },
            project: file.project.id.get(),
            snapshot: file.snapshot.id.get(),
            file_hash: file.hash,
            symbol,
        })
    }
}
