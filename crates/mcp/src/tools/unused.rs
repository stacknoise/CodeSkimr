//! `find_unused`.

use codeskimr_application::access;
use codeskimr_application::config::UnusedIgnore;
use codeskimr_application::unused::{Finding, Findings};
use codeskimr_domain::{
    Assessment, KindGroup, LanguageId, Principal, Ranking, RankingQuery, UnusedReason, UsageOrder,
};
use serde::Serialize;
use serde_json::Value;

use super::reliability::Reliability;
use super::{SnapshotInfo, Tools, optional_label, to_json, truncation_notice};
use crate::args::UnusedArgs;
use crate::consts::{ARG_ASSESSMENT, ARG_KIND, ARG_LANGUAGE, ARG_REASON, READ_TOOL_PERMISSION};
use crate::error::{CodeReport, McpError};

#[derive(Serialize)]
struct Row {
    id: u64,
    name: String,
    qualified_name: String,
    kind: &'static str,
    path: String,
    language: String,
    /// `likely`, `public` or `approximate`: how much "no usage found" says.
    assessment: &'static str,
    /// `private`, `internal`, `public` or `approximate`: why the symbol counts as unused.
    reason: &'static str,
    test: bool,
}

#[derive(Serialize)]
struct Rule {
    paths: Vec<String>,
    symbols: Vec<String>,
    reason: String,
}

#[derive(Serialize)]
struct LeftOut {
    #[serde(flatten)]
    row: Row,
    /// The entry of `[[unused.ignore]]` in the project file that takes the symbol out.
    rule: Rule,
}

#[derive(Serialize)]
struct Counts {
    likely: usize,
    public: usize,
    approximate: usize,
    /// Test code without usages that was left out; zero if `include_tests` was set.
    tests_hidden: usize,
    /// Symbols the exception list of the project takes out.
    left_out: usize,
}

#[derive(Serialize)]
struct Answer {
    snapshot: SnapshotInfo,
    /// How many symbols without a usage the question holds, before the limit cut the list.
    total: usize,
    counts: Counts,
    /// The `offset` of the next page of `unused`; nothing if the last symbol is listed.
    next_offset: Option<usize>,
    unused: Vec<Row>,
    left_out: Vec<LeftOut>,
    notice: Option<CodeReport>,
    /// How far the answer can be trusted (ADR 0233).
    reliability: Reliability,
}

fn row(finding: &Finding) -> Row {
    Row {
        id: finding.id.get(),
        name: finding.name.clone(),
        qualified_name: finding.qualified_name.clone(),
        kind: finding.kind.label(),
        path: finding.path.clone(),
        language: finding.language.clone(),
        assessment: finding.assessment.label(),
        reason: finding.reason.label(),
        test: finding.test,
    }
}

fn rule(entry: &UnusedIgnore) -> Rule {
    Rule {
        paths: entry.paths.clone(),
        symbols: entry.symbols.clone(),
        reason: entry.reason.clone(),
    }
}

/// What the list is cut to; a symbol must match every filter that is set.
#[derive(Clone, Copy)]
struct Wanted {
    assessment: Option<Assessment>,
    reason: Option<UnusedReason>,
}

impl Wanted {
    fn matches(self, finding: &Finding) -> bool {
        self.assessment
            .is_none_or(|assessment| finding.assessment == assessment)
            && self.reason.is_none_or(|reason| finding.reason == reason)
    }
}

/// What the arguments ask: the ranking and the filters the list is cut to.
fn question(args: &UnusedArgs) -> Result<(RankingQuery, Wanted), McpError> {
    let kinds = optional_label::<KindGroup>(args.kind.as_deref(), ARG_KIND)?;
    let wanted = Wanted {
        assessment: optional_label::<Assessment>(args.assessment.as_deref(), ARG_ASSESSMENT)?,
        reason: optional_label::<UnusedReason>(args.reason.as_deref(), ARG_REASON)?,
    };
    let language = args
        .language
        .as_deref()
        .map(LanguageId::new)
        .transpose()
        .map_err(|_| McpError::ArgumentsInvalid(ARG_LANGUAGE.to_owned()))?;
    let query = RankingQuery {
        ranking: Ranking::Unused,
        kinds: kinds.unwrap_or(KindGroup::All),
        language,
        include_tests: args.include_tests.unwrap_or(false),
        order: UsageOrder::Certain,
    };
    Ok((query, wanted))
}

fn counts(found: &Findings) -> Counts {
    let count = |assessment: Assessment| {
        found
            .kept
            .iter()
            .filter(|finding| finding.assessment == assessment)
            .count()
    };
    Counts {
        likely: count(Assessment::Likely),
        public: count(Assessment::Public),
        approximate: count(Assessment::Approximate),
        tests_hidden: found.tests_hidden,
        left_out: found.left_out.len(),
    }
}

/// The first `limit` symbols that the exception list took out, each with its entry.
fn left_out_rows(found: &Findings, limit: usize) -> Vec<LeftOut> {
    found
        .left_out
        .iter()
        .take(limit)
        .map(|(finding, entry)| LeftOut {
            row: row(finding),
            rule: rule(entry),
        })
        .collect()
}

impl Tools {
    /// Lists the symbols for which no usage was found, with the reason, so that an agent does not
    /// build on code nobody calls. A symbol that the exception list of the project takes out is
    /// listed apart with its entry. "No usage found" is never "dead": the assessment says how
    /// much it means.
    ///
    /// # Errors
    /// `AUTH-401` if the principal may not read, `MCP-101` for an unknown `kind`, `language`,
    /// `assessment` or `reason`, `MCP-201` and `MCP-203` for the project, `CFG-101` / `CFG-102` if the
    /// exception list of the project file is invalid, or the code of a failing port.
    pub fn find_unused(&self, principal: &Principal, args: &UnusedArgs) -> Result<Value, McpError> {
        access::require(principal, READ_TOOL_PERMISSION)?;
        let (query, wanted) = question(args)?;
        let scope = self.scope(args.project)?;
        let window = self.list_window(args.offset, args.limit);
        let found = self
            .unused_symbols()
            .unused(&scope.project, scope.snapshot.id, &query)?;
        let rows: Vec<&Finding> = found
            .kept
            .iter()
            .filter(|finding| wanted.matches(finding))
            .collect();
        let cut = window.next_offset(rows.len()).is_some()
            || window.offset > 0
            || found.left_out.len() > window.limit
            || window.clamped;
        let reliability = self.reliability(scope.project.id, (false, None))?;
        to_json(&Answer {
            snapshot: scope.info.clone(),
            total: rows.len(),
            counts: counts(&found),
            next_offset: window.next_offset(rows.len()),
            unused: window.take(&rows).map(|finding| row(finding)).collect(),
            left_out: left_out_rows(&found, window.limit),
            notice: cut.then(|| {
                truncation_notice(
                    u32::try_from(window.limit).unwrap_or(u32::MAX),
                    Some(rows.len()),
                )
            }),
            reliability,
        })
    }
}
