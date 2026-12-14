//! The Markdown and the SARIF of `codeskimr check` and of the screen Conventions (ADR 0159).
//!
//! One builder serves both: the console prints what these functions return, and the buttons of
//! the screen ask the server for the same text.

use codeskimr_application::conventions::{CheckReport, Finding, Location, Measure};
use codeskimr_codes::i18n::{
    CONVENTIONS_MARKDOWN_HEAD, CONVENTIONS_MARKDOWN_LINES, CONVENTIONS_MARKDOWN_NONE,
    CONVENTIONS_MARKDOWN_SEVERITY, CONVENTIONS_MEASURE_COMPLEXITY, CONVENTIONS_MEASURE_DUPLICATE,
    CONVENTIONS_MEASURE_LINES, CONVENTIONS_MEASURE_LITERALS, CONVENTIONS_MEASURE_PARAMETERS,
};
use codeskimr_codes::{ErrorCode, Severity};
use codeskimr_domain::LINE_OFFSET;
use codeskimr_i18n::{FluentArgs, FluentValue, I18nError, Messages};
use std::collections::BTreeMap;

use serde::Serialize;

use crate::consts::{
    CODE_LIST_SEPARATOR, HEX_RADIX, LINE_BREAK, MARKDOWN_BULLET, MARKDOWN_CODE, MARKDOWN_JOIN,
    NAME_SEPARATORS, NIBBLE_BITS, NIBBLE_MASK, PLACE_SEPARATOR, SARIF_EXTERNAL, SARIF_LEVEL_ERROR,
    SARIF_LEVEL_NOTE, SARIF_LEVEL_WARNING, SARIF_MESSAGE_SEPARATOR, SARIF_SCHEMA, SARIF_SCHEMA_KEY,
    SARIF_SRCROOT, SARIF_TOOL, SARIF_VERSION, URI_ESCAPE, URI_KEPT, arg,
};

/// The report as Markdown for an issue or a comment: a head line and one line per new finding.
///
/// # Errors
/// `I18N-201` if a message is missing.
pub fn check_markdown(
    messages: &Messages,
    language: &str,
    (report, project): (&CheckReport, &str),
) -> Result<String, I18nError> {
    let mut head = FluentArgs::new();
    head.set(arg::PROJECT, project.to_owned());
    head.set(arg::FINDINGS, FluentValue::from(report.findings.len()));
    head.set(arg::FILES, FluentValue::from(report.files_checked));
    let mut lines = vec![messages.format(language, CONVENTIONS_MARKDOWN_HEAD, Some(&head))?];
    if report.findings.is_empty() {
        lines.push(messages.format(language, CONVENTIONS_MARKDOWN_NONE, None)?);
    }
    let mut ordered: Vec<&Finding> = report.findings.iter().collect();
    ordered.sort_by_key(|finding| report.severities.of(finding.code));
    for finding in ordered {
        lines.push(bullet(messages, language, (finding, report))?);
    }
    Ok(lines.join(LINE_BREAK))
}

/// One finding as a line of a Markdown list: the code, the place, the plain name of the function,
/// what it measured and the lines of its single places.
fn bullet(
    messages: &Messages,
    language: &str,
    (finding, report): (&Finding, &CheckReport),
) -> Result<String, I18nError> {
    let place = place_text(&finding.location);
    let severity = report.severities.of(finding.code);
    let mut parts = Vec::new();
    if severity != Severity::Error {
        let mut args = FluentArgs::new();
        args.set(arg::SEVERITY, severity.label());
        parts.push(messages.format(language, CONVENTIONS_MARKDOWN_SEVERITY, Some(&args))?);
    }
    parts.extend([
        format!("{MARKDOWN_CODE}{}{MARKDOWN_CODE}", finding.code.id()),
        format!("{MARKDOWN_CODE}{place}{MARKDOWN_CODE}"),
        short_name(&finding.location.symbol.to_string()).to_owned(),
    ]);
    parts.extend(measure_text(messages, language, finding)?);
    let sites = finding.detail.measure().site_lines();
    if !sites.is_empty() {
        let mut args = FluentArgs::new();
        args.set(arg::LINES, joined(&sites));
        parts.push(messages.format(language, CONVENTIONS_MARKDOWN_LINES, Some(&args))?);
    }
    Ok(format!("{MARKDOWN_BULLET}{}", parts.join(MARKDOWN_JOIN)))
}

fn joined(lines: &[u32]) -> String {
    let texts: Vec<String> = lines.iter().map(ToString::to_string).collect();
    texts.join(CODE_LIST_SEPARATOR)
}

/// `file:line` with the line counted from 1.
fn place_text(location: &Location) -> String {
    format!(
        "{}{PLACE_SEPARATOR}{}",
        location.path,
        location.span.start().line.saturating_add(LINE_OFFSET)
    )
}

/// The name of a symbol without its owner: cut at the last `::` or `.`.
fn short_name(qualified: &str) -> &str {
    let cut = NAME_SEPARATORS
        .iter()
        .filter_map(|separator| {
            qualified
                .rfind(separator)
                .map(|at| at.saturating_add(separator.len()))
        })
        .max();
    cut.map_or(qualified, |at| &qualified[at..])
}

/// The value a finding measured and the most its rule allows, as arguments of a message.
fn limit_args(value: Option<u32>, limit: Option<u32>) -> FluentArgs<'static> {
    let mut args = FluentArgs::new();
    args.set(arg::VALUE, FluentValue::from(value.unwrap_or_default()));
    args.set(arg::MAX, FluentValue::from(limit.unwrap_or_default()));
    args
}

/// The message key and the arguments that say what a finding measured; none for a rule without a
/// measure.
fn measure_parts(finding: &Finding) -> Option<(&'static str, FluentArgs<'static>)> {
    let measure = finding.detail.measure();
    match finding.code {
        ErrorCode::FunctionTooLong => Some((
            CONVENTIONS_MEASURE_LINES,
            limit_args(measure.lines, measure.limit),
        )),
        ErrorCode::ComplexityTooHigh => Some((
            CONVENTIONS_MEASURE_COMPLEXITY,
            limit_args(measure.value, measure.limit),
        )),
        ErrorCode::TooManyParameters => Some((
            CONVENTIONS_MEASURE_PARAMETERS,
            limit_args(measure.value, measure.limit),
        )),
        ErrorCode::LiteralFound => {
            let mut args = FluentArgs::new();
            args.set(
                arg::VALUE,
                FluentValue::from(measure.literals.unwrap_or_default()),
            );
            Some((CONVENTIONS_MEASURE_LITERALS, args))
        }
        ErrorCode::DuplicateBlock => {
            Some((CONVENTIONS_MEASURE_DUPLICATE, duplicate_args(&measure)))
        }
        _ => None,
    }
}

/// The arguments of the words of a copy: the similarity, the function it copies and its place.
fn duplicate_args(measure: &Measure<'_>) -> FluentArgs<'static> {
    let mut args = FluentArgs::new();
    args.set(
        arg::PERCENT,
        FluentValue::from(measure.similarity_percent.unwrap_or_default()),
    );
    args.set(
        arg::NAME,
        measure
            .duplicate_of
            .map(|of| of.symbol.as_str().to_owned())
            .unwrap_or_default(),
    );
    args.set(
        arg::PLACE,
        measure.duplicate_of.map(place_text).unwrap_or_default(),
    );
    args
}

/// What a finding measured and what its rule allows, in words; a rule without a measure has none.
fn measure_text(
    messages: &Messages,
    language: &str,
    finding: &Finding,
) -> Result<Option<String>, I18nError> {
    measure_parts(finding)
        .map(|(key, args)| messages.format(language, key, Some(&args)))
        .transpose()
}

/// The upper-case hex digit of a value below 16.
fn hex_digit(value: u8) -> char {
    char::from_digit(u32::from(value), HEX_RADIX)
        .map_or(URI_ESCAPE, |digit| digit.to_ascii_uppercase())
}

/// A relative path as the URI reference SARIF wants (RFC 3986): the separators stay, every byte
/// that is not unreserved (letters, digits, `-`, `.`, `_`, `~`) becomes `%XX`, so spaces, `#`, `%`
/// and non-ASCII letters survive.
fn uri_of(path: &str) -> String {
    let mut uri = String::with_capacity(path.len());
    for byte in path.bytes() {
        if byte.is_ascii_alphanumeric() || URI_KEPT.contains(&byte) {
            uri.push(char::from(byte));
        } else {
            uri.push(URI_ESCAPE);
            uri.extend([
                hex_digit(byte >> NIBBLE_BITS),
                hex_digit(byte & NIBBLE_MASK),
            ]);
        }
    }
    uri
}

#[derive(Serialize)]
struct Text {
    text: String,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct SarifRule {
    id: &'static str,
    short_description: Text,
}

#[derive(Serialize)]
struct Driver<'a> {
    name: &'static str,
    version: &'a str,
    rules: Vec<SarifRule>,
}

#[derive(Serialize)]
struct Tool<'a> {
    driver: Driver<'a>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct Artifact {
    uri: String,
    uri_base_id: &'static str,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct Region {
    start_line: u32,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct Physical {
    artifact_location: Artifact,
    region: Region,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct SarifLocation {
    physical_location: Physical,
}

#[derive(Serialize)]
struct Suppression {
    kind: &'static str,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct SarifResult {
    rule_id: &'static str,
    level: &'static str,
    message: Text,
    locations: Vec<SarifLocation>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    suppressions: Vec<Suppression>,
}

#[derive(Serialize)]
struct Run<'a> {
    tool: Tool<'a>,
    results: Vec<SarifResult>,
}

#[derive(Serialize)]
struct Document<'a> {
    #[serde(flatten)]
    schema: BTreeMap<&'static str, &'static str>,
    version: &'static str,
    runs: Vec<Run<'a>>,
}

/// The report as SARIF 2.1.0 for code scanning (ADR 0159): one run, the new findings and then the
/// findings of the baseline as suppressed results.
///
/// # Errors
/// `I18N-201` if a message is missing.
pub fn check_sarif(
    messages: &Messages,
    language: &str,
    (report, version): (&CheckReport, &str),
) -> Result<String, I18nError> {
    let mut results = Vec::new();
    for finding in &report.findings {
        results.push(result(messages, language, (finding, report), false)?);
    }
    for finding in &report.known {
        results.push(result(messages, language, (finding, report), true)?);
    }
    let mut codes: Vec<ErrorCode> = report
        .findings
        .iter()
        .chain(&report.known)
        .map(|finding| finding.code)
        .collect();
    codes.sort_by_key(|code| code.id());
    codes.dedup();
    let mut rules = Vec::new();
    for code in codes {
        rules.push(rule(messages, language, code)?);
    }
    let document = Document {
        schema: BTreeMap::from([(SARIF_SCHEMA_KEY, SARIF_SCHEMA)]),
        version: SARIF_VERSION,
        runs: vec![Run {
            tool: Tool {
                driver: Driver {
                    name: SARIF_TOOL,
                    version,
                    rules,
                },
            },
            results,
        }],
    };
    // Plain strings and numbers never fail to serialize.
    Ok(serde_json::to_string(&document).unwrap_or_default())
}

/// The SARIF level of a severity.
fn sarif_level(severity: Severity) -> &'static str {
    match severity {
        Severity::Error => SARIF_LEVEL_ERROR,
        Severity::Warning => SARIF_LEVEL_WARNING,
        Severity::Info => SARIF_LEVEL_NOTE,
    }
}

fn rule(messages: &Messages, language: &str, code: ErrorCode) -> Result<SarifRule, I18nError> {
    let text = messages.format(language, code.message_key(), None)?;
    Ok(SarifRule {
        id: code.id(),
        short_description: Text { text },
    })
}

fn result(
    messages: &Messages,
    language: &str,
    (finding, report): (&Finding, &CheckReport),
    known: bool,
) -> Result<SarifResult, I18nError> {
    let text = messages.format(language, finding.code.message_key(), None)?;
    let start = finding.location.span.start();
    Ok(SarifResult {
        rule_id: finding.code.id(),
        level: sarif_level(report.severities.of(finding.code)),
        message: Text {
            text: [finding.location.symbol.to_string(), text].join(SARIF_MESSAGE_SEPARATOR),
        },
        locations: vec![SarifLocation {
            physical_location: Physical {
                artifact_location: Artifact {
                    uri: uri_of(&finding.location.path.to_string()),
                    uri_base_id: SARIF_SRCROOT,
                },
                region: Region {
                    start_line: start.line.saturating_add(LINE_OFFSET),
                },
            },
        }],
        suppressions: if known {
            vec![Suppression {
                kind: SARIF_EXTERNAL,
            }]
        } else {
            Vec::new()
        },
    })
}
