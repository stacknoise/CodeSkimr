//! `check_conventions`.

use codeskimr_application::conventions::{
    CheckReport, CheckRequest, Finding, Location, RuleSeverities, StoredProject, Unchecked,
};
use codeskimr_codes::ErrorCode;
use codeskimr_domain::Principal;
use serde::Serialize;
use serde_json::Value;
use std::collections::BTreeMap;

use super::{PageWindow, Tools, to_json, truncation_notice};
use crate::args::ConventionsArgs;
use crate::consts::LINE_OFFSET;
use crate::error::{CodeReport, McpError};
use codeskimr_application::error::CodedError;

#[derive(Serialize)]
struct Place {
    path: String,
    symbol: String,
    line: u32,
    end_line: u32,
}

fn place(location: &Location) -> Place {
    Place {
        path: location.path.as_str().to_owned(),
        symbol: location.symbol.as_str().to_owned(),
        line: location.span.start().line + LINE_OFFSET,
        end_line: location.span.end().line + LINE_OFFSET,
    }
}

/// `CHK-103`: the layer of the symbol, the layer it must not use and the number of references
/// into it.
#[derive(Serialize)]
struct LayerUse {
    from_layer: String,
    to_layer: String,
    uses: u32,
}

fn layer_use((from, to, uses): (&str, &str, u32)) -> LayerUse {
    LayerUse {
        from_layer: from.to_owned(),
        to_layer: to.to_owned(),
        uses,
    }
}

#[derive(Serialize)]
struct Violation {
    code: &'static str,
    /// `error`, `warning` or `info`, as the configuration sets it for the rule (ADR 0161).
    severity: &'static str,
    description: &'static str,
    #[serde(flatten)]
    at: Place,
    /// `CHK-104`: code lines of the function.
    lines: Option<u32>,
    /// `CHK-104`: the most that is allowed.
    max_lines: Option<u32>,
    /// `CHK-105` and `CHK-106`: the cognitive complexity or the number of parameters.
    value: Option<u32>,
    /// `CHK-105` and `CHK-106`: the most that is allowed.
    max_value: Option<u32>,
    /// `CHK-101`: how many literals outside the exceptions the function contains.
    literals: Option<u32>,
    /// `CHK-101` and `CHK-103`: the one-based lines of the single literals or references.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    site_lines: Vec<u32>,
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    known: bool,
    #[serde(flatten)]
    layering: Option<LayerUse>,
    /// `CHK-102`: the earlier function this one copies.
    duplicate_of: Option<Place>,
    /// `CHK-102`: how similar the two are, in whole percent.
    similarity_percent: Option<u32>,
}

// codeskimr: allow CHK-102 maps a finding of the check into the violation of the answer
fn violation(finding: &Finding, known: bool, severities: &RuleSeverities) -> Violation {
    let measure = finding.detail.measure();
    Violation {
        code: finding.code.id(),
        severity: severities.of(finding.code).label(),
        description: finding.code.description(),
        at: place(&finding.location),
        lines: measure.lines,
        max_lines: measure.lines.and(measure.limit),
        value: measure.value,
        max_value: measure.value.and(measure.limit),
        literals: measure.literals,
        site_lines: measure.site_lines(),
        known,
        layering: measure.layering.map(layer_use),
        duplicate_of: measure.duplicate_of.map(place),
        similarity_percent: measure.similarity_percent,
    }
}

#[derive(Serialize)]
struct Skipped {
    path: String,
    code: &'static str,
}

fn skipped(file: &Unchecked) -> Skipped {
    Skipped {
        path: file.path.as_str().to_owned(),
        code: file.code.id(),
    }
}

#[derive(Serialize)]
struct Answer {
    files_checked: u32,
    /// Number of findings, also those that are not listed.
    total: usize,
    /// Findings per rule, for all findings of the check and not only the listed ones.
    by_rule: Vec<RuleCount>,
    /// The new findings per severity word (only the words that occur), for all of them and not
    /// only the listed ones; the known findings of the baseline are not counted.
    by_severity: BTreeMap<&'static str, usize>,
    /// How many findings the baseline of the project knows (ADR 0142); they are not in `total`
    /// unless `include_known` was given.
    known: usize,
    /// How many entries the baseline file lists; the entries that no finding matches any more are
    /// the difference to `known`.
    baseline_entries: usize,
    /// The `offset` of the next page; nothing if the last finding is listed.
    next_offset: Option<usize>,
    findings: Vec<Violation>,
    /// Selected files that could not be analysed.
    unchecked: Vec<Skipped>,
    /// Requested paths that selected no file; the path may be a typo, so the check is not done.
    unmatched: Vec<String>,
    /// Rules this version does not check; a clean answer says nothing about them.
    not_checked: Vec<&'static str>,
    /// For the rules of `not_checked` that a language pack does not report: the language and how
    /// many checked files of it stay unjudged (#1852).
    not_checked_languages: Vec<UncheckedLanguageRow>,
    notice: Option<CodeReport>,
}

#[derive(Serialize)]
struct UncheckedLanguageRow {
    code: &'static str,
    language: String,
    files: u32,
}

#[derive(Serialize)]
struct RuleCount {
    code: &'static str,
    count: usize,
}

/// How many findings every rule has, the rules in the order of their codes.
fn by_rule(findings: &[Finding]) -> Vec<RuleCount> {
    let mut counts: BTreeMap<&'static str, usize> = BTreeMap::new();
    for finding in findings {
        *counts.entry(finding.code.id()).or_default() += 1;
    }
    counts
        .into_iter()
        .map(|(code, count)| RuleCount { code, count })
        .collect()
}

/// How many findings have each severity word, as the configuration sets it for their rules.
fn by_severity(report: &CheckReport) -> BTreeMap<&'static str, usize> {
    let mut counts = BTreeMap::new();
    for finding in &report.findings {
        *counts
            .entry(report.severities.of(finding.code).label())
            .or_default() += 1;
    }
    counts
}

fn answer(report: CheckReport, window: PageWindow, include_known: bool) -> Answer {
    let known = report.known.len();
    let known_rows = report.known.iter().filter(|_| include_known);
    let rows: Vec<(&Finding, bool)> = report
        .findings
        .iter()
        .map(|finding| (finding, false))
        .chain(known_rows.map(|finding| (finding, true)))
        .collect();
    let total = rows.len();
    let limit = u32::try_from(window.limit).unwrap_or(u32::MAX);
    Answer {
        files_checked: report.files_checked,
        total,
        by_rule: by_rule(&report.findings),
        by_severity: by_severity(&report),
        known,
        baseline_entries: report.baseline_entries,
        next_offset: window.next_offset(total),
        findings: window
            .take(&rows)
            .map(|(finding, is_known)| violation(finding, *is_known, &report.severities))
            .collect(),
        unchecked: report.unchecked.iter().map(skipped).collect(),
        unmatched: report.unmatched,
        not_checked: report.not_checked.iter().map(|code| code.id()).collect(),
        not_checked_languages: report
            .not_checked_languages
            .iter()
            .map(|row| UncheckedLanguageRow {
                code: row.code.id(),
                language: row.language.as_str().to_owned(),
                files: row.files,
            })
            .collect(),
        notice: (window.clamped || window.next_offset(total).is_some())
            .then(|| truncation_notice(limit, Some(total))),
    }
}

/// The answer of `check_conventions` for a finished check, holding the list to `limit` findings
/// (`total` and the notice say when more were found). The command of the UI that runs the same
/// check shows its answer in this form; `include_known` lists the known findings of the baseline
/// after the new ones, each marked `known` (ADR 0142).
///
/// # Errors
/// The internal error code if the answer cannot be written as JSON.
pub fn conventions_answer(
    report: CheckReport,
    limit: u32,
    include_known: bool,
) -> Result<Value, McpError> {
    to_json(&answer(
        report,
        PageWindow {
            offset: 0,
            limit: usize::try_from(limit).unwrap_or(usize::MAX),
            clamped: false,
        },
        include_known,
    ))
}

impl Tools {
    /// Checks the files of a project against the code rules of blueprint section 3. The files are
    /// read afresh, so the answer shows the code as it is now and not as the last scan saw it.
    ///
    /// # Errors
    /// `AUTH-401` if the principal may not read source, `PRJ-101` if the code of the project is
    /// not on this machine, `MCP-201` for the project, or the code of a failing file discovery.
    pub fn check_conventions(
        &self,
        principal: &Principal,
        args: &ConventionsArgs,
    ) -> Result<Value, McpError> {
        let (project, window) =
            self.paged_project(*principal, (args.project, args.offset, args.limit))?;
        let paths = args.paths.clone().unwrap_or_default();
        // Without a snapshot the check compares the selected files with each other only.
        let snapshot = self.index().latest_snapshot(project.id)?;
        let place = self
            .roots()
            .root_of(&project)
            .ok_or_else(|| McpError::Port(CodedError::new(ErrorCode::ProjectSourceInvalid)))?;
        let report = self.checker().check(&CheckRequest {
            principal,
            root: &place.code,
            baseline_root: Some(&place.files),
            paths: &paths,
            stored: snapshot.map(|snapshot| StoredProject {
                index: self.similarity(),
                references: self.references(),
                layers: &project.layers,
                snapshot: snapshot.id,
            }),
            cancel: None,
        })?;
        to_json(&answer(report, window, args.include_known.unwrap_or(false)))
    }
}
