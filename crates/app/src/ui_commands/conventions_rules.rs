//! The commands behind the table of rules on the screen "Conventions": `conventions.rules` shows
//! the rules of the convention check with their switches and limits, `conventions.set` writes a
//! change into the project file, `conventions.preview` counts what a changed limit would find
//! (ADR 0134).

use std::path::PathBuf;
use std::sync::Arc;

use codeskimr_application::access;
use codeskimr_application::config::{
    Config, ConfigLayer, ConventionChange, ConventionValue, Conventions, PROJECT_CONFIG_FILE,
    with_conventions,
};
use codeskimr_application::conventions::{Detail, Finding, RuleSeverities};
use codeskimr_application::error::CodedError;
use codeskimr_application::registry::{Command, CommandDescriptor, CommandId, Request};
use codeskimr_codes::{ErrorCode, Severity};
use codeskimr_domain::{FolderPath, Permission, ProjectId, ProjectSource};
use serde::{Deserialize, Serialize};

use super::consts::{
    CONVENTIONS_DISABLED_KEY, CONVENTIONS_INFO_KEY, CONVENTIONS_MAX_ALLOWED,
    CONVENTIONS_MAX_ALLOWED_CHARS, CONVENTIONS_MAX_RULES_PER_CALL, CONVENTIONS_MIN_LIMIT,
    CONVENTIONS_NUMBERS_KEY, CONVENTIONS_PREVIEW, CONVENTIONS_PREVIEW_DESCRIPTION,
    CONVENTIONS_PREVIEW_TITLE, CONVENTIONS_RULES, CONVENTIONS_RULES_DESCRIPTION,
    CONVENTIONS_RULES_TITLE, CONVENTIONS_SET, CONVENTIONS_SET_DESCRIPTION, CONVENTIONS_SET_TITLE,
    CONVENTIONS_STRINGS_KEY, CONVENTIONS_WARNING_KEY,
};
use super::conventions::ConventionsPorts;
use super::conventions_specs::{Limit, SPECS, Spec};
use super::layers::update_project_file;
use crate::check::check_folder_with;
use crate::config_files;
use crate::project_file::{read_project_file, require_version, version_of};

fn spec(id: &str) -> Result<&'static Spec, CodedError> {
    SPECS
        .iter()
        .find(|spec| spec.row == id)
        .ok_or_else(|| CodedError::new(ErrorCode::ConfigInvalidValue))
}

/// The folder and the project file of a folder project.
fn folder_of(ports: &ConventionsPorts, project: u64) -> Result<(FolderPath, PathBuf), CodedError> {
    let project = ports.projects.project(ProjectId::new(project))?;
    let ProjectSource::Folder(folder) = project.source else {
        return Err(CodedError::new(ErrorCode::ProjectSourceInvalid));
    };
    let file = PathBuf::from(folder.as_str()).join(PROJECT_CONFIG_FILE);
    Ok((folder, file))
}

/// The input of `conventions.rules`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RulesInput {
    /// Id of the project.
    pub project: u64,
}

/// One rule as the table shows it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct RuleOut {
    /// Id of the row: the code of the rule, such as `CHK-105`; the second limit of a rule has the
    /// code and a suffix.
    pub id: &'static str,
    /// Code of the rule, such as `CHK-105`.
    pub code: &'static str,
    /// Whether the rule is on.
    pub enabled: bool,
    /// What the limit counts: `none` (no limit), `lines`, `percent` or `count`.
    pub unit: &'static str,
    /// The limit in effect, `None` for a rule without one.
    pub value: Option<u32>,
    /// The limit of the program without any file.
    pub default: Option<u32>,
    /// The largest limit the screen offers.
    pub max: u32,
    /// Whether the rule follows another setting and cannot be changed here (`CHK-103`).
    pub fixed: bool,
    /// What a finding of the rule counts as: `error`, `warning` or `info` (ADR 0161). The rows of
    /// one code (`CHK-106` and its second limit) share it.
    pub severity: &'static str,
}

/// The answer of `conventions.rules`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct RulesOut {
    /// The rules, in the order of their codes.
    pub rules: Vec<RuleOut>,
    /// The numbers that `CHK-101` allows besides the exceptions of the language packs
    /// (ADR 0246), as in effect.
    pub allowed_numbers: Vec<String>,
    /// The texts that `CHK-101` allows besides the exceptions of the language packs (ADR 0246).
    pub allowed_strings: Vec<String>,
    /// The version of the project file as the rules were read; `conventions.set` refuses a file
    /// that changed since.
    pub file_version: String,
}

/// The rules of `effective` next to the program's `default`.
fn rules_of(effective: &Conventions, default: &Conventions) -> Vec<RuleOut> {
    let severities = RuleSeverities::new(&effective.warning_rules, &effective.info_rules);
    SPECS
        .iter()
        .map(|spec| RuleOut {
            id: spec.row,
            code: spec.code.id(),
            enabled: !effective
                .disabled_rules
                .iter()
                .any(|id| id == spec.code.id()),
            unit: spec.unit(),
            value: spec.limit.as_ref().map(|limit| (limit.get)(effective)),
            default: spec.limit.as_ref().map(|limit| (limit.get)(default)),
            max: spec.max(),
            fixed: spec.code == ErrorCode::LayerViolation,
            severity: severities.of(spec.code).label(),
        })
        .collect()
}

/// Shows the rules of the convention check of a folder project.
pub struct ConventionsRules {
    pub(super) ports: Arc<ConventionsPorts>,
}

impl Command for ConventionsRules {
    type Input = RulesInput;
    type Output = RulesOut;

    const DESCRIPTOR: CommandDescriptor = CommandDescriptor {
        id: CommandId::new(CONVENTIONS_RULES),
        title_key: CONVENTIONS_RULES_TITLE,
        description_key: CONVENTIONS_RULES_DESCRIPTION,
        shortcut: None,
        read_only: true,
        permission: Permission::Read,
    };

    /// # Errors
    /// - `PRJ-201` for an unknown project, `PRJ-101` for a Git project (it has no project file).
    /// - The coded failure of the configuration or of reading the project file.
    fn execute(&self, request: Request<'_, Self>) -> Result<RulesOut, CodedError> {
        access::require(request.principal, Permission::Read)?;
        let (folder, file) = folder_of(&self.ports, request.input.project)?;
        let text = read_project_file(&file)?;
        let effective = config_files::load(
            &self.ports.locations,
            &self.ports.global,
            Some(std::path::Path::new(folder.as_str())),
        )?;
        let default = Config::resolve(&[]).map_err(CodedError::caused_by)?;
        Ok(RulesOut {
            rules: rules_of(&effective.conventions, &default.conventions),
            allowed_numbers: effective.conventions.allowed_numbers,
            allowed_strings: effective.conventions.allowed_strings,
            file_version: version_of(&text),
        })
    }
}

/// One change of the table: the rule, whether it is on, and what happens to its limit.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ChangeInput {
    /// Code of the rule.
    pub id: String,
    /// Whether the rule is on.
    pub enabled: bool,
    /// The limit to write; left out, the limit stays as it is.
    pub value: Option<u32>,
    /// Takes the key of the limit out so the default counts again; it wins over `value`.
    #[serde(default)]
    pub reset: bool,
    /// What a finding of the rule counts as: `error`, `warning` or `info`; left out, it stays as
    /// it is. The rows of one code share it.
    pub severity: Option<String>,
    /// The numbers `CHK-101` allows (ADR 0246); an empty list takes the key out. Only the rule
    /// `CHK-101` has them; left out, they stay as they are.
    pub allowed_numbers: Option<Vec<String>>,
    /// The texts `CHK-101` allows (ADR 0246); like `allowed_numbers`.
    pub allowed_strings: Option<Vec<String>>,
}

/// The input of `conventions.set`.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SetInput {
    /// Id of the project.
    pub project: u64,
    /// The rules to change.
    pub changes: Vec<ChangeInput>,
    /// The version of the file that `conventions.rules` answered; a file that changed since is
    /// refused with `CFG-106`. Left out, the change is written without that check.
    pub file_version: Option<String>,
}

/// The answer of `conventions.set`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub struct Saved {
    /// How many rules were changed.
    pub changed: usize,
}

/// The lists of rule codes in the table `conventions` of the project file: the rules switched
/// off and the rules whose findings are warnings or notes.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
struct RuleLists {
    disabled: Vec<String>,
    warnings: Vec<String>,
    notes: Vec<String>,
}

impl RuleLists {
    /// Moves `code` to the list of `severity`; an error is on neither list.
    fn set_severity(&mut self, code: &str, severity: Severity) {
        self.warnings.retain(|id| id != code);
        self.notes.retain(|id| id != code);
        match severity {
            Severity::Error => {}
            Severity::Warning => self.warnings.push(code.to_owned()),
            Severity::Info => self.notes.push(code.to_owned()),
        }
    }

    /// The change that writes `list` under `key`; an empty list takes the key out.
    fn change(key: &str, mut list: Vec<String>) -> ConventionChange {
        list.sort();
        list.dedup();
        ConventionChange {
            key: key.to_owned(),
            value: (!list.is_empty()).then_some(ConventionValue::List(list)),
        }
    }
}

/// The severity a change names, `None` if it names none.
///
/// # Errors
/// `CFG-101` for a word that is none of `error`, `warning` and `info`.
fn severity_of(change: &ChangeInput) -> Result<Option<Severity>, CodedError> {
    let Some(word) = change.severity.as_deref() else {
        return Ok(None);
    };
    [Severity::Error, Severity::Warning, Severity::Info]
        .into_iter()
        .find(|severity| severity.label() == word)
        .map(Some)
        .ok_or_else(|| CodedError::new(ErrorCode::ConfigInvalidValue))
}

/// The changes of the table `conventions` that `input` asks for, given the lists of the file now.
/// The lists of severities are written only if a change names a severity.
fn table_changes(
    input: &SetInput,
    mut lists: RuleLists,
) -> Result<Vec<ConventionChange>, CodedError> {
    let mut changes = Vec::new();
    let mut severity_asked = false;
    for change in &input.changes {
        let spec = spec(&change.id)?;
        if spec.code == ErrorCode::LayerViolation {
            // The rule follows the layers: only its severity can be set (ADR 0161).
            let severity = layer_severity(change)?;
            lists.set_severity(spec.code.id(), severity);
            severity_asked = true;
            continue;
        }
        lists.disabled.retain(|id| id != spec.code.id());
        if !change.enabled {
            lists.disabled.push(spec.code.id().to_owned());
        }
        if let Some(severity) = severity_of(change)? {
            lists.set_severity(spec.code.id(), severity);
            severity_asked = true;
        }
        changes.extend(limit_change(spec, change)?);
        changes.extend(allowed_changes(spec, change)?);
    }
    changes.push(RuleLists::change(CONVENTIONS_DISABLED_KEY, lists.disabled));
    if severity_asked {
        changes.push(RuleLists::change(CONVENTIONS_WARNING_KEY, lists.warnings));
        changes.push(RuleLists::change(CONVENTIONS_INFO_KEY, lists.notes));
    }
    Ok(changes)
}

/// The severity that `change` sets for the layer rule, which has no switch and no limit here.
///
/// # Errors
/// `CFG-101` for a change that names no severity, switches the rule off or names a limit.
fn layer_severity(change: &ChangeInput) -> Result<Severity, CodedError> {
    match severity_of(change)? {
        Some(severity) if change.enabled && change.value.is_none() && !change.reset => Ok(severity),
        _ => Err(CodedError::new(ErrorCode::ConfigInvalidValue)),
    }
}

/// The change of the limit that `change` asks for, if it asks for one.
///
/// # Errors
/// `CFG-101` for a limit of a rule that has none, or a value outside 1 to the maximum of the rule.
fn limit_change(spec: &Spec, change: &ChangeInput) -> Result<Option<ConventionChange>, CodedError> {
    if !change.reset && change.value.is_none() {
        return Ok(None);
    }
    let limit = spec
        .limit
        .as_ref()
        .ok_or_else(|| CodedError::new(ErrorCode::ConfigInvalidValue))?;
    let value = change.value.filter(|_| !change.reset);
    if value.is_some_and(|number| !in_range(number, limit)) {
        return Err(CodedError::new(ErrorCode::ConfigInvalidValue));
    }
    Ok(Some(ConventionChange {
        key: limit.key.to_owned(),
        value: value.map(ConventionValue::Number),
    }))
}

/// The changes of the lists of allowed numbers and texts that `change` asks for.
///
/// # Errors
/// `CFG-101` for a list of a rule that has none, a list that is too long or an entry that is too
/// long.
fn allowed_changes(spec: &Spec, change: &ChangeInput) -> Result<Vec<ConventionChange>, CodedError> {
    let lists = [
        (CONVENTIONS_NUMBERS_KEY, &change.allowed_numbers),
        (CONVENTIONS_STRINGS_KEY, &change.allowed_strings),
    ];
    let mut changes = Vec::new();
    for (key, list) in lists {
        let Some(list) = list else { continue };
        let too_long = list.len() > CONVENTIONS_MAX_ALLOWED
            || list
                .iter()
                .any(|entry| entry.chars().count() > CONVENTIONS_MAX_ALLOWED_CHARS);
        if spec.code != ErrorCode::LiteralFound || too_long {
            return Err(CodedError::new(ErrorCode::ConfigInvalidValue));
        }
        let kept = list.iter().filter(|entry| !entry.is_empty()).cloned();
        changes.push(RuleLists::change(key, kept.collect()));
    }
    Ok(changes)
}

/// Whether `value` is a limit the screen offers: 1 up to the maximum of the rule.
fn in_range(value: u32, limit: &Limit) -> bool {
    (CONVENTIONS_MIN_LIMIT..=limit.max).contains(&value)
}

/// The lists of rule codes in the project file text itself.
fn lists_in(text: &str) -> RuleLists {
    ConfigLayer::parse(codeskimr_application::config::LayerSource::Project, text)
        .ok()
        .and_then(|layer| Config::resolve(&[layer]).ok())
        .map(|config| RuleLists {
            disabled: config.conventions.disabled_rules,
            warnings: config.conventions.warning_rules,
            notes: config.conventions.info_rules,
        })
        .unwrap_or_default()
}

/// Writes changes of the convention rules into the project file of a folder project.
pub struct ConventionsSet {
    pub(super) ports: Arc<ConventionsPorts>,
}

impl Command for ConventionsSet {
    type Input = SetInput;
    type Output = Saved;

    const DESCRIPTOR: CommandDescriptor = CommandDescriptor {
        id: CommandId::new(CONVENTIONS_SET),
        title_key: CONVENTIONS_SET_TITLE,
        description_key: CONVENTIONS_SET_DESCRIPTION,
        shortcut: None,
        read_only: false,
        permission: Permission::Manage,
    };

    /// # Errors
    /// - `AUTH-401` without the right to manage.
    /// - `PRJ-201` for an unknown project, `PRJ-101` for a Git project (it has no project file).
    /// - `CFG-101` for an unknown rule, a rule without a limit that gets one, or a value out of
    ///   range; `CFG-102` if the file is not TOML; `CFG-104` if it cannot be written.
    /// - `CFG-106` if the file changed since `conventions.rules` answered.
    fn execute(&self, request: Request<'_, Self>) -> Result<Saved, CodedError> {
        access::require(request.principal, Permission::Manage)?;
        let input = &request.input;
        if input.changes.len() > CONVENTIONS_MAX_RULES_PER_CALL {
            return Err(CodedError::new(ErrorCode::ConfigInvalidValue));
        }
        let (_, file) = folder_of(&self.ports, input.project)?;
        let saved = Saved {
            changed: input.changes.len(),
        };
        update_project_file(&file, |old| {
            require_version(old, input.file_version.as_deref())?;
            let changes = table_changes(input, lists_in(old))?;
            let text = with_conventions(old, &changes).map_err(CodedError::caused_by)?;
            Ok((text, saved))
        })
    }
}

/// The input of `conventions.preview`.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PreviewInput {
    /// Id of the project.
    pub project: u64,
    /// The rule whose limit changes.
    pub id: String,
    /// The limit to try; `None` for the default.
    pub value: Option<u32>,
}

/// The answer of `conventions.preview`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub struct Preview {
    /// Findings of the rule with the limit in effect.
    pub now: usize,
    /// Findings it would give with the limit asked for.
    pub then: usize,
}

/// The measure a finding of a limit rule is about, `None` for the other findings.
fn measure(finding: &Finding) -> Option<u32> {
    match finding.detail {
        Detail::TooLong { lines, .. } => Some(lines),
        Detail::Over { value, .. } => Some(value),
        Detail::Duplicate {
            similarity_percent, ..
        } => Some(similarity_percent),
        _ => None,
    }
}

/// How many findings of `code` a limit of `limit` leaves; a copy counts from the limit on, the
/// other measures above it.
fn count_at(findings: &[Finding], code: ErrorCode, limit: u32) -> usize {
    let duplicate = code == ErrorCode::DuplicateBlock;
    findings
        .iter()
        .filter(|finding| finding.code == code)
        .filter_map(measure)
        .filter(|value| {
            if duplicate {
                *value >= limit
            } else {
                *value > limit
            }
        })
        .count()
}

/// Counts the findings a changed limit would give.
pub struct ConventionsPreview {
    pub(super) ports: Arc<ConventionsPorts>,
}

impl ConventionsPreview {
    /// The findings of the rule `spec` now and with the limit `then`, from one run at the looser
    /// of the two limits.
    fn counts(
        &self,
        input: &PreviewInput,
        spec: &Spec,
        principal: codeskimr_domain::Principal,
    ) -> Result<Preview, CodedError> {
        let limit = spec
            .limit
            .as_ref()
            .ok_or_else(|| CodedError::new(ErrorCode::ConfigInvalidValue))?;
        if input.value.is_some_and(|value| !in_range(value, limit)) {
            return Err(CodedError::new(ErrorCode::ConfigInvalidValue));
        }
        let (folder, _) = folder_of(&self.ports, input.project)?;
        let context = (&self.ports.global, &self.ports.locations);
        let dir = std::path::Path::new(folder.as_str());
        let now = (limit.get)(&config_files::load(context.1, context.0, Some(dir))?.conventions);
        let default = Config::resolve(&[]).map_err(CodedError::caused_by)?;
        let then = input
            .value
            .unwrap_or_else(|| (limit.get)(&default.conventions));
        let _run = self.ports.running.begin(input.project)?;
        let checked = check_folder_with(&folder, &[], principal, context, |limits| {
            (limit.isolate)(limits);
            (limit.set)(limits, now.min(then));
            limits.disabled_rules.retain(|id| id != spec.code.id());
        })?;
        let findings = &checked.report.findings;
        Ok(Preview {
            now: count_at(findings, spec.code, now),
            then: count_at(findings, spec.code, then),
        })
    }
}

impl Command for ConventionsPreview {
    type Input = PreviewInput;
    type Output = Preview;

    const DESCRIPTOR: CommandDescriptor = CommandDescriptor {
        id: CommandId::new(CONVENTIONS_PREVIEW),
        title_key: CONVENTIONS_PREVIEW_TITLE,
        description_key: CONVENTIONS_PREVIEW_DESCRIPTION,
        shortcut: None,
        read_only: true,
        permission: Permission::ReadSource,
    };

    /// # Errors
    /// - `AUTH-401` without the right to read source.
    /// - `CFG-101` for an unknown rule or one without a limit.
    /// - `PRJ-304` if a check of the project is running already.
    /// - `PRJ-201` for an unknown project, `PRJ-101` for a Git project.
    fn execute(&self, request: Request<'_, Self>) -> Result<Preview, CodedError> {
        access::require(request.principal, Permission::ReadSource)?;
        let spec = spec(&request.input.id)?;
        self.counts(&request.input, spec, *request.principal)
    }
}
