//! The command `explorer.locate`: finds the symbol of the newest scan that carries a qualified
//! name. A screen that shows symbols of an older scan (the comparison of two scans) uses it to open
//! the same symbol in the explorer, because symbol ids differ between scans.

use std::sync::Arc;

use codeskimr_application::{
    access,
    error::CodedError,
    registry::{Command, CommandDescriptor, CommandId, Request},
};
use codeskimr_domain::{LINE_OFFSET, Permission};
use serde::{Deserialize, Serialize};

use super::consts::{EXPLORER_LOCATE, LOCATE_DESCRIPTION, LOCATE_TITLE};
use super::explorer::ExplorerPorts;
use super::rules::SymbolRef;
use super::rules_symbols::{resolve_detail, symbol_ref};

/// The input of `explorer.locate`.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct LocateInput {
    /// Id of the project.
    pub project: u64,
    /// Qualified name of the symbol.
    pub name: String,
}

/// The answer of `explorer.locate`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct LocateOut {
    /// The symbol of the newest scan, `null` if the project has no scan or the scan has no symbol
    /// of that name.
    pub symbol: Option<SymbolRef>,
    /// The line where the symbol starts in the newest scan, counted from 1; `null` without a
    /// symbol. A jump from an older scan adds the line inside the symbol to it.
    pub line: Option<u32>,
}

/// Looks a qualified name up in the newest scan of a project.
pub struct ExplorerLocate {
    pub(super) ports: Arc<ExplorerPorts>,
}

impl Command for ExplorerLocate {
    type Input = LocateInput;
    type Output = LocateOut;

    const DESCRIPTOR: CommandDescriptor = CommandDescriptor {
        id: CommandId::new(EXPLORER_LOCATE),
        title_key: LOCATE_TITLE,
        description_key: LOCATE_DESCRIPTION,
        shortcut: None,
        read_only: true,
        permission: Permission::Read,
    };

    /// # Errors
    /// `AUTH-401` without the right to read, `PRJ-201` for an unknown project.
    fn execute(&self, request: Request<'_, Self>) -> Result<LocateOut, CodedError> {
        access::require(request.principal, Permission::Read)?;
        let (_, newest) = self.ports.project_and_newest(request.input.project)?;
        let found = newest.and_then(|snapshot| {
            resolve_detail(self.ports.index.as_ref(), snapshot.id, &request.input.name)
        });
        let line = found
            .as_ref()
            .map(|detail| detail.symbol.span.start().line + LINE_OFFSET);
        let symbol = found.as_ref().map(symbol_ref);
        Ok(LocateOut { symbol, line })
    }
}
