//! The wiring of the four read commands of the editor (ADR 0261): their ports, and the check of one
//! file that `editor.file_findings` asks for. The commands themselves live in
//! `codeskimr_screens::editor_queries`.
//!
//! The key of an editor holds the right `read` only, and the check of the code rules reads source
//! files, which asks for `read_source`. The core therefore runs the check itself, as the local
//! owner, and hands the editor the findings only: rule, line, symbol and a sentence, never a line
//! of source (ADR 0261, decision 7).

use std::sync::Arc;

use codeskimr_application::config::Config;
use codeskimr_application::error::CodedError;
use codeskimr_application::ports::{CodeIndex, ProjectGroups, ProjectRepository, ReferencePlaces};
use codeskimr_application::registry::Registry;
use codeskimr_application::rules::{RuleKind, RulesChecks};
use codeskimr_application::test_reach::TestReach;
use codeskimr_cli::GlobalOptions;
use codeskimr_codes::ErrorCode;
use codeskimr_domain::{ProjectId, RelativePath};
use codeskimr_mcp::conventions_answer;
use codeskimr_screens::conventions_findings::split_findings;
use codeskimr_screens::editor_queries::EditorQueryPorts;
use codeskimr_screens::editor_queries::findings::EditorFileFindings;
use codeskimr_screens::editor_queries::findings::{FileChecks, RuleHit};
use codeskimr_screens::editor_queries::overview::EditorFileOverview;
use codeskimr_screens::editor_queries::projects::EditorProjects;
use codeskimr_screens::editor_queries::symbol_at::EditorSymbolAt;
use codeskimr_screens::register_editor_queries;
use codeskimr_server::CommandApi;
use codeskimr_storage::SqliteStore;
use serde_json::Value;

use crate::check::check_folder_with;
use crate::consts::RULE_ARROW;
use crate::freshness::FolderFreshness;
use crate::locations::Locations;
use crate::principal;
use crate::project_roots::ProjectRoots;
use crate::rules_check::StoredRules;
use crate::wiring::build_analysis;

/// Checks one file of a project for the editor.
struct FileCheck {
    projects: Arc<dyn ProjectRepository>,
    index: Arc<dyn CodeIndex>,
    rules: StoredRules,
    roots: ProjectRoots,
    global: GlobalOptions,
    locations: Locations,
}

impl FileChecks for FileCheck {
    fn convention_findings(
        &self,
        project: ProjectId,
        path: &RelativePath,
    ) -> Result<Vec<Value>, CodedError> {
        let project = self.projects.project(project)?;
        let root = self.roots.of_checked(&project)?;
        let files = self.roots.files_folder(&project)?;
        let context = (&self.global, &self.locations);
        let paths = [path.to_string()];
        let checked = check_folder_with(
            (&root, &files),
            &paths,
            principal::resolve(),
            context,
            |_| {},
        )?;
        let mut answer =
            conventions_answer(checked.report, u32::MAX, true).map_err(CodedError::caused_by)?;
        Ok(split_findings(&mut answer))
    }

    fn rule_violations(
        &self,
        project: ProjectId,
        path: &RelativePath,
    ) -> Result<Vec<RuleHit>, CodedError> {
        let project = self.projects.project(project)?;
        let Some(snapshot) = self.index.latest_snapshot(project.id)? else {
            return Ok(Vec::new());
        };
        let report = self.rules.check(&project, snapshot.id)?;
        let mut hits = Vec::new();
        for outcome in &report.outcomes {
            let code = if outcome.kind == RuleKind::Layers {
                ErrorCode::LayerViolation
            } else {
                ErrorCode::RuleViolation
            };
            for violation in &outcome.violations {
                let message = format!("{}{RULE_ARROW}{}", violation.from, violation.to);
                hits.extend(
                    violation
                        .places
                        .iter()
                        .filter(|place| place.path == *path)
                        .map(|place| RuleHit {
                            code: code.id(),
                            message: message.clone(),
                            line: place.span.start().line,
                            known: violation.old,
                        }),
                );
            }
        }
        Ok(hits)
    }
}

/// Registers the four read commands of the editor over the store.
///
/// # Errors
/// `PRS` failures if the language packs cannot be loaded, or a coded error if the registry refuses
/// a command.
pub(crate) fn register_editor_queries_over(
    registry: &mut Registry,
    catalog: &Arc<SqliteStore>,
    (config, global, locations): (&Config, &GlobalOptions, &Locations),
) -> Result<(), CodedError> {
    let discovery = build_analysis(config, locations)?.discovery;
    let roots = ProjectRoots::new(locations).with_groups(catalog.clone());
    let references: Arc<dyn ReferencePlaces> = catalog.clone();
    let checks = FileCheck {
        projects: catalog.clone(),
        index: catalog.clone(),
        rules: StoredRules::new(references, roots.clone()),
        roots,
        global: global.clone(),
        locations: locations.clone(),
    };
    let groups: Arc<dyn ProjectGroups> = catalog.clone();
    register_editor_queries(
        registry,
        EditorQueryPorts {
            catalog: catalog.clone(),
            projects: catalog.clone(),
            groups,
            index: catalog.clone(),
            statistics: catalog.clone(),
            usages: catalog.clone(),
            reach: Arc::new(TestReach::new(catalog.clone(), config)),
            annotations: catalog.clone(),
            freshness: FolderFreshness::shared(catalog, &discovery),
            checks: Arc::new(checks),
            test_names: config.conventions.test_folders.clone(),
            approximate: config.ui.approximate_languages.clone(),
        },
    )
}

/// Offers the four read commands of the editor in the API. The route lets an editor key reach them
/// because each carries the flag `EDITOR_KEY`.
///
/// # Errors
/// A coded error if the API refuses a command.
pub(crate) fn expose_editor_queries(api: &mut CommandApi) -> Result<(), CodedError> {
    api.expose::<EditorProjects>()?;
    api.expose::<EditorFileOverview>()?;
    api.expose::<EditorSymbolAt>()?;
    api.expose::<EditorFileFindings>()
}
