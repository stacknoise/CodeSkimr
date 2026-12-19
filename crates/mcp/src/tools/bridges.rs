//! The usages that the bridge rules of a project add to `find_usages` and `impact_of_change`
//! (ADR 0126). They are listed apart from the usages of the scan: a rule declared them, nothing
//! checked them, so they are never `certain` and never count as verified.

use codeskimr_application::bridges::BridgeView;
use codeskimr_application::config::BridgeKind;
use codeskimr_application::ports::{SymbolDetail, SymbolKey};
use codeskimr_codes::{Coded, ErrorCode};
use codeskimr_domain::{Direction, SymbolId};
use serde::Serialize;

use super::usages::{Place, place_of};
use super::{Scope, Tools, truncation_notice};
use super::{SnapshotInfo, to_json};
use crate::args::ProjectArgs;
use crate::consts::{
    CERTAINTY_DECLARED, ORIGIN_BRIDGE, PARAM_LINKS, PARAM_RULE, READ_TOOL_PERMISSION,
};
use crate::error::{CodeReport, McpError};
use codeskimr_application::access;
use codeskimr_application::bridge_main_report::MainBridgeReport;
use codeskimr_application::bridge_report::{BridgeReport, bridge_report};
use codeskimr_domain::Principal;
use serde_json::Value;

/// A symbol that another language uses over a contract, or one that it uses.
#[derive(Serialize)]
pub(super) struct BridgeUsage {
    origin: &'static str,
    certainty: &'static str,
    rule: String,
    kind: BridgeKind,
    contract: String,
    other: Place,
    path: String,
}

/// What the bridges say of one symbol.
#[derive(Serialize)]
pub(super) struct BridgeAnswer {
    /// How many bridge links the symbol has, also those that are not listed.
    total: usize,
    usages: Vec<BridgeUsage>,
    /// Notices of the bridges (a rule that is too wide) and of the cut of the list.
    notices: Vec<CodeReport>,
}

fn usage(rule: String, kind: BridgeKind, contract: String, other: &SymbolDetail) -> BridgeUsage {
    BridgeUsage {
        origin: ORIGIN_BRIDGE,
        certainty: CERTAINTY_DECLARED,
        rule,
        kind,
        contract,
        other: place_of(&other.symbol),
        path: other.path.as_str().to_owned(),
    }
}

/// One `CFG-107` notice for every rule that was too wide to link anything.
fn too_wide_notices(view: &BridgeView) -> Vec<CodeReport> {
    view.too_wide()
        .into_iter()
        .map(|(rule, links)| {
            CodeReport::new(
                ErrorCode::BridgeRuleTooWide,
                [
                    (PARAM_RULE, rule.to_owned()),
                    (PARAM_LINKS, links.to_string()),
                ],
            )
        })
        .collect()
}

impl Tools {
    /// The bridge links of `symbol` in the snapshot of `scope`, at most `limit` of them listed.
    /// The links of a project without bridge rules are none, and no symbol is read for it.
    pub(super) fn bridge_answer(
        &self,
        scope: &Scope,
        symbol: SymbolId,
        direction: Direction,
        limit: u32,
    ) -> Result<BridgeAnswer, McpError> {
        // A project file that cannot be read must not take the usages of the scan with it: the
        // answer carries the code of the failure and lists no bridge.
        let view = match self.bridge_links().view(&scope.project, scope.snapshot.id) {
            Ok(view) => view,
            Err(error) => {
                return Ok(BridgeAnswer {
                    total: 0,
                    usages: Vec::new(),
                    notices: vec![CodeReport::new(error.code(), [])],
                });
            }
        };
        let uses = view.uses_of(symbol, direction);
        let mut notices = too_wide_notices(&view);
        if uses.len() > limit as usize {
            notices.push(truncation_notice(limit, Some(uses.len())));
        }
        let mut usages = Vec::new();
        for found in uses.iter().take(limit as usize) {
            let key = SymbolKey::Id(found.other);
            if let Some(other) = self.index().symbol(scope.snapshot.id, &key)? {
                usages.push(usage(
                    found.rule.clone(),
                    found.kind,
                    found.contract.clone(),
                    &other,
                ));
            }
        }
        Ok(BridgeAnswer {
            total: uses.len(),
            usages,
            notices,
        })
    }
}

/// The answer of `get_bridges`.
#[derive(Serialize)]
struct BridgesAnswer {
    snapshot: SnapshotInfo,
    #[serde(flatten)]
    report: BridgeReport,
}

/// The answer of `get_bridges` for a main project (ADR 0256).
#[derive(Serialize)]
struct MainBridgesAnswer {
    main: bool,
    #[serde(flatten)]
    report: MainBridgeReport,
}

impl Tools {
    /// The bridge rules of a project and what each links in its newest scan.
    ///
    /// # Errors
    /// `AUTH-401` if the principal may not read, `MCP-201` and `MCP-203` for the project,
    /// `CFG-101` / `CFG-102` if the project file cannot be read or holds an invalid value, `CFG-114`
    /// for a rule of a main project that names no sub project of it, or the code of a failing port.
    pub fn get_bridges(
        &self,
        principal: &Principal,
        args: &ProjectArgs,
    ) -> Result<Value, McpError> {
        access::require(principal, READ_TOOL_PERMISSION)?;
        // A main project has no snapshot of its own: its bridges reach over its sub projects.
        if let Some(report) = self
            .bridge_links()
            .main_report(&self.project(args.project)?)?
        {
            return to_json(&MainBridgesAnswer { main: true, report });
        }
        let scope = self.scope(args.project)?;
        let view = self
            .bridge_links()
            .view(&scope.project, scope.snapshot.id)?;
        let report = bridge_report(&view, self.index(), scope.snapshot.id)?;
        to_json(&BridgesAnswer {
            snapshot: scope.info.clone(),
            report,
        })
    }
}
