//! A window of the findings of a convention check (ADR 0244): the filter, the sort and the cut run
//! here, on all findings, and the screen asks for one window at a time. The browser never holds
//! more than the windows it has asked for, however many findings a very large project has.

use std::collections::{BTreeMap, BTreeSet};
use std::sync::{Arc, Mutex, PoisonError};

use codeskimr_application::{
    access,
    error::CodedError,
    language_input::{language_of, language_paths},
    ports::CodeIndex,
    registry::{Command, CommandDescriptor, CommandId, Request},
};
use codeskimr_domain::{
    Permission, Principal, ProjectId, SortKey, owner_of, short_of, sort_keyed, text_key,
};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

use crate::consts::{
    CONVENTIONS_FINDINGS, CONVENTIONS_FINDINGS_COMMAND, CONVENTIONS_FINDINGS_DESCRIPTION,
    CONVENTIONS_FINDINGS_TITLE, CONVENTIONS_SYMBOL, CONVENTIONS_SYMBOL_REF, FINDING_CODE,
    FINDING_KNOWN, FINDING_LINE, FINDING_MEASURES, FINDING_PATH, FINDING_SEVERITY, FINDING_TARGET,
    FINDINGS_WINDOW_DEFAULT, FINDINGS_WINDOW_MAX,
};

/// A column of the table of findings that can be sorted.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum FindingColumn {
    /// The code of the rule.
    Rule,
    /// The name of the function itself, then its whole name.
    Symbol,
    /// Where the function lives.
    Owner,
    /// The file.
    Path,
    /// The first line.
    Line,
    /// What the rule measures.
    Measure,
    /// Where the function that a copy copies lives; findings without a copy come last.
    TargetOwner,
    /// The file of the function that a copy copies.
    TargetPath,
    /// The first line of the function that a copy copies.
    TargetLine,
}

/// What a window of findings asks for.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct FindingQuery {
    /// A text that the function or the path contains, ignoring the case; empty lets all pass.
    pub text: String,
    /// The code of the rule a finding must have.
    pub rule: Option<String>,
    /// The severity word a finding must have.
    pub severity: Option<String>,
    /// Whether the findings of the baseline are listed too.
    pub show_known: bool,
    /// Only findings in these files; `None` lets all pass.
    pub paths: Option<BTreeSet<String>>,
    /// The column to sort by and whether the largest comes first; `None` keeps the order of the
    /// check.
    pub sort: Option<(FindingColumn, bool)>,
    /// Findings to skip.
    pub offset: usize,
    /// Findings the window may hold; `None` is the default size.
    pub limit: Option<usize>,
}

fn text_of<'a>(finding: &'a Value, member: &str) -> &'a str {
    finding
        .get(member)
        .and_then(Value::as_str)
        .unwrap_or_default()
}

fn is_known(finding: &Value) -> bool {
    finding.get(FINDING_KNOWN).and_then(Value::as_bool) == Some(true)
}

/// What a finding measures, whatever its rule; 0 if the rule sets nothing.
fn measure_of(finding: &Value) -> usize {
    FINDING_MEASURES
        .iter()
        .find_map(|member| finding.get(*member).and_then(Value::as_u64))
        .map_or(0, |number| usize::try_from(number).unwrap_or(usize::MAX))
}

/// A member of the function that a finding copies, `None` if it copies none.
fn target_of<'a>(finding: &'a Value, member: &str) -> Option<&'a Value> {
    finding.get(FINDING_TARGET)?.get(member)
}

/// The key of a column of the copied function; a finding without a copy has none and comes last.
fn target_key(finding: &Value, column: FindingColumn) -> Option<SortKey> {
    match column {
        FindingColumn::TargetOwner => target_of(finding, CONVENTIONS_SYMBOL)
            .and_then(Value::as_str)
            .map(|symbol| SortKey::Text(text_key(owner_of(symbol)))),
        FindingColumn::TargetPath => target_of(finding, FINDING_PATH)
            .and_then(Value::as_str)
            .map(|path| SortKey::Text(text_key(path))),
        _ => target_of(finding, FINDING_LINE)
            .and_then(Value::as_u64)
            .map(|line| SortKey::Number(usize::try_from(line).unwrap_or(usize::MAX))),
    }
}

fn key_of(finding: &Value, column: FindingColumn) -> Option<SortKey> {
    match column {
        FindingColumn::TargetOwner | FindingColumn::TargetPath | FindingColumn::TargetLine => {
            target_key(finding, column)
        }
        _ => Some(own_key(finding, column)),
    }
}

fn own_key(finding: &Value, column: FindingColumn) -> SortKey {
    let symbol = text_of(finding, CONVENTIONS_SYMBOL);
    match column {
        FindingColumn::Rule => SortKey::Text(text_key(text_of(finding, FINDING_CODE))),
        FindingColumn::Symbol => SortKey::Name(text_key(short_of(symbol)), text_key(symbol)),
        FindingColumn::Owner => SortKey::Text(text_key(owner_of(symbol))),
        FindingColumn::Path => SortKey::Text(text_key(text_of(finding, FINDING_PATH))),
        FindingColumn::Line => SortKey::Number(
            finding
                .get(FINDING_LINE)
                .and_then(Value::as_u64)
                .map_or(0, |line| usize::try_from(line).unwrap_or(usize::MAX)),
        ),
        FindingColumn::Measure
        | FindingColumn::TargetOwner
        | FindingColumn::TargetPath
        | FindingColumn::TargetLine => SortKey::Number(measure_of(finding)),
    }
}

fn passes(finding: &Value, query: &FindingQuery, text: &str) -> bool {
    query
        .paths
        .as_ref()
        .is_none_or(|paths| paths.contains(text_of(finding, FINDING_PATH)))
        && query
            .rule
            .as_deref()
            .is_none_or(|rule| text_of(finding, FINDING_CODE) == rule)
        && query
            .severity
            .as_deref()
            .is_none_or(|word| text_of(finding, FINDING_SEVERITY) == word)
        && (text.is_empty()
            || text_of(finding, CONVENTIONS_SYMBOL)
                .to_lowercase()
                .contains(text)
            || text_of(finding, FINDING_PATH).to_lowercase().contains(text))
}

/// The distinct values of a member over the findings, in alphabetical order.
fn distinct(findings: &[&Value], member: &str) -> Vec<String> {
    findings
        .iter()
        .map(|finding| text_of(finding, member).to_owned())
        .collect::<BTreeSet<_>>()
        .into_iter()
        .collect()
}

/// The window of `findings` that `query` asks for: `findings` (the window itself), `listed` (how many
/// findings the check lists, the known ones only if `show_known`), `shown` (how many of them pass
/// the filter), the `rules` and `severities` the listed findings hold, `offset` and `next_offset`
/// (`null` on the last window).
#[must_use]
pub fn findings_window(findings: &[Value], query: &FindingQuery) -> Value {
    let listed: Vec<&Value> = findings
        .iter()
        .filter(|finding| query.show_known || !is_known(finding))
        .collect();
    let text = query.text.trim().to_lowercase();
    let passing: Vec<&Value> = listed
        .iter()
        .copied()
        .filter(|finding| passes(finding, query, &text))
        .collect();
    let ordered = match query.sort {
        Some((column, descending)) => {
            sort_keyed(passing, descending, |finding| key_of(finding, column))
        }
        None => passing,
    };
    let limit = query
        .limit
        .unwrap_or(FINDINGS_WINDOW_DEFAULT)
        .clamp(1, FINDINGS_WINDOW_MAX);
    let end = query.offset.saturating_add(limit);
    let shown = ordered.len();
    let window = Window {
        findings: ordered
            .iter()
            .skip(query.offset)
            .take(limit)
            .copied()
            .collect(),
        shown,
        listed: listed.len(),
        rules: distinct(&listed, FINDING_CODE),
        severities: distinct(&listed, FINDING_SEVERITY),
        offset: query.offset,
        next_offset: (end < shown).then_some(end),
    };
    serde_json::to_value(window).unwrap_or(Value::Null)
}

/// What `findings_window` answers.
#[derive(Serialize)]
struct Window<'a> {
    findings: Vec<&'a Value>,
    shown: usize,
    listed: usize,
    rules: Vec<String>,
    severities: Vec<String>,
    offset: usize,
    next_offset: Option<usize>,
}

/// Takes the findings out of the answer of a check and leaves an empty list in their place: the
/// answer holds the figures, the findings are asked for in windows (ADR 0244).
pub fn split_findings(answer: &mut Value) -> Vec<Value> {
    let taken = answer.get_mut(CONVENTIONS_FINDINGS).map(Value::take);
    answer[CONVENTIONS_FINDINGS] = json!([]);
    match taken {
        Some(Value::Array(items)) => items,
        _ => Vec::new(),
    }
}

/// Whether an entry of the baseline is paid, and the symbol of the finding it matches: no known
/// finding of the check has the rule, the path and the symbol of the entry (`true`, `null`), or one
/// has (`false`, its `symbol_ref`).
#[must_use]
pub fn entry_state(findings: &[Value], rule: &str, path: &str, symbol: &str) -> (bool, Value) {
    let found = findings.iter().find(|finding| {
        is_known(finding)
            && text_of(finding, FINDING_CODE) == rule
            && text_of(finding, FINDING_PATH) == path
            && text_of(finding, CONVENTIONS_SYMBOL) == symbol
    });
    let symbol_ref = found
        .and_then(|finding| finding.get(CONVENTIONS_SYMBOL_REF))
        .cloned()
        .unwrap_or(Value::Null);
    (found.is_none(), symbol_ref)
}

/// The findings of the last check of each project (ADR 0244): the screen asks for windows of them,
/// so the filter and the sort run on all findings without a second check.
#[derive(Debug, Default)]
pub struct Found {
    projects: Mutex<BTreeMap<u64, Arc<Vec<Value>>>>,
}

impl Found {
    /// Keeps the findings of the check of `project`.
    pub fn store(&self, project: u64, findings: Vec<Value>) {
        self.lock().insert(project, Arc::new(findings));
    }

    /// Drops the findings of `project`: its baseline changed, so they are out of date.
    pub fn forget(&self, project: u64) {
        self.lock().remove(&project);
    }

    /// The findings of the last check of `project`, if one ran since the program started.
    #[must_use]
    pub fn of(&self, project: u64) -> Option<Arc<Vec<Value>>> {
        self.lock().get(&project).cloned()
    }

    fn lock(&self) -> std::sync::MutexGuard<'_, BTreeMap<u64, Arc<Vec<Value>>>> {
        self.projects.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

/// Where the command gets the findings of the last check: the program that runs the check keeps
/// them and makes a check if it has none.
pub trait KeptFindings: Send + Sync {
    /// The findings of the last check of `project`.
    ///
    /// # Errors
    /// The failures of the check if one has to run first.
    fn findings(&self, principal: Principal, project: u64) -> Result<Arc<Vec<Value>>, CodedError>;
}

/// The input of `conventions.findings`.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct FindingsInput {
    /// Id of the project.
    pub project: u64,
    /// A text that the function or the path contains, ignoring the case.
    pub text: Option<String>,
    /// The code of the rule a finding must have.
    pub rule: Option<String>,
    /// The severity word a finding must have.
    pub severity: Option<String>,
    /// Whether the findings of the baseline are listed too.
    pub show_known: Option<bool>,
    /// Only findings in files of this language (id of the language pack); all if left out.
    pub language: Option<String>,
    /// The column to sort by; without one the order of the check stays.
    pub sort: Option<FindingColumn>,
    /// Largest value (or last text) first.
    pub descending: Option<bool>,
    /// Findings to skip.
    pub offset: Option<usize>,
    /// Findings the window may hold.
    pub limit: Option<usize>,
}

/// Lists a window of the findings of the last convention check of a folder project.
pub struct ConventionsFindings {
    /// Where the findings of the last check come from.
    pub source: Arc<dyn KeptFindings>,
    /// The files of the newest scan, which tell the language of a file.
    pub index: Arc<dyn CodeIndex>,
}

impl Command for ConventionsFindings {
    type Input = FindingsInput;
    type Output = Value;

    const DESCRIPTOR: CommandDescriptor = CommandDescriptor {
        id: CommandId::new(CONVENTIONS_FINDINGS_COMMAND),
        title_key: CONVENTIONS_FINDINGS_TITLE,
        description_key: CONVENTIONS_FINDINGS_DESCRIPTION,
        shortcut: None,
        read_only: true,
        permission: Permission::ReadSource,
    };

    /// # Errors
    /// - `AUTH-401` without the right to read source.
    /// - If no check of the project ran since the program started, the check runs first and can
    ///   fail with `PRJ-201`, `PRJ-101`, `PRJ-304` and the coded failures of the check.
    fn execute(&self, request: Request<'_, Self>) -> Result<Value, CodedError> {
        access::require(request.principal, Permission::ReadSource)?;
        let input = request.input;
        let findings = self.source.findings(*request.principal, input.project)?;
        let language = language_of(input.language.as_deref())?;
        let paths = language_paths(
            self.index.as_ref(),
            ProjectId::new(input.project),
            language.as_ref(),
        )?;
        let query = FindingQuery {
            paths,
            text: input.text.clone().unwrap_or_default(),
            rule: input.rule.clone(),
            severity: input.severity.clone(),
            show_known: input.show_known.unwrap_or_default(),
            sort: input
                .sort
                .map(|column| (column, input.descending.unwrap_or_default())),
            offset: input.offset.unwrap_or_default(),
            limit: input.limit,
        };
        Ok(findings_window(&findings, &query))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn finding(
        code: &str,
        symbol: &str,
        path: &str,
        (line, lines): (u64, u64),
        known: bool,
    ) -> Value {
        let mut found = json!({
            "code": code, "symbol": symbol, "path": path, "line": line,
            "lines": lines, "severity": "warning",
        });
        if known {
            found["known"] = json!(true);
        }
        found
    }

    fn sample() -> Vec<Value> {
        vec![
            finding("CHK-104", "A.Zed.run", "src/a.cs", (10, 50), false),
            finding("CHK-101", "B.alpha", "src/b.cs", (5, 70), false),
            finding("CHK-104", "C.Beta.go", "lib/c.cs", (1, 60), true),
        ]
    }

    fn names(window: &Value) -> Vec<&str> {
        window["findings"]
            .as_array()
            .unwrap()
            .iter()
            .map(|found| found["symbol"].as_str().unwrap())
            .collect()
    }

    #[test]
    fn known_findings_stay_out_unless_asked_for() {
        let all = sample();
        let new_only = findings_window(&all, &FindingQuery::default());
        assert_eq!(
            (new_only["shown"].clone(), new_only["listed"].clone()),
            (json!(2), json!(2))
        );
        let query = FindingQuery {
            show_known: true,
            ..FindingQuery::default()
        };
        assert_eq!(findings_window(&all, &query)["listed"], 3);
    }

    #[test]
    fn only_the_findings_in_the_given_files_pass() {
        let all = sample();
        let query = FindingQuery {
            paths: Some(BTreeSet::from(["src/b.cs".to_owned()])),
            ..FindingQuery::default()
        };
        assert_eq!(names(&findings_window(&all, &query)), ["B.alpha"]);
        let none = FindingQuery {
            paths: Some(BTreeSet::new()),
            ..FindingQuery::default()
        };
        assert_eq!(findings_window(&all, &none)["shown"], 0);
    }

    #[test]
    fn the_filter_runs_on_every_finding_before_the_cut() {
        let all = sample();
        let query = FindingQuery {
            text: " LIB/ ".into(),
            show_known: true,
            limit: Some(1),
            ..FindingQuery::default()
        };
        let window = findings_window(&all, &query);
        assert_eq!(names(&window), ["C.Beta.go"]);
        assert_eq!(
            (window["shown"].clone(), window["listed"].clone()),
            (json!(1), json!(3))
        );
        let rule = FindingQuery {
            rule: Some("CHK-101".into()),
            ..FindingQuery::default()
        };
        assert_eq!(names(&findings_window(&all, &rule)), ["B.alpha"]);
        let none = FindingQuery {
            severity: Some("error".into()),
            ..FindingQuery::default()
        };
        assert_eq!(findings_window(&all, &none)["shown"], 0);
    }

    #[test]
    fn the_sort_runs_before_the_cut_and_the_window_moves_on() {
        let all = sample();
        let mut query = FindingQuery {
            show_known: true,
            sort: Some((FindingColumn::Measure, true)),
            limit: Some(2),
            ..FindingQuery::default()
        };
        let first = findings_window(&all, &query);
        assert_eq!(names(&first), ["B.alpha", "C.Beta.go"]);
        assert_eq!(first["next_offset"], 2);
        query.offset = 2;
        let last = findings_window(&all, &query);
        assert_eq!(names(&last), ["A.Zed.run"]);
        assert!(last["next_offset"].is_null());
    }

    #[test]
    fn the_target_columns_sort_by_the_copied_function_and_leave_findings_without_one_last() {
        let mut all = sample();
        all[0]["duplicate_of"] = json!({ "symbol": "X.Zed.go", "path": "src/z.cs", "line": 3 });
        all[1]["duplicate_of"] = json!({ "symbol": "A.Beta.go", "path": "src/y.cs", "line": 9 });
        let by = |column, descending| FindingQuery {
            show_known: true,
            sort: Some((column, descending)),
            ..FindingQuery::default()
        };
        let owner = findings_window(&all, &by(FindingColumn::TargetOwner, false));
        assert_eq!(names(&owner), ["B.alpha", "A.Zed.run", "C.Beta.go"]);
        let path = findings_window(&all, &by(FindingColumn::TargetPath, true));
        assert_eq!(names(&path), ["A.Zed.run", "B.alpha", "C.Beta.go"]);
        let line = findings_window(&all, &by(FindingColumn::TargetLine, false));
        assert_eq!(names(&line), ["A.Zed.run", "B.alpha", "C.Beta.go"]);
    }

    #[test]
    fn the_symbol_column_sorts_by_the_name_of_the_function_itself() {
        let query = FindingQuery {
            show_known: true,
            sort: Some((FindingColumn::Symbol, false)),
            ..FindingQuery::default()
        };
        assert_eq!(
            names(&findings_window(&sample(), &query)),
            ["B.alpha", "C.Beta.go", "A.Zed.run"]
        );
    }

    #[test]
    fn the_choices_hold_what_the_listed_findings_hold() {
        let window = findings_window(&sample(), &FindingQuery::default());
        assert_eq!(window["rules"], json!(["CHK-101", "CHK-104"]));
        assert_eq!(window["severities"], json!(["warning"]));
    }
}
