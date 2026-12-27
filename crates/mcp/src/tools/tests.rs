//! `find_tests`: which tests reach a symbol, and which code no test reaches (ADR 0218).

use codeskimr_application::access;
use codeskimr_application::ports::{
    ReachColumn, ReachFilter, ReachSort, ReachTotals, TestHit, UntestedPage, UntestedQuery,
    UntestedRow,
};
use codeskimr_domain::{LanguageId, Principal, ReachState, Visibility};
use serde::Serialize;
use serde_json::Value;

use super::usages::{Place, place_of};
use super::{PageWindow, Scope, SnapshotInfo, Tools, optional_label, to_json, truncation_notice};
use crate::args::TestsArgs;
use crate::consts::{
    ARG_FILTER, ARG_LANGUAGE, ARG_SORT, ARG_VISIBILITY, REACH_DIRECT, REACH_INDIRECT,
    REACH_NOT_REACHED, READ_TOOL_PERMISSION, TESTS_NOTE, TESTS_ORDER_MAX,
};
use crate::error::{CodeReport, McpError};

/// A test that reaches the symbol.
#[derive(Serialize)]
struct Test {
    id: u64,
    qualified_name: String,
    path: String,
    /// Number of references from the test to the symbol, at least one.
    distance: u32,
    /// `true` if every reference on the way is certain; `false` if the way is an assumption.
    checked: bool,
    /// The symbol the test uses first on the way; the symbol itself if the test uses it directly.
    first_step: Option<String>,
}

fn test(hit: &TestHit) -> Test {
    Test {
        id: hit.id.get(),
        qualified_name: hit.qualified_name.as_str().to_owned(),
        path: hit.path.as_str().to_owned(),
        distance: hit.distance,
        checked: hit.checked,
        first_step: hit.first_step.as_ref().map(|name| name.as_str().to_owned()),
    }
}

#[derive(Serialize)]
struct TestsAnswer {
    snapshot: SnapshotInfo,
    /// What the answer means: reachability in the call graph, not line coverage.
    note: &'static str,
    symbol: Place,
    /// How many tests reach the symbol (before `limit` cuts the list).
    total: usize,
    /// `direct`, `indirect` or `not_reached`.
    reach: &'static str,
    tests: Vec<Test>,
    /// The `offset` of the next page; nothing if the last test is listed.
    next_offset: Option<usize>,
    notice: Option<CodeReport>,
}

/// A symbol of the list with how near the tests reach it.
#[derive(Serialize)]
struct Row {
    id: u64,
    name: String,
    qualified_name: String,
    kind: &'static str,
    path: String,
    language: String,
    visibility: Option<&'static str>,
    /// Usages from production code.
    usages: u32,
    /// `direct`, `indirect` or `not_reached`.
    reach: &'static str,
    /// Steps from the nearest test; none if no test reaches the symbol.
    distance: Option<u32>,
    /// `true` if every reference on the way from that test is certain.
    checked: bool,
}

const fn reach_label(state: ReachState) -> &'static str {
    match state {
        ReachState::Direct => REACH_DIRECT,
        ReachState::Indirect => REACH_INDIRECT,
        ReachState::NotReached => REACH_NOT_REACHED,
    }
}

fn row(found: &UntestedRow) -> Row {
    let fact = &found.facts;
    Row {
        id: fact.id.get(),
        name: fact.name.to_string(),
        qualified_name: fact.qualified_name.as_str().to_owned(),
        kind: fact.kind.label(),
        path: fact.path.as_str().to_owned(),
        language: fact.language.to_string(),
        visibility: fact.visibility.map(Visibility::label),
        usages: fact.usage.total,
        reach: reach_label(found.state),
        distance: found.distance,
        checked: found.checked,
    }
}

/// The sums over the callables of production code.
#[derive(Serialize)]
struct Totals {
    symbols: u32,
    direct: u32,
    indirect: u32,
    not_reached: u32,
    not_reached_public: u32,
    tests: u32,
}

const fn totals(sums: ReachTotals) -> Totals {
    Totals {
        symbols: sums.symbols,
        direct: sums.direct,
        indirect: sums.indirect,
        not_reached: sums.not_reached,
        not_reached_public: sums.not_reached_public,
        tests: sums.tests,
    }
}

#[derive(Serialize)]
struct UntestedAnswer {
    snapshot: SnapshotInfo,
    note: &'static str,
    /// True when the project is too large for the count of the reach: every symbol shows as not
    /// reached then, and the answer cannot be trusted.
    not_counted: bool,
    /// True when the count of the reach failed: every symbol shows as not reached then, and the
    /// answer cannot be trusted either.
    count_failed: bool,
    totals: Totals,
    /// How many symbols the filters match, before `limit` cuts the list.
    total: usize,
    next_offset: Option<usize>,
    symbols: Vec<Row>,
    notice: Option<CodeReport>,
}

fn filter_of(text: Option<&str>) -> Result<ReachFilter, McpError> {
    text.map_or(Ok(ReachFilter::NeedsTest), |text| {
        text.parse()
            .map_err(|()| McpError::ArgumentsInvalid(ARG_FILTER.to_owned()))
    })
}

fn query(args: &TestsArgs, window: PageWindow) -> Result<UntestedQuery, McpError> {
    let language = args
        .language
        .as_deref()
        .map(LanguageId::new)
        .transpose()
        .map_err(|_| McpError::ArgumentsInvalid(ARG_LANGUAGE.to_owned()))?;
    Ok(UntestedQuery {
        filter: filter_of(args.filter.as_deref())?,
        visibility: optional_label::<Visibility>(args.visibility.as_deref(), ARG_VISIBILITY)?,
        language,
        only_checked: args.only_checked.unwrap_or(false),
        sort: optional_label::<ReachColumn>(args.sort.as_deref(), ARG_SORT)?.map(|column| {
            ReachSort {
                column,
                descending: args.descending.unwrap_or(false),
            }
        }),
        offset: window.offset,
        limit: window.limit,
    })
}

impl Tools {
    /// Answers which tests reach a symbol (with `symbol`), or which code no test reaches (without
    /// it). The reach is counted with the statistics after a scan. It is reachability in the call
    /// graph, never line coverage.
    ///
    /// # Errors
    /// `AUTH-401` if the principal may not read, `MCP-101` for an invalid `symbol`, `filter`,
    /// `visibility` or `language`, `MCP-202` if the symbol does not exist, `MCP-201` and
    /// `MCP-203` for the project, or the code of a failing port.
    pub fn find_tests(&self, principal: &Principal, args: &TestsArgs) -> Result<Value, McpError> {
        access::require(principal, READ_TOOL_PERMISSION)?;
        let window = self.list_window(args.offset, args.limit);
        let asked = query(args, window)?;
        let scope = self.scope(args.project)?;
        let Some(symbol) = args.symbol.as_deref() else {
            let page = self.test_reach().untested(scope.snapshot.id, &asked)?;
            return untested_answer(scope.info.clone(), &page, window);
        };
        self.tests_of_symbol(&scope, symbol, (&asked, window))
    }

    /// The tests that reach one symbol, a page of them.
    fn tests_of_symbol(
        &self,
        scope: &Scope,
        symbol: &str,
        (asked, window): (&UntestedQuery, PageWindow),
    ) -> Result<Value, McpError> {
        let found = self.find_symbol(scope, symbol)?;
        let only_checked = asked.only_checked;
        // The port answers nearest first. The tests that reach the symbol over certain
        // references come before the presumed ones (issue 2158), so the whole list up to a cap
        // is read and put in that order before the page is cut.
        let (total, mut hits) = self.test_reach().tests_for(
            scope.snapshot.id,
            found.symbol.id,
            (only_checked, TESTS_ORDER_MAX),
        )?;
        let reach = hits.iter().map(|nearest| nearest.distance).min().map_or(
            REACH_NOT_REACHED,
            |nearest| {
                reach_label(ReachState::of(
                    Some(nearest),
                    codeskimr_domain::TESTS_DIRECT_MAX_DEPTH,
                ))
            },
        );
        hits.sort_by_key(|hit| !hit.checked);
        // The cap holds the whole list that can be paged; `total` may be larger than it.
        let listed = hits.len();
        let next_offset = window.next_offset(listed);
        let page: Vec<&TestHit> = window.take(&hits).collect();
        to_json(&TestsAnswer {
            snapshot: scope.info.clone(),
            note: TESTS_NOTE,
            symbol: place_of(&found.symbol),
            total,
            reach,
            next_offset,
            notice: (total > window.offset.saturating_add(page.len())
                || window.offset > 0
                || window.clamped)
                .then(|| {
                    truncation_notice(u32::try_from(window.limit).unwrap_or(u32::MAX), Some(total))
                }),
            tests: page.into_iter().map(test).collect(),
        })
    }
}

fn untested_answer(
    snapshot: SnapshotInfo,
    page: &UntestedPage,
    window: PageWindow,
) -> Result<Value, McpError> {
    let next_offset = window.next_offset(page.matching);
    let cut = next_offset.is_some() || window.offset > 0 || window.clamped;
    to_json(&UntestedAnswer {
        snapshot,
        note: TESTS_NOTE,
        not_counted: page.not_counted,
        count_failed: page.count_failed,
        totals: totals(page.totals),
        total: page.matching,
        next_offset,
        notice: cut.then(|| {
            truncation_notice(
                u32::try_from(window.limit).unwrap_or(u32::MAX),
                Some(page.matching),
            )
        }),
        symbols: page.rows.iter().map(row).collect(),
    })
}
