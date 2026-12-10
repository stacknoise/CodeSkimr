//! The commands of the view "Tests and code" (ADR 0218): which code no test reaches, and which
//! tests reach one symbol. It is reachability in the call graph, never line coverage.

use std::sync::Arc;

use codeskimr_application::access;
use codeskimr_application::error::CodedError;
use codeskimr_application::ports::{
    CodeIndex, ProjectRepository, ReachColumn, ReachFilter, ReachSort, TestHit, UntestedPage,
    UntestedQuery, UntestedRow,
};
use codeskimr_application::registry::{Command, Request};
use codeskimr_application::test_reach::TestReach;
use codeskimr_domain::{
    LanguageId, Permission, ProjectId, ReachState, Snapshot, SymbolId, Visibility,
};
use serde::{Deserialize, Serialize};

use super::consts::{
    REACH_DIRECT, REACH_INDIRECT, REACH_NOT_REACHED, TESTS_FOR_SYMBOL,
    TESTS_FOR_SYMBOL_DESCRIPTION, TESTS_FOR_SYMBOL_TITLE, TESTS_LIMIT, TESTS_LIMIT_MAX,
    TESTS_UNTESTED, TESTS_UNTESTED_DESCRIPTION, TESTS_UNTESTED_TITLE,
};
use super::scans::diff_descriptor;

/// What the commands read.
pub struct TestReachPorts {
    pub(super) projects: Arc<dyn ProjectRepository>,
    pub(super) index: Arc<dyn CodeIndex>,
    pub(super) reach: Arc<TestReach>,
}

impl TestReachPorts {
    /// The newest snapshot of a project the caller may read; `None` before the first scan.
    fn newest(
        &self,
        principal: codeskimr_domain::Principal,
        project: u64,
    ) -> Result<Option<Snapshot>, CodedError> {
        access::require(&principal, Permission::Read)?;
        let id = ProjectId::new(project);
        self.projects.project(id)?;
        self.index.latest_snapshot(id)
    }
}

fn limit_of(limit: Option<u32>) -> usize {
    usize::try_from(limit.unwrap_or(TESTS_LIMIT).clamp(1, TESTS_LIMIT_MAX)).unwrap_or(usize::MAX)
}

/// The input of `tests.untested`.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct UntestedInput {
    /// Id of the project.
    pub project: u64,
    /// `needs_test` (the default), `not_reached`, `indirect` or `all`.
    #[serde(default)]
    pub filter: Option<String>,
    /// Only symbols with this visibility.
    #[serde(default)]
    pub visibility: Option<String>,
    /// Only symbols of this language.
    #[serde(default)]
    pub language: Option<String>,
    /// Count only ways of certain references.
    #[serde(default)]
    pub only_checked: bool,
    /// The sort before the cut: `{ "column": "name", "descending": false }` (`name`, `path`,
    /// `visibility`, `usages` or `state`); the most used first if left out.
    #[serde(default)]
    pub sort: Option<SortInput>,
    /// Rows to skip.
    #[serde(default)]
    pub offset: Option<u32>,
    /// Most rows; the default if left out, never more than the maximum.
    #[serde(default)]
    pub limit: Option<u32>,
}

/// How the list is sorted.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct SortInput {
    /// The column, as a word.
    pub column: String,
    /// Largest value (or last text) first.
    #[serde(default)]
    pub descending: bool,
}

/// A symbol of the list.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct UntestedRowOut {
    /// Id of the symbol.
    pub id: u64,
    /// Its simple name.
    pub name: String,
    /// Its qualified name.
    pub qualified_name: String,
    /// Its kind.
    pub kind: &'static str,
    /// The file that declares it.
    pub path: String,
    /// Its language.
    pub language: String,
    /// Its visibility.
    pub visibility: Option<&'static str>,
    /// Usages from production code.
    pub usages: u32,
    /// `direct`, `indirect` or `not_reached`.
    pub reach: &'static str,
    /// Steps from the nearest test.
    pub distance: Option<u32>,
    /// Whether every reference on the way is certain.
    pub checked: bool,
}

/// The sums over the callables of production code.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize)]
pub struct TotalsOut {
    /// All callables.
    pub symbols: u32,
    /// Reached in at most the direct steps.
    pub direct: u32,
    /// Reached only over more steps.
    pub indirect: u32,
    /// Not reached.
    pub not_reached: u32,
    /// Of those, the public ones.
    pub not_reached_public: u32,
    /// The tests.
    pub tests: u32,
}

/// The output of `tests.untested`.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
pub struct UntestedOut {
    /// Id of the snapshot; `None` before the first scan.
    pub snapshot: Option<u64>,
    /// True when the project is too large for the count of the reach: every symbol shows as not
    /// reached then.
    pub not_counted: bool,
    /// The sums.
    pub totals: TotalsOut,
    /// How many symbols the filters match.
    pub matching: usize,
    /// The rows of the page.
    pub rows: Vec<UntestedRowOut>,
}

const fn reach_label(state: ReachState) -> &'static str {
    match state {
        ReachState::Direct => REACH_DIRECT,
        ReachState::Indirect => REACH_INDIRECT,
        ReachState::NotReached => REACH_NOT_REACHED,
    }
}

fn row_out(row: &UntestedRow) -> UntestedRowOut {
    let fact = &row.facts;
    UntestedRowOut {
        usages: fact.usage.total,
        visibility: fact.visibility.map(Visibility::label),
        language: fact.language.to_string(),
        path: fact.path.as_str().to_owned(),
        kind: fact.kind.label(),
        qualified_name: fact.qualified_name.as_str().to_owned(),
        name: fact.name.to_string(),
        id: fact.id.get(),
        reach: reach_label(row.state),
        distance: row.distance,
        checked: row.checked,
    }
}

fn page_out(snapshot: &Snapshot, page: &UntestedPage) -> UntestedOut {
    let sums = page.totals;
    UntestedOut {
        snapshot: Some(snapshot.id.get()),
        not_counted: page.not_counted,
        totals: TotalsOut {
            symbols: sums.symbols,
            direct: sums.direct,
            indirect: sums.indirect,
            not_reached: sums.not_reached,
            not_reached_public: sums.not_reached_public,
            tests: sums.tests,
        },
        matching: page.matching,
        rows: page.rows.iter().map(row_out).collect(),
    }
}

/// The question a list input asks; an unknown word is the request-invalid code.
fn untested_query(input: &UntestedInput) -> Result<UntestedQuery, CodedError> {
    let invalid = || CodedError::new(codeskimr_codes::ErrorCode::RequestInvalid);
    let filter = input
        .filter
        .as_deref()
        .map_or(Ok(ReachFilter::NeedsTest), str::parse)
        .map_err(|()| invalid())?;
    let visibility = input
        .visibility
        .as_deref()
        .map(str::parse::<Visibility>)
        .transpose()
        .map_err(|_| invalid())?;
    let language = input
        .language
        .as_deref()
        .map(LanguageId::new)
        .transpose()
        .map_err(|_| invalid())?;
    let sort = input
        .sort
        .as_ref()
        .map(|sort| {
            let column = sort.column.parse::<ReachColumn>().map_err(|()| invalid())?;
            Ok::<_, CodedError>(ReachSort {
                column,
                descending: sort.descending,
            })
        })
        .transpose()?;
    Ok(UntestedQuery {
        filter,
        visibility,
        language,
        only_checked: input.only_checked,
        sort,
        offset: usize::try_from(input.offset.unwrap_or_default()).unwrap_or(usize::MAX),
        limit: limit_of(input.limit),
    })
}

/// Lists the code that no test reaches, or only indirectly.
pub struct TestsUntested {
    pub(super) ports: Arc<TestReachPorts>,
}

impl Command for TestsUntested {
    type Input = UntestedInput;
    type Output = UntestedOut;

    const DESCRIPTOR: codeskimr_application::registry::CommandDescriptor = diff_descriptor(
        TESTS_UNTESTED,
        TESTS_UNTESTED_TITLE,
        TESTS_UNTESTED_DESCRIPTION,
    );

    fn execute(&self, request: Request<'_, Self>) -> Result<UntestedOut, CodedError> {
        let query = untested_query(&request.input)?;
        let Some(snapshot) = self
            .ports
            .newest(*request.principal, request.input.project)?
        else {
            return Ok(UntestedOut::default());
        };
        let page = self.ports.reach.untested(snapshot.id, &query)?;
        Ok(page_out(&snapshot, &page))
    }
}

/// The input of `tests.for_symbol`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
pub struct ForSymbolInput {
    /// Id of the project.
    pub project: u64,
    /// Id of the symbol.
    pub symbol: u64,
    /// Count only ways of certain references.
    #[serde(default)]
    pub only_checked: bool,
    /// Most tests; the default if left out, never more than the maximum.
    #[serde(default)]
    pub limit: Option<u32>,
}

/// A test that reaches the symbol.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct TestOut {
    /// Id of the test.
    pub id: u64,
    /// Its qualified name.
    pub qualified_name: String,
    /// The file that declares it.
    pub path: String,
    /// Steps from the test to the symbol.
    pub distance: u32,
    /// Whether every reference on the way is certain.
    pub checked: bool,
    /// The symbol the test uses first on that way.
    pub first_step: Option<String>,
}

/// The output of `tests.for_symbol`.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
pub struct ForSymbolOut {
    /// How many tests reach the symbol.
    pub total: usize,
    /// `direct`, `indirect` or `not_reached`.
    pub reach: &'static str,
    /// The nearest tests.
    pub tests: Vec<TestOut>,
}

fn test_out(hit: &TestHit) -> TestOut {
    TestOut {
        first_step: hit.first_step.as_ref().map(|name| name.as_str().to_owned()),
        checked: hit.checked,
        distance: hit.distance,
        path: hit.path.as_str().to_owned(),
        qualified_name: hit.qualified_name.as_str().to_owned(),
        id: hit.id.get(),
    }
}

/// Lists the tests that reach one symbol.
pub struct TestsForSymbol {
    pub(super) ports: Arc<TestReachPorts>,
}

impl Command for TestsForSymbol {
    type Input = ForSymbolInput;
    type Output = ForSymbolOut;

    const DESCRIPTOR: codeskimr_application::registry::CommandDescriptor = diff_descriptor(
        TESTS_FOR_SYMBOL,
        TESTS_FOR_SYMBOL_TITLE,
        TESTS_FOR_SYMBOL_DESCRIPTION,
    );

    fn execute(&self, request: Request<'_, Self>) -> Result<ForSymbolOut, CodedError> {
        let input = request.input;
        let Some(snapshot) = self.ports.newest(*request.principal, input.project)? else {
            return Ok(ForSymbolOut {
                reach: reach_label(ReachState::NotReached),
                ..ForSymbolOut::default()
            });
        };
        let (total, hits) = self.ports.reach.tests_for(
            snapshot.id,
            SymbolId::new(input.symbol),
            (input.only_checked, limit_of(input.limit)),
        )?;
        let reach = reach_label(ReachState::of(
            hits.first().map(|nearest| nearest.distance),
            codeskimr_domain::TESTS_DIRECT_MAX_DEPTH,
        ));
        Ok(ForSymbolOut {
            total,
            reach,
            tests: hits.iter().map(test_out).collect(),
        })
    }
}
