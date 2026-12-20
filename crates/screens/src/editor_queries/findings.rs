//! `editor.file_findings`: the findings of the code rules and of the architecture rules in one file
//! (ADR 0261, decision 2). The check reads the file in the core; the answer holds no source.

use std::sync::Arc;

use codeskimr_application::error::CodedError;
use codeskimr_application::registry::{Command, CommandDescriptor, CommandId, Request};
use codeskimr_domain::{Permission, ProjectId, RelativePath};
use serde::Serialize;
use serde_json::Value;

use super::overview::FileInput;
use super::{EditorQueryPorts, Header};
use crate::consts::{
    CONVENTIONS_SYMBOL, EDITOR_FILE_FINDINGS, EDITOR_FILE_FINDINGS_DESCRIPTION,
    EDITOR_FILE_FINDINGS_TITLE, EDITOR_QUERY_SCHEMA, FINDING_CODE, FINDING_DESCRIPTION,
    FINDING_END_LINE, FINDING_KNOWN, FINDING_LINE, FINDING_SEVERITY, FINDING_SITE_LINES,
    RULE_SEVERITY_KNOWN, RULE_SEVERITY_NEW, SOURCE_CONVENTION, SOURCE_RULE, STATE_KNOWN, STATE_NEW,
};

/// A violation of an architecture rule in a file (ADR 0104).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RuleHit {
    /// The code that names the rule: `CHK-103` for the layers, `CHK-107` for the others.
    pub code: &'static str,
    /// What the violation says: the symbol that refers and the one it must not reach.
    pub message: String,
    /// Zero-based line of the reference.
    pub line: u32,
    /// Whether the held state knows the violation.
    pub known: bool,
}

/// The checks of one file that the core makes by itself.
pub trait FileChecks: Send + Sync {
    /// The findings of the code rules in `path` as the check lists them (`code`, `severity`,
    /// `line`, one-based, `known` and so on), the ones of the baseline included.
    ///
    /// # Errors
    /// `PRJ-101` for a Git project without a clone, and the failures of the check.
    fn convention_findings(
        &self,
        project: ProjectId,
        path: &RelativePath,
    ) -> Result<Vec<Value>, CodedError>;

    /// The violations of the architecture rules that have a place in `path`.
    ///
    /// # Errors
    /// `CFG-101` and `CFG-102` if the project file cannot be read, and the failures of the store.
    fn rule_violations(
        &self,
        project: ProjectId,
        path: &RelativePath,
    ) -> Result<Vec<RuleHit>, CodedError>;
}

/// One finding in a file. Lines are zero-based.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct FindingOut {
    /// `convention` or `rule`.
    pub source: &'static str,
    /// The code of the rule, for example `CHK-104`.
    pub rule: String,
    /// `error`, `warning` or `info`, as the configuration sets it.
    pub severity: String,
    /// First line of the finding.
    pub line: u32,
    /// Last line of the finding.
    pub end_line: u32,
    /// The lines of the single places (literals, references) the finding counts; may be empty.
    pub site_lines: Vec<u32>,
    /// The function the finding is about; `null` for a violation of an architecture rule.
    pub symbol: Option<String>,
    /// What the rule says, in English.
    pub message: String,
    /// `new`, or `known` if the baseline holds it.
    pub state: &'static str,
}

/// The answer of `editor.file_findings`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct FindingsOut {
    /// `schema`, `stale` and `preliminary`.
    #[serde(flatten)]
    pub header: Header,
    /// Id of the project.
    pub project: u64,
    /// The path as the call named it.
    pub path: String,
    /// The BLAKE3 hash of the file as the scan read it.
    pub file_hash: String,
    /// The findings in the order of their line.
    pub findings: Vec<FindingOut>,
}

fn text_of(finding: &Value, member: &str) -> String {
    finding
        .get(member)
        .and_then(Value::as_str)
        .unwrap_or_default()
        .to_owned()
}

/// A line of the check, which counts from one, as the zero-based line of the editor.
fn zero_based(finding: &Value, member: &str) -> u32 {
    finding
        .get(member)
        .and_then(Value::as_u64)
        .and_then(|line| u32::try_from(line.saturating_sub(1)).ok())
        .unwrap_or_default()
}

fn state_of(known: bool) -> &'static str {
    if known { STATE_KNOWN } else { STATE_NEW }
}

/// A finding of the check of the code rules, turned into the shape of the answer.
pub(crate) fn convention_finding(finding: &Value) -> FindingOut {
    let line = zero_based(finding, FINDING_LINE);
    let mut sites: Vec<u32> = finding
        .get(FINDING_SITE_LINES)
        .and_then(Value::as_array)
        .map(|lines| {
            lines
                .iter()
                .filter_map(Value::as_u64)
                .map(|site| u32::try_from(site.saturating_sub(1)).unwrap_or_default())
                .collect()
        })
        .unwrap_or_default();
    sites.sort_unstable();
    sites.dedup();
    FindingOut {
        source: SOURCE_CONVENTION,
        rule: text_of(finding, FINDING_CODE),
        severity: text_of(finding, FINDING_SEVERITY),
        line,
        end_line: zero_based(finding, FINDING_END_LINE).max(line),
        site_lines: sites,
        symbol: Some(text_of(finding, CONVENTIONS_SYMBOL)),
        message: text_of(finding, FINDING_DESCRIPTION),
        state: state_of(finding.get(FINDING_KNOWN).and_then(Value::as_bool) == Some(true)),
    }
}

/// A violation of an architecture rule, turned into the shape of the answer.
pub(crate) fn rule_finding(hit: &RuleHit) -> FindingOut {
    FindingOut {
        source: SOURCE_RULE,
        rule: hit.code.to_owned(),
        severity: (if hit.known {
            RULE_SEVERITY_KNOWN
        } else {
            RULE_SEVERITY_NEW
        })
        .to_owned(),
        line: hit.line,
        end_line: hit.line,
        site_lines: Vec::new(),
        symbol: None,
        message: hit.message.clone(),
        state: state_of(hit.known),
    }
}

/// Lists the findings of one file for an editor.
pub struct EditorFileFindings {
    /// What the command reads.
    pub ports: Arc<EditorQueryPorts>,
}

impl Command for EditorFileFindings {
    type Input = FileInput;
    type Output = FindingsOut;

    const DESCRIPTOR: CommandDescriptor = CommandDescriptor {
        id: CommandId::new(EDITOR_FILE_FINDINGS),
        title_key: EDITOR_FILE_FINDINGS_TITLE,
        description_key: EDITOR_FILE_FINDINGS_DESCRIPTION,
        shortcut: None,
        read_only: true,
        permission: Permission::Read,
    };
    const EDITOR_KEY: bool = true;

    /// # Errors
    /// The same as `editor.file_overview`, `PRJ-101` for a Git project without a clone, and the
    /// failures of the check and of the project file.
    fn execute(&self, request: Request<'_, Self>) -> Result<FindingsOut, CodedError> {
        let ports = &self.ports;
        let file = ports.scanned_file(request.input.project, &request.input.path)?;
        let id = file.project.id;
        let mut findings: Vec<FindingOut> = ports
            .checks
            .convention_findings(id, &file.path)?
            .iter()
            .map(convention_finding)
            .collect();
        findings.extend(
            ports
                .checks
                .rule_violations(id, &file.path)?
                .iter()
                .map(rule_finding),
        );
        findings.sort_by(|a, b| (a.line, &a.rule).cmp(&(b.line, &b.rule)));
        Ok(FindingsOut {
            header: Header {
                schema: EDITOR_QUERY_SCHEMA,
                stale: ports.stale(id),
                preliminary: false,
            },
            project: id.get(),
            path: request.input.path.clone(),
            file_hash: file.hash,
            findings,
        })
    }
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    #[test]
    fn a_finding_of_the_check_counts_lines_from_zero_and_keeps_its_state() {
        let found = json!({
            "code": "CHK-101", "severity": "warning", "description": "A literal.",
            "path": "a.cs", "symbol": "A.run", "line": 5, "end_line": 9,
            "site_lines": [7, 6, 7], "known": true,
        });
        let out = convention_finding(&found);
        assert_eq!((out.line, out.end_line), (4, 8));
        assert_eq!(out.site_lines, [5, 6]);
        assert_eq!(
            (out.rule.as_str(), out.severity.as_str()),
            ("CHK-101", "warning")
        );
        assert_eq!((out.state, out.source), (STATE_KNOWN, SOURCE_CONVENTION));
        assert_eq!(out.symbol.as_deref(), Some("A.run"));
    }

    #[test]
    fn a_finding_without_a_known_flag_is_new_and_never_ends_before_it_starts() {
        let out = convention_finding(&json!({ "code": "CHK-104", "line": 3 }));
        assert_eq!((out.state, out.line, out.end_line), (STATE_NEW, 2, 2));
        let nothing = convention_finding(&json!({}));
        assert_eq!((nothing.line, nothing.end_line), (0, 0));
    }

    #[test]
    fn a_violation_of_an_architecture_rule_is_an_error_unless_the_baseline_holds_it() {
        let hit = |known| RuleHit {
            code: "CHK-107",
            message: "A -> B".to_owned(),
            line: 12,
            known,
        };
        let new = rule_finding(&hit(false));
        assert_eq!(
            (new.severity.as_str(), new.state),
            (RULE_SEVERITY_NEW, STATE_NEW)
        );
        let old = rule_finding(&hit(true));
        assert_eq!(
            (old.severity.as_str(), old.state),
            (RULE_SEVERITY_KNOWN, STATE_KNOWN)
        );
        assert_eq!((new.source, new.symbol, new.line), (SOURCE_RULE, None, 12));
    }
}
