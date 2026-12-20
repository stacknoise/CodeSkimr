//! The output of `codeskimr check`: text for people, JSON for machines.

use codeskimr_application::conventions::{CheckReport, Detail, Finding, Location};
use codeskimr_codes::ErrorCode;
use codeskimr_codes::i18n::{
    CLI_CHECK_BASELINE_WRITTEN, CLI_CHECK_DUPLICATE, CLI_CHECK_FINDING, CLI_CHECK_KNOWN,
    CLI_CHECK_KNOWN_HEADING, CLI_CHECK_LAYER, CLI_CHECK_LAYERS_HINT, CLI_CHECK_LITERALS,
    CLI_CHECK_NOT_CHECKED, CLI_CHECK_NOT_CHECKED_LANGUAGES, CLI_CHECK_SITES, CLI_CHECK_SUMMARY,
    CLI_CHECK_TOO_COMPLEX, CLI_CHECK_TOO_LONG, CLI_CHECK_TOO_MANY_PARAMETERS, CLI_CHECK_UNCHECKED,
    CLI_CHECK_UNMATCHED,
};
use codeskimr_domain::LINE_OFFSET;
use codeskimr_i18n::{FluentArgs, FluentValue, I18nError, Messages};
use serde::Serialize;

use crate::consts::{
    CODE_LIST_SEPARATOR, LANGUAGE_FILES_SEPARATOR, LANGUAGE_LIST_CLOSE, LANGUAGE_LIST_OPEN,
    LINE_BREAK, arg,
};

/// The report as lines: every finding with its numbers, the files that were skipped, the rules
/// that were not checked, and a summary.
///
/// # Errors
/// `I18N-201` if a message is missing.
pub fn check_text(
    messages: &Messages,
    language: &str,
    (report, show_known): (&CheckReport, bool),
) -> Result<String, I18nError> {
    let mut lines = Vec::new();
    lines.extend(finding_lines(
        messages,
        language,
        (&report.findings, report),
    )?);
    if show_known && !report.known.is_empty() {
        lines.push(messages.format(language, CLI_CHECK_KNOWN_HEADING, None)?);
        lines.extend(finding_lines(messages, language, (&report.known, report))?);
    }
    lines.extend(skipped_lines(messages, language, report)?);
    let mut summary = FluentArgs::new();
    summary.set(arg::FILES, FluentValue::from(report.files_checked));
    summary.set(arg::FINDINGS, FluentValue::from(report.findings.len()));
    lines.push(messages.format(language, CLI_CHECK_SUMMARY, Some(&summary))?);
    if !report.known.is_empty() {
        let mut known = FluentArgs::new();
        known.set(arg::COUNT, FluentValue::from(report.known.len()));
        lines.push(messages.format(language, CLI_CHECK_KNOWN, Some(&known))?);
    }
    let codes: Vec<String> = report
        .not_checked
        .iter()
        .map(|code| not_checked_entry(*code, report))
        .collect();
    let mut open = FluentArgs::new();
    open.set(arg::CODES, codes.join(CODE_LIST_SEPARATOR));
    lines.push(messages.format(language, CLI_CHECK_NOT_CHECKED, Some(&open))?);
    if !report.not_checked_languages.is_empty() {
        lines.push(messages.format(language, CLI_CHECK_NOT_CHECKED_LANGUAGES, None)?);
    }
    if report.not_checked.contains(&ErrorCode::LayerViolation) {
        let mut hint = FluentArgs::new();
        hint.set(arg::CODE, ErrorCode::LayerViolation.id());
        lines.push(messages.format(language, CLI_CHECK_LAYERS_HINT, Some(&hint))?);
    }
    Ok(lines.join(LINE_BREAK))
}

/// A rule of `not_checked`, followed by the languages whose pack does not report it and the number
/// of their files that stay unjudged, in brackets (#1852).
fn not_checked_entry(code: ErrorCode, report: &CheckReport) -> String {
    let languages: Vec<String> = report
        .not_checked_languages
        .iter()
        .filter(|row| row.code == code)
        .map(|row| {
            format!(
                "{}{LANGUAGE_FILES_SEPARATOR}{}",
                row.language.as_str(),
                row.files
            )
        })
        .collect();
    if languages.is_empty() {
        return code.id().to_owned();
    }
    format!(
        "{}{LANGUAGE_LIST_OPEN}{}{LANGUAGE_LIST_CLOSE}",
        code.id(),
        languages.join(CODE_LIST_SEPARATOR)
    )
}

/// The lines for the files that were skipped and the paths that matched no file.
fn skipped_lines(
    messages: &Messages,
    language: &str,
    report: &CheckReport,
) -> Result<Vec<String>, I18nError> {
    let mut lines = Vec::new();
    for skipped in &report.unchecked {
        let mut args = FluentArgs::new();
        args.set(arg::PATH, skipped.path.to_string());
        args.set(arg::CODE, skipped.code.id());
        args.set(arg::MESSAGE, say(messages, language, skipped.code)?);
        lines.push(messages.format(language, CLI_CHECK_UNCHECKED, Some(&args))?);
    }
    for path in &report.unmatched {
        let mut args = FluentArgs::new();
        args.set(arg::PATH, path.clone());
        lines.push(messages.format(language, CLI_CHECK_UNMATCHED, Some(&args))?);
    }
    Ok(lines)
}

/// The lines of `findings`: where, what and the lines of the places.
fn finding_lines(
    messages: &Messages,
    language: &str,
    (findings, report): (&[Finding], &CheckReport),
) -> Result<Vec<String>, I18nError> {
    let mut lines = Vec::new();
    for finding in findings {
        lines.push(finding_line(messages, language, (finding, report))?);
        lines.push(detail_line(messages, language, finding)?);
        lines.extend(sites_line(messages, language, finding)?);
    }
    Ok(lines)
}

/// The line that says how many findings `codeskimr check --update-baseline` wrote.
///
/// # Errors
/// `I18N-201` if the message is missing.
pub fn baseline_written_text(
    messages: &Messages,
    language: &str,
    count: usize,
) -> Result<String, I18nError> {
    let mut args = FluentArgs::new();
    args.set(arg::COUNT, FluentValue::from(count));
    messages.format(language, CLI_CHECK_BASELINE_WRITTEN, Some(&args))
}

fn say(messages: &Messages, language: &str, code: ErrorCode) -> Result<String, I18nError> {
    messages.format(language, code.message_key(), None)
}

fn one_based(location: &Location) -> u32 {
    location.span.start().line.saturating_add(LINE_OFFSET)
}

fn finding_line(
    messages: &Messages,
    language: &str,
    (finding, report): (&Finding, &CheckReport),
) -> Result<String, I18nError> {
    let mut args = FluentArgs::new();
    args.set(arg::SEVERITY, report.severities.of(finding.code).label());
    args.set(arg::PATH, finding.location.path.to_string());
    args.set(arg::LINE, FluentValue::from(one_based(&finding.location)));
    args.set(arg::CODE, finding.code.id());
    args.set(arg::MESSAGE, say(messages, language, finding.code)?);
    messages.format(language, CLI_CHECK_FINDING, Some(&args))
}

fn layer_line(
    messages: &Messages,
    language: &str,
    (from_layer, to_layer, count): (&str, &str, u32),
    mut args: FluentArgs<'_>,
) -> Result<String, I18nError> {
    args.set(arg::FROM_LAYER, from_layer.to_owned());
    args.set(arg::TO_LAYER, to_layer.to_owned());
    args.set(arg::COUNT, FluentValue::from(count));
    messages.format(language, CLI_CHECK_LAYER, Some(&args))
}

/// The line that names where the single literals or references of a finding are, if it knows.
fn sites_line(
    messages: &Messages,
    language: &str,
    finding: &Finding,
) -> Result<Option<String>, I18nError> {
    let measure = finding.detail.measure();
    if measure.sites.is_empty() {
        return Ok(None);
    }
    let mut args = FluentArgs::new();
    args.set(arg::LINES, joined_lines(&measure.site_lines()));
    messages
        .format(language, CLI_CHECK_SITES, Some(&args))
        .map(Some)
}

/// Lines as given, separated by the list separator.
fn joined_lines(sites: &[u32]) -> String {
    let lines: Vec<String> = sites.iter().map(ToString::to_string).collect();
    lines.join(CODE_LIST_SEPARATOR)
}

fn detail_line(
    messages: &Messages,
    language: &str,
    finding: &Finding,
) -> Result<String, I18nError> {
    let mut args = FluentArgs::new();
    args.set(arg::NAME, finding.location.symbol.to_string());
    match &finding.detail {
        Detail::TooLong { lines, limit } => {
            args.set(arg::LINES, FluentValue::from(*lines));
            args.set(arg::LIMIT, FluentValue::from(*limit));
            messages.format(language, CLI_CHECK_TOO_LONG, Some(&args))
        }
        Detail::Over { value, limit } => {
            args.set(arg::VALUE, FluentValue::from(*value));
            args.set(arg::LIMIT, FluentValue::from(*limit));
            let key = if finding.code == ErrorCode::TooManyParameters {
                CLI_CHECK_TOO_MANY_PARAMETERS
            } else {
                CLI_CHECK_TOO_COMPLEX
            };
            messages.format(language, key, Some(&args))
        }
        Detail::Literals { count, .. } => {
            args.set(arg::COUNT, FluentValue::from(*count));
            messages.format(language, CLI_CHECK_LITERALS, Some(&args))
        }
        Detail::Layering {
            from_layer,
            to_layer,
            count,
            ..
        } => layer_line(messages, language, (from_layer, to_layer, *count), args),
        Detail::Duplicate {
            of,
            similarity_percent,
        } => {
            args.set(arg::ORIGINAL, of.symbol.to_string());
            args.set(arg::PATH, of.path.to_string());
            args.set(arg::LINE, FluentValue::from(one_based(of)));
            args.set(arg::PERCENT, FluentValue::from(*similarity_percent));
            messages.format(language, CLI_CHECK_DUPLICATE, Some(&args))
        }
    }
}

#[derive(Serialize)]
struct JsonPlace {
    path: String,
    line: u32,
    symbol: String,
}

#[derive(Serialize)]
struct JsonFinding {
    code: &'static str,
    severity: &'static str,
    #[serde(flatten)]
    at: JsonPlace,
    #[serde(skip_serializing_if = "Option::is_none")]
    lines: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    value: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    limit: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    literals: Option<u32>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    site_lines: Vec<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    from_layer: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    to_layer: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    uses: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    duplicate_of: Option<JsonPlace>,
    #[serde(skip_serializing_if = "Option::is_none")]
    similarity_percent: Option<u32>,
}

#[derive(Serialize)]
struct JsonUnchecked {
    path: String,
    code: &'static str,
}

#[derive(Serialize)]
struct JsonReport<'a> {
    files_checked: u32,
    findings: Vec<JsonFinding>,
    known: usize,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    known_findings: Vec<JsonFinding>,
    unchecked: Vec<JsonUnchecked>,
    unmatched: &'a [String],
    not_checked: Vec<&'static str>,
    not_checked_languages: Vec<JsonUncheckedLanguage>,
}

#[derive(Serialize)]
struct JsonUncheckedLanguage {
    code: &'static str,
    language: String,
    files: u32,
}

fn place(location: &Location) -> JsonPlace {
    JsonPlace {
        path: location.path.to_string(),
        line: one_based(location),
        symbol: location.symbol.to_string(),
    }
}

fn json_finding(finding: &Finding, report: &CheckReport) -> JsonFinding {
    let measure = finding.detail.measure();
    JsonFinding {
        code: finding.code.id(),
        severity: report.severities.of(finding.code).label(),
        at: place(&finding.location),
        lines: measure.lines,
        value: measure.value,
        limit: measure.limit,
        literals: measure.literals,
        site_lines: measure.site_lines(),
        from_layer: measure.layering.map(|(from, _, _)| from.to_owned()),
        to_layer: measure.layering.map(|(_, to, _)| to.to_owned()),
        uses: measure.layering.map(|(_, _, uses)| uses),
        duplicate_of: measure.duplicate_of.map(place),
        similarity_percent: measure.similarity_percent,
    }
}

/// The report as one line of JSON. Lines are one-based.
///
/// # Errors
/// The serializer's error; plain numbers and text never fail.
pub fn check_json(report: &CheckReport, show_known: bool) -> Result<String, serde_json::Error> {
    serde_json::to_string(&JsonReport {
        files_checked: report.files_checked,
        findings: report
            .findings
            .iter()
            .map(|finding| json_finding(finding, report))
            .collect(),
        known: report.known.len(),
        known_findings: if show_known {
            report
                .known
                .iter()
                .map(|finding| json_finding(finding, report))
                .collect()
        } else {
            Vec::new()
        },
        unchecked: report
            .unchecked
            .iter()
            .map(|skipped| JsonUnchecked {
                path: skipped.path.to_string(),
                code: skipped.code.id(),
            })
            .collect(),
        unmatched: &report.unmatched,
        not_checked: report.not_checked.iter().map(|code| code.id()).collect(),
        not_checked_languages: report
            .not_checked_languages
            .iter()
            .map(|row| JsonUncheckedLanguage {
                code: row.code.id(),
                language: row.language.as_str().to_owned(),
                files: row.files,
            })
            .collect(),
    })
}
