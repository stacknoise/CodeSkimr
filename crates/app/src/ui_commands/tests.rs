//! The commands of the project list through the same path the server takes.

use std::fs;
use std::path::Path;
use std::sync::Arc;

use codeskimr_application::events::EventBus;
use codeskimr_cli::GlobalOptions;
use codeskimr_codes::Coded;
use codeskimr_server::CommandApi;
use serde_json::{Value, json};
use tempfile::TempDir;

use std::num::NonZeroU32;

use codeskimr_application::ports::ProjectRepository;
use codeskimr_domain::{
    FolderPath, Layer, LayerName, Project, ProjectId, ProjectName, ProjectSource, QualifiedName,
};
use codeskimr_storage::SqliteStore;

use super::command_api;
use crate::locations::{Locations, UserConfig};
use crate::principal;
use crate::scan::open_on;
use crate::source_arg::classify;
use crate::wiring::Secrets;
use codeskimr_domain::ScanMode;

/// Name of the user configuration file a fixture may hold.
pub(crate) const USER_CONFIG_FILE: &str = "user-config.toml";

/// Where the store keeps one file per project, and how those files are named.
const PROJECT_FILES_FOLDER: &str = "projects";
const PROJECT_FILE_EXTENSION: &str = "db";
/// Bytes that are no database.
const BROKEN_PROJECT_BYTES: &[u8] = b"this is not a database";
const SOURCE: &str = "namespace Demo;\n\npublic class Calculator\n{\n    public int Add(int a, int b) { return a + b; }\n}\n";

pub(crate) struct Fixture {
    pub(crate) root: TempDir,
    pub(crate) locations: Locations,
    pub(crate) api: Arc<CommandApi>,
    pub(crate) secrets: Arc<Secrets>,
    pub(crate) events: EventBus,
}

impl Fixture {
    pub(crate) fn new() -> Self {
        Self::installed(None)
    }

    /// An installation whose UI folder holds `page` as the export page, or no UI folder at all.
    pub(crate) fn installed(page: Option<&str>) -> Self {
        Self::installed_with(page, None)
    }

    /// Like [`Fixture::installed`], with a user configuration file that holds `config`.
    pub(crate) fn installed_with(page: Option<&str>, config: Option<&str>) -> Self {
        let root = tempfile::tempdir().unwrap();
        fs::create_dir_all(root.path().join("app")).unwrap();
        fs::write(root.path().join("app/Calculator.cs"), SOURCE).unwrap();
        let ui = root.path().join("ui");
        if let Some(page) = page {
            fs::create_dir_all(ui.join("export")).unwrap();
            fs::write(ui.join("export/export.html"), page).unwrap();
        }
        let locations = Locations {
            data_dir: root.path().join("data"),
            languages_dir: Path::new(env!("CARGO_MANIFEST_DIR")).join("../../languages"),
            user_config: config.map(|text| {
                let path = root.path().join(USER_CONFIG_FILE);
                fs::write(&path, text).unwrap();
                UserConfig {
                    path,
                    required: true,
                }
            }),
            bases: Vec::new(),
            program_dir: None,
        };
        let global = GlobalOptions {
            overrides: vec![("ui.dir".to_owned(), format!("'{}'", ui.display()))],
            ..GlobalOptions::default()
        };
        let secrets = crate::memory_keystore::secrets();
        let events = EventBus::new();
        let api = command_api(&global, &locations, events.clone(), Arc::clone(&secrets)).unwrap();
        Self {
            root,
            locations,
            api: Arc::new(api),
            secrets,
            events,
        }
    }

    /// Gives the project these layers, through a second connection to the same database.
    fn set_layers(&self, project: u64, layers: &[(&str, &str)]) {
        let store = SqliteStore::open(&self.locations.database(), NonZeroU32::MIN).unwrap();
        let mut stored = store.project(ProjectId::new(project)).unwrap();
        stored.layers = layers
            .iter()
            .map(|(name, namespace)| Layer {
                may_use: None,
                name: LayerName::new(*name).unwrap(),
                namespaces: vec![QualifiedName::new(*namespace).unwrap()],
                level: None,
            })
            .collect();
        store.save_project(&stored).unwrap();
    }

    /// Registers the folder without scanning it, so the project has no snapshot.
    pub(super) fn register_unscanned(&self) -> u64 {
        let store = SqliteStore::open(&self.locations.database(), NonZeroU32::MIN).unwrap();
        let source = ProjectSource::Folder(FolderPath::new(self.folder()).unwrap());
        let project = Project {
            id: ProjectId::new(1),
            name: ProjectName::new("app").unwrap(),
            source,
            layers: Vec::new(),
        };
        store.save_project(&project).unwrap();
        project.id.get()
    }

    /// Registers a Git project with the id `id` that was never scanned.
    pub(crate) fn registered_git(&self, id: u64) {
        let store = codeskimr_storage::SqliteStore::open(
            &self.locations.database(),
            std::num::NonZeroU32::MIN,
        )
        .unwrap();
        let source = codeskimr_domain::ProjectSource::Git {
            url: codeskimr_domain::GitUrl::new("https://example.org/demo.git").unwrap(),
            branch: codeskimr_domain::BranchName::new("main").unwrap(),
            credential: None,
        };
        store
            .save_project(&codeskimr_domain::Project {
                id: codeskimr_domain::ProjectId::new(id),
                name: codeskimr_domain::ProjectName::new("remote").unwrap(),
                source,
                layers: Vec::new(),
            })
            .unwrap();
    }

    /// Makes the file of project `id` unreadable, so that every question of that project fails
    /// with a coded error while the other projects keep working. The project must be registered
    /// and its file must not be open yet.
    pub(crate) fn break_file_of(&self, id: u64) {
        let folder = self.locations.data_dir.join(PROJECT_FILES_FOLDER);
        fs::create_dir_all(&folder).unwrap();
        let file = folder
            .join(id.to_string())
            .with_extension(PROJECT_FILE_EXTENSION);
        fs::write(file, BROKEN_PROJECT_BYTES).unwrap();
        // A moved store folder must not turn the test into one that fails nothing.
        let store = SqliteStore::open(&self.locations.database(), NonZeroU32::MIN).unwrap();
        let read = codeskimr_application::ports::InstructionStore::list_instructions(
            &store,
            ProjectId::new(id),
        );
        assert!(read.is_err(), "the file of project {id} is still readable");
    }

    /// Registers and scans the demo project and returns its id.
    pub(crate) fn scanned(&self) -> u64 {
        let added = self
            .call("projects.add", json!({ "source": self.folder() }))
            .unwrap();
        added["project"].as_u64().unwrap()
    }

    /// The store of the fixture, with the Git history of project `id` switched on.
    pub(crate) fn store_with_history(&self, id: u64) -> SqliteStore {
        use codeskimr_application::ports::GitHistoryStore;
        use codeskimr_domain::GitHistorySettings;

        let store = SqliteStore::open(&self.locations.database(), NonZeroU32::MIN).unwrap();
        let settings = GitHistorySettings {
            enabled: true,
            ..GitHistorySettings::default()
        };
        store
            .store_git_settings(ProjectId::new(id), &settings)
            .unwrap();
        store
    }

    /// Registers the folder of the fixture as project `id` without scanning it.
    pub(crate) fn registered(&self, id: u64) {
        let store = SqliteStore::open(&self.locations.database(), NonZeroU32::MIN).unwrap();
        let project = Project {
            id: ProjectId::new(id),
            name: ProjectName::new("app").unwrap(),
            source: ProjectSource::Folder(FolderPath::new(self.folder()).unwrap()),
            layers: Vec::new(),
        };
        store.save_project(&project).unwrap();
    }

    pub(crate) fn folder(&self) -> String {
        self.root.path().join("app").to_string_lossy().into_owned()
    }

    pub(crate) fn call(&self, id: &str, input: Value) -> Result<Value, &'static str> {
        self.call_as(principal::resolve(), id, input)
    }

    /// The same call for another caller.
    pub(crate) fn call_as(
        &self,
        caller: codeskimr_domain::Principal,
        id: &str,
        input: Value,
    ) -> Result<Value, &'static str> {
        let runtime = tokio::runtime::Builder::new_current_thread()
            .build()
            .unwrap();
        runtime
            .block_on(self.api.run(caller, id, input))
            .map_err(|error| error.code().entry().id)
    }
}

/// Every command of the registry, in the order the API lists them.
const COMMAND_IDS: [&str; 232] = [
    "agent_setup.get",
    "alerts.dismiss",
    "alerts.dismiss_all",
    "alerts.list",
    "annotations.add_note",
    "annotations.add_task",
    "annotations.create",
    "annotations.delete",
    "annotations.list",
    "annotations.mark_critical",
    "annotations.summary",
    "annotations.update",
    "architecture.settings_get",
    "architecture.settings_set",
    "auth.me",
    "autostart.set",
    "autostart.status",
    "bridges.preview",
    "bridges.set",
    "bridges.show",
    "bridges.suggest",
    "code.highlight",
    "conventions.baseline",
    "conventions.baseline_edit",
    "conventions.baseline_entries",
    "conventions.check",
    "conventions.findings",
    "conventions.markdown",
    "conventions.preview",
    "conventions.rules",
    "conventions.sarif",
    "conventions.set",
    "credentials.delete",
    "credentials.list",
    "credentials.login_cancel",
    "credentials.login_list",
    "credentials.login_start",
    "credentials.set",
    "editor.file_findings",
    "editor.file_overview",
    "editor.projects",
    "editor.symbol_at",
    "editors.list",
    "editors.pairing_start",
    "editors.revoke",
    "explain_agents.delete",
    "explain_agents.get",
    "explain_agents.settings_get",
    "explain_agents.settings_set",
    "explain_ai.cache_clear",
    "explain_ai.key_delete",
    "explain_ai.key_set",
    "explain_ai.save",
    "explain_ai.status",
    "explorer.locate",
    "explorer.outline",
    "explorer.source",
    "explorer.symbol",
    "export.html",
    "git_history.blame",
    "git_history.clear",
    "git_history.coupling",
    "git_history.file",
    "git_history.get",
    "git_history.hotspots",
    "git_history.import",
    "git_history.knowledge",
    "git_history.knowledge_read",
    "git_history.set",
    "git_history.symbols",
    "git_history.ticket",
    "git_history.ticket_symbols",
    "git_history.tickets",
    "graph.files",
    "graph.layers",
    "graph.module_places",
    "graph.modules",
    "graph.possible_cycles",
    "instructions.approve",
    "instructions.decided",
    "instructions.delete",
    "instructions.export",
    "instructions.files",
    "instructions.for_place",
    "instructions.get",
    "instructions.import",
    "instructions.inherited",
    "instructions.limits",
    "instructions.list",
    "instructions.reject",
    "instructions.settings_get",
    "instructions.settings_set",
    "instructions.waiting",
    "instructions.write",
    "jobs.cancel",
    "jobs.clear",
    "jobs.list",
    "layers.get",
    "layers.set",
    "layers.suggest",
    "level2.revoke",
    "level2.status",
    "log.clear",
    "log.open_folder",
    "log.set_level",
    "log.status",
    "log.tail",
    "mcp_log.answer",
    "mcp_log.clear",
    "mcp_log.export",
    "mcp_log.list",
    "mcp_log.settings",
    "mcp_log.settings_set",
    "mcp_log.stats",
    "mcp_tools.app_get",
    "mcp_tools.app_set",
    "mcp_tools.project_get",
    "mcp_tools.project_reset",
    "mcp_tools.project_set",
    "patterns.find",
    "preferences.get",
    "preferences.set",
    "project_file.open",
    "projects.add",
    "projects.add_group",
    "projects.add_subs",
    "projects.adopt_repo_file",
    "projects.browse",
    "projects.browse_cancel",
    "projects.cancel",
    "projects.compact",
    "projects.database_sizes",
    "projects.folder_dialog",
    "projects.groups",
    "projects.list",
    "projects.pick_folder",
    "projects.remove",
    "projects.rename",
    "projects.rescan",
    "projects.set_credential",
    "projects.suggest_name",
    "projects.tools",
    "releases.clear",
    "releases.delete",
    "releases.list",
    "releases.name",
    "releases.suggest_name",
    "rename.preview",
    "retention.get",
    "retention.set_recent",
    "review.change_scope",
    "review.code_diff",
    "review.copy",
    "review.create",
    "review.delete",
    "review.get",
    "review.levels",
    "review.list",
    "review.object",
    "review.set_state",
    "review.withdraw",
    "rules.baseline_edit",
    "rules.baseline_entries",
    "rules.coverage",
    "rules.hold",
    "rules.possible",
    "rules.preview",
    "rules.set",
    "rules.show",
    "scans.ambiguous_places",
    "scans.compare",
    "scans.impact",
    "scans.impact_markdown",
    "scans.list",
    "scans.metrics",
    "scans.metrics_markdown",
    "scans.syntax_errors",
    "scope.get",
    "scope.inspect",
    "scope.set",
    "search.constants",
    "search.query",
    "search.similar",
    "settings.effective",
    "settings.list_preview",
    "snapshots.delete",
    "snapshots.delete_base",
    "snapshots.list",
    "snapshots.resolve_base",
    "snapshots.scan_base",
    "stats.change_coupling",
    "stats.code_map",
    "stats.drift",
    "stats.hotspot_series",
    "stats.hotspots",
    "stats.overview",
    "stats.ranking",
    "status.info",
    "symbols.compare",
    "symbols.explain",
    "symbols.explain_ai",
    "symbols.path",
    "symbols.path_reach",
    "symbols.review_ai_cancel",
    "symbols.review_ai_get",
    "symbols.review_ai_preview",
    "symbols.review_ai_start",
    "symbols.sequence",
    "symbols.trace",
    "tests.for_symbol",
    "tests.untested",
    "tools.indexers",
    "ui_settings.get",
    "ui_settings.set_indexer_memory",
    "ui_settings.set_value",
    "unused.keep",
    "unused.lift",
    "usages.code",
    "usages.query",
    "work.changes",
    "work.drop",
    "work.follow_get",
    "work.follow_set",
    "work.list",
    "work.plan",
    "work.plan_decide",
    "work.resume",
    "work.review",
    "work.seen",
    "work.since",
    "work.states",
    "work.task",
];

#[test]
fn the_commands_are_offered() {
    let fixture = Fixture::new();
    let ids: Vec<_> = fixture
        .api
        .list(&principal::resolve())
        .into_iter()
        .map(|info| info.id)
        .collect();
    assert_eq!(ids, COMMAND_IDS);
}

#[test]
fn the_indexers_are_listed_without_any_project() {
    let fixture = Fixture::new();
    let view = fixture.call("tools.indexers", Value::Null).unwrap();
    let tools: Vec<&str> = view["tools"]
        .as_array()
        .unwrap()
        .iter()
        .filter_map(|tool| tool["tool"].as_str())
        .collect();
    assert!(tools.contains(&"scip-dotnet"), "{tools:?}");
    assert!(view["checked_at"].is_i64());
}

#[test]
fn a_new_installation_has_no_projects() {
    let fixture = Fixture::new();
    assert_eq!(fixture.call("projects.list", Value::Null), Ok(json!([])));
}

#[test]
fn an_added_folder_is_scanned_and_listed_with_its_language() {
    let fixture = Fixture::new();
    let scanned = fixture
        .call("projects.add", json!({ "source": fixture.folder() }))
        .unwrap();
    assert_eq!(scanned["files"], 1);
    let list = fixture.call("projects.list", Value::Null).unwrap();
    let row = &list[0];
    assert_eq!(row["name"], "app");
    assert_eq!(row["kind"], "folder");
    assert_eq!(row["types"], 1);
    assert_eq!(row["scan"]["mode"], "full");
    assert_eq!(row["languages"][0]["language"], "csharp");
    assert_eq!(row["languages"][0]["tier"], "full");
    assert_eq!(row["languages"][0]["symbols"], scanned["symbols"]);
    assert_eq!(row["running"], false);
}

#[test]
fn adding_the_same_folder_again_keeps_one_project() {
    let fixture = Fixture::new();
    let input = json!({ "source": fixture.folder() });
    let first = fixture.call("projects.add", input.clone()).unwrap();
    let second = fixture.call("projects.add", input).unwrap();
    assert_eq!(first["project"], second["project"]);
    let list = fixture.call("projects.list", Value::Null).unwrap();
    assert_eq!(list.as_array().unwrap().len(), 1);
}

#[test]
fn a_relative_path_and_a_missing_folder_are_refused() {
    let fixture = Fixture::new();
    for source in ["app", "/does/not/exist"] {
        let result = fixture.call("projects.add", json!({ "source": source }));
        assert_eq!(result, Err("PRJ-101"), "{source}");
    }
}

#[test]
fn a_git_address_with_a_password_is_refused() {
    let fixture = Fixture::new();
    let result = fixture.call(
        "projects.add",
        json!({ "source": "https://user:secret@example.org/repo.git" }),
    );
    assert_eq!(result, Err("PRJ-101"));
}

#[test]
fn a_project_is_scanned_again_incrementally() {
    let fixture = Fixture::new();
    let scanned = fixture
        .call("projects.add", json!({ "source": fixture.folder() }))
        .unwrap();
    let again = fixture
        .call("projects.rescan", json!({ "project": scanned["project"] }))
        .unwrap();
    assert_eq!(again["project"], scanned["project"]);
    let list = fixture.call("projects.list", Value::Null).unwrap();
    assert_eq!(list[0]["scan"]["mode"], "incremental");
}

#[test]
fn a_project_is_scanned_completely_when_the_caller_asks_for_it() {
    let fixture = Fixture::new();
    let scanned = fixture
        .call("projects.add", json!({ "source": fixture.folder() }))
        .unwrap();
    fixture
        .call(
            "projects.rescan",
            json!({ "project": scanned["project"], "full": true }),
        )
        .unwrap();
    let list = fixture.call("projects.list", Value::Null).unwrap();
    assert_eq!(list[0]["scan"]["mode"], "full");
}

#[test]
fn a_scan_of_the_browser_says_why_level_2_did_not_start_and_stores_the_report() {
    let fixture = Fixture::new();
    let scanned = fixture
        .call("projects.add", json!({ "source": fixture.folder() }))
        .unwrap();
    // The switch is off in this configuration and nothing is confirmed.
    assert_eq!(
        scanned["level2"],
        json!({ "state": "not_started", "reason": "not_confirmed" })
    );
    let list = fixture.call("projects.list", Value::Null).unwrap();
    let report = &list[0]["report"];
    assert_eq!(report["last_scan"]["origin"], "browser");
    assert_eq!(report["last_scan"]["level"], "1");
    let languages = report["level2"]["languages"].as_array().unwrap();
    assert!(
        languages
            .iter()
            .all(|line| line["outcome"] == "skipped" && line["reason"] == "not_confirmed")
    );
}

#[test]
fn a_caller_that_asks_for_level_1_only_gets_no_attempt() {
    let fixture = Fixture::new();
    let scanned = fixture
        .call(
            "projects.add",
            json!({ "source": fixture.folder(), "level2": false }),
        )
        .unwrap();
    assert_eq!(
        scanned["level2"],
        json!({ "state": "not_requested", "reason": null })
    );
}

#[test]
fn a_client_without_the_right_to_run_indexers_is_told_so_and_level_1_is_stored() {
    let fixture = Fixture::new();
    let id = added(&fixture);
    let result = fixture
        .call_as(
            principal::remote_client(),
            "projects.rescan",
            json!({ "project": id }),
        )
        .unwrap();
    assert_eq!(
        result["level2"],
        json!({ "state": "not_started", "reason": "not_permitted" })
    );
    assert_eq!(result["project"], id);
}

#[test]
fn an_unknown_project_cannot_be_scanned() {
    let fixture = Fixture::new();
    let result = fixture.call("projects.rescan", json!({ "project": 99 }));
    assert_eq!(result, Err("PRJ-201"));
}

pub(crate) fn added(fixture: &Fixture) -> u64 {
    let scanned = fixture
        .call("projects.add", json!({ "source": fixture.folder() }))
        .unwrap();
    scanned["project"].as_u64().unwrap()
}

#[test]
fn the_outline_sorts_the_types_into_a_namespace() {
    let fixture = Fixture::new();
    let project = added(&fixture);
    let outline = fixture
        .call("explorer.outline", json!({ "project": project }))
        .unwrap();
    let namespace = &outline["layers"][0]["namespaces"][0];
    assert_eq!(namespace["name"], "Demo");
    assert_eq!(namespace["types"][0]["name"], "Calculator");
    assert_eq!(namespace["types"][0]["kind"], "class");
}

/// The answer of `explorer.symbol` for the first type of the outline.
fn shown_type(fixture: &Fixture, project: u64) -> serde_json::Value {
    let outline = fixture
        .call("explorer.outline", json!({ "project": project }))
        .unwrap();
    let id = outline["layers"][0]["namespaces"][0]["types"][0]["id"].clone();
    fixture
        .call(
            "explorer.symbol",
            json!({ "project": project, "symbol": id }),
        )
        .unwrap()
}

#[test]
fn a_symbol_comes_with_breadcrumb_and_members() {
    let fixture = Fixture::new();
    let project = added(&fixture);
    let shown = shown_type(&fixture, project);
    assert_eq!(shown["name"], "Calculator");
    assert_eq!(shown["first_line"], 3);
    assert_eq!(shown["members"][0]["name"], "Add");
    assert_eq!(shown["members"][0]["complexity"], 1.0);
    assert_eq!(shown["members"][0]["complexity_rating"], "good");
    assert_eq!(shown["breadcrumb"][1]["name"], "Demo");
    assert_eq!(shown["module"], "Demo");
    let member = fixture
        .call(
            "explorer.symbol",
            json!({ "project": project, "symbol": shown["members"][0]["id"] }),
        )
        .unwrap();
    assert_eq!(
        member["module"], "Demo",
        "a member sits in the module of its type"
    );
}

const NESTED: &str = "namespace Demo;\n\npublic class Outer\n{\n    public class Inner\n    {\n        public int Go() { return 1; }\n    }\n}\n";

/// The answer of `explorer.symbol` for `symbol`.
fn symbol_answer(fixture: &Fixture, project: u64, symbol: &Value) -> Value {
    fixture
        .call(
            "explorer.symbol",
            json!({ "project": project, "symbol": symbol }),
        )
        .unwrap()
}

#[test]
fn the_module_of_a_nested_type_and_of_its_members_is_the_namespace() {
    let fixture = Fixture::new();
    fs::write(fixture.root.path().join("app/Outer.cs"), NESTED).unwrap();
    let project = added(&fixture);
    let outline = fixture
        .call("explorer.outline", json!({ "project": project }))
        .unwrap();
    let types = outline["layers"][0]["namespaces"][0]["types"]
        .as_array()
        .unwrap();
    let outer = types.iter().find(|node| node["name"] == "Outer").unwrap();
    let outer = symbol_answer(&fixture, project, &outer["id"]);
    let inner = outer["members"]
        .as_array()
        .unwrap()
        .iter()
        .find(|member| member["name"] == "Inner")
        .expect("the nested type is a member of its outer type");
    let inner = symbol_answer(&fixture, project, &inner["id"]);
    assert_eq!(outer["module"], "Demo");
    assert_eq!(inner["module"], "Demo", "not Demo.Outer");
    let go = inner["members"][0]["id"].clone();
    assert_eq!(symbol_answer(&fixture, project, &go)["module"], "Demo");
}

#[test]
fn an_unknown_project_or_symbol_is_refused() {
    let fixture = Fixture::new();
    assert_eq!(
        fixture.call("explorer.outline", json!({ "project": 99 })),
        Err("PRJ-201")
    );
    let project = added(&fixture);
    assert_eq!(
        fixture.call(
            "explorer.symbol",
            json!({ "project": project, "symbol": 99999 })
        ),
        Err("MCP-202")
    );
}

#[test]
fn a_project_without_a_scan_has_an_empty_outline_and_no_symbols() {
    let fixture = Fixture::new();
    let project = fixture.register_unscanned();
    let outline = fixture
        .call("explorer.outline", json!({ "project": project }))
        .unwrap();
    assert_eq!(outline["snapshot"], Value::Null);
    assert_eq!(outline["layers"], json!([]));
    assert_eq!(
        fixture.call(
            "explorer.symbol",
            json!({ "project": project, "symbol": 1 })
        ),
        Err("MCP-203")
    );
}

#[test]
fn layers_come_first_and_types_of_no_layer_last() {
    let fixture = Fixture::new();
    let project = added(&fixture);
    fixture.set_layers(project, &[("Core", "Demo"), ("Other", "Nowhere")]);
    let outline = fixture
        .call("explorer.outline", json!({ "project": project }))
        .unwrap();
    assert_eq!(outline["layers"].as_array().unwrap().len(), 2);
    assert_eq!(outline["layers"][0]["name"], "Core");
    assert_eq!(outline["layers"][1]["namespaces"], json!([]));

    fixture.set_layers(project, &[("Other", "Nowhere")]);
    let outline = fixture
        .call("explorer.outline", json!({ "project": project }))
        .unwrap();
    assert_eq!(outline["layers"][1]["name"], "");
    assert_eq!(
        outline["layers"][1]["namespaces"][0]["types"][0]["name"],
        "Calculator"
    );
}

#[test]
fn a_symbol_names_the_layer_that_owns_it() {
    let fixture = Fixture::new();
    let project = added(&fixture);
    assert!(shown_type(&fixture, project)["layer"].is_null());
    fixture.set_layers(project, &[("Core", "Demo")]);
    assert_eq!(shown_type(&fixture, project)["layer"], "Core");
}

#[test]
fn the_outline_names_the_limits_behind_the_colours() {
    let fixture = Fixture::new();
    let project = added(&fixture);
    let outline = fixture
        .call("explorer.outline", json!({ "project": project }))
        .unwrap();
    assert_eq!(outline["thresholds"]["complexity_good_max"], 5);
    assert_eq!(outline["thresholds"]["maintainability_medium_min"], 35);
}

/// Runs a command as `who`, as the API does after it has resolved the caller; the registered
/// error id of a refusal comes back as the error.
pub(super) fn run_as(
    fixture: &Fixture,
    who: codeskimr_domain::Principal,
    id: &str,
    input: Value,
) -> Result<Value, &'static str> {
    let runtime = tokio::runtime::Builder::new_current_thread()
        .build()
        .unwrap();
    runtime
        .block_on(fixture.api.run(who, id, input))
        .map_err(|error| error.code().entry().id)
}

/// Writes `source` as `Checkout.cs`, scans the project and returns the input of a usages query
/// for `Calculator.Add`.
fn add_usages_input(fixture: &Fixture, source: &str, way: &str, depth: u32) -> Value {
    fs::write(fixture.root.path().join("app/Checkout.cs"), source).unwrap();
    let project = added(fixture);
    let add = member_id(fixture, project, "Add");
    json!({ "project": project, "symbol": add, "way": way, "depth": depth, "include_tests": true })
}

#[test]
fn a_token_without_the_read_right_is_refused() {
    let fixture = Fixture::new();
    let project = added(&fixture);
    let nobody = principal::nobody();
    for id in [
        "explorer.outline",
        "explorer.source",
        "explorer.symbol",
        "graph.files",
        "graph.layers",
        "graph.module_places",
        "graph.modules",
        "patterns.find",
        "search.constants",
        "search.query",
        "search.similar",
        "stats.change_coupling",
        "stats.code_map",
        "stats.drift",
        "stats.hotspot_series",
        "stats.hotspots",
        "stats.overview",
        "stats.ranking",
        "status.info",
        "tests.for_symbol",
        "tests.untested",
        "usages.code",
        "usages.query",
    ] {
        let refused = run_as(
            &fixture,
            nobody,
            id,
            json!({ "project": project, "symbol": 1 }),
        );
        assert_eq!(refused.unwrap_err(), "AUTH-401", "{id}");
    }
}

#[test]
fn a_caller_who_may_read_but_not_read_source_gets_no_code() {
    let fixture = Fixture::new();
    let input = add_usages_input(&fixture, CALLER, "both", 2);
    let run = |id: &str| run_as(&fixture, principal::reader(), id, input.clone());
    // The index is open to the reader, the lines of code are not.
    assert!(run("usages.query").is_ok());
    assert_eq!(run("usages.code").unwrap_err(), "AUTH-401");
    assert_eq!(run("explorer.source").unwrap_err(), "AUTH-401");
}

#[test]
fn the_export_and_the_credential_names_need_read_source_like_the_source_text() {
    let fixture = Fixture::new();
    for (id, input) in [
        ("export.html", json!({ "project": 1 })),
        ("credentials.list", Value::Null),
    ] {
        let refused = run_as(&fixture, principal::reader(), id, input);
        assert_eq!(refused.unwrap_err(), "AUTH-401", "{id}");
    }
}

#[test]
fn several_hits_in_one_file_get_their_lines_from_one_read() {
    let fixture = Fixture::new();
    let twice = CALLER.replace(
        "        return calculator.Add(1, 2);\n",
        "        var one = calculator.Add(1, 2);\n        return calculator.Add(one, 3);\n",
    );
    let input = add_usages_input(&fixture, &twice, "incoming", 1);
    let code = fixture.call("usages.code", input).unwrap();
    let texts: Vec<&str> = code["lines"]
        .as_array()
        .unwrap()
        .iter()
        .map(|line| line["text"].as_str().unwrap())
        .collect();
    assert_eq!(
        texts,
        [
            "var one = calculator.Add(1, 2);",
            "return calculator.Add(one, 3);"
        ]
    );
}

#[test]
fn the_search_finds_a_member_by_a_part_of_its_name_and_names_its_type() {
    let fixture = Fixture::new();
    let project = added(&fixture);
    let found = fixture
        .call(
            "search.query",
            json!({ "project": project, "query": "add" }),
        )
        .unwrap();
    assert!(found["snapshot"].is_u64());
    assert!(found["entries"].as_u64().unwrap() >= 2);
    let hit = &found["hits"][0];
    assert_eq!(hit["name"], "Add");
    assert_eq!(hit["kind"], "method");
    assert_eq!(hit["path"], "Calculator.cs");
    assert!(hit["parent"].is_u64());
    let kinds: Vec<_> = fixture
        .call(
            "search.query",
            json!({ "project": project, "query": "calc" }),
        )
        .unwrap()["hits"]
        .as_array()
        .unwrap()
        .iter()
        .map(|hit| hit["kind"].clone())
        .collect();
    assert!(kinds.contains(&json!("class")));
}

#[test]
fn the_search_finds_a_member_by_its_owner_and_name() {
    let fixture = Fixture::new();
    let project = added(&fixture);
    let names_of = |query: &str| -> Vec<serde_json::Value> {
        fixture
            .call(
                "search.query",
                json!({ "project": project, "query": query }),
            )
            .unwrap()["hits"]
            .as_array()
            .unwrap()
            .iter()
            .map(|hit| hit["qualified_name"].clone())
            .collect()
    };
    assert_eq!(
        names_of("Calculator.Add"),
        vec![json!("Demo.Calculator.Add")]
    );
    assert_eq!(names_of("Other.Add"), Vec::<serde_json::Value>::new());
}

#[test]
fn the_search_keeps_only_the_symbols_of_the_kind_it_is_asked_for() {
    let fixture = Fixture::new();
    let project = added(&fixture);
    let kinds_of = |kind: &str| -> Vec<serde_json::Value> {
        fixture
            .call(
                "search.query",
                json!({ "project": project, "query": "a", "kind": kind }),
            )
            .unwrap()["hits"]
            .as_array()
            .unwrap()
            .iter()
            .map(|hit| hit["kind"].clone())
            .collect()
    };
    assert_eq!(kinds_of("method"), vec![json!("method")]);
    assert_eq!(kinds_of("constant"), Vec::<serde_json::Value>::new());
}

#[test]
fn the_search_finds_the_files_whose_path_matches_and_names_their_first_type() {
    let fixture = Fixture::new();
    let project = added(&fixture);
    let found = fixture
        .call(
            "search.query",
            json!({ "project": project, "query": "calcu" }),
        )
        .unwrap();
    let file = &found["files"][0];
    assert_eq!(file["path"], "Calculator.cs");
    assert_eq!(file["first_type"], type_id(&fixture, project));
    assert!(file["loc"].as_u64().unwrap() > 0);
    assert_eq!(file["project"], project);
    let none = fixture
        .call(
            "search.query",
            json!({ "project": project, "query": "zzz" }),
        )
        .unwrap();
    assert_eq!(none["files"], json!([]));
}

#[test]
fn a_search_over_all_projects_names_the_project_of_every_hit_and_skips_unscanned_ones() {
    let fixture = Fixture::new();
    let project = added(&fixture);
    fixture.register_unscanned();
    let found = fixture
        .call(
            "search.query",
            json!({ "project": 0, "query": "add", "all_projects": true }),
        )
        .unwrap();
    let hit = &found["hits"][0];
    assert_eq!(hit["name"], "Add");
    assert_eq!(hit["project"], project);
    assert_ne!(hit["project_name"].as_str().unwrap(), "");
    let own = fixture
        .call(
            "search.query",
            json!({ "project": project, "query": "add" }),
        )
        .unwrap();
    assert_eq!(own["hits"], found["hits"]);
}

#[test]
fn the_search_of_a_project_without_a_scan_or_without_text_is_empty() {
    let fixture = Fixture::new();
    let project = fixture.register_unscanned();
    let found = fixture
        .call("search.query", json!({ "project": project, "query": "a" }))
        .unwrap();
    assert_eq!(
        found,
        json!({ "snapshot": null, "entries": null, "hits": [], "files": [] })
    );
    let scanned = added(&fixture);
    let blank = fixture
        .call("search.query", json!({ "project": scanned, "query": "" }))
        .unwrap();
    assert_eq!(blank["hits"], json!([]));
    assert_eq!(
        fixture.call("search.query", json!({ "project": 99, "query": "a" })),
        Err("PRJ-201")
    );
}

#[test]
fn the_status_reports_the_memory_of_the_program() {
    let fixture = Fixture::new();
    let status = fixture.call("status.info", Value::Null).unwrap();
    assert!(status["memory_mb"].as_u64().unwrap() > 0);
    assert!(status.get("startup_ms").is_some());
    assert!(status["workers"].as_u64().unwrap() >= 1);
    assert_eq!(status["version"], env!("CARGO_PKG_VERSION"));
    assert_eq!(status["budgets"]["cold_start"], 300);
    assert_eq!(status["budgets"]["incremental_rescan"], 300);
}

#[test]
fn cancelling_without_a_running_scan_says_so() {
    let fixture = Fixture::new();
    let project = added(&fixture);
    assert_eq!(
        fixture.call("projects.cancel", json!({ "project": project })),
        Ok(json!({ "cancelled": false }))
    );
}

#[test]
fn a_cancelled_scan_ends_with_its_own_code_and_writes_no_snapshot() {
    let fixture = Fixture::new();
    let spec = classify(&fixture.folder(), None).unwrap();
    let session = open_on(
        principal::resolve(),
        spec,
        &GlobalOptions::default(),
        &fixture.locations,
        (EventBus::new(), &fixture.secrets),
    )
    .unwrap();
    let result = session.scan_with(ScanMode::Full, |token| token.cancel());
    assert_eq!(result.unwrap_err().code().entry().id, "PRJ-303");
    let rows = fixture.call("projects.list", Value::Null).unwrap();
    assert_eq!(rows[0]["scan"], Value::Null);
}

pub(super) fn type_id(fixture: &Fixture, project: u64) -> Value {
    fixture
        .call("explorer.outline", json!({ "project": project }))
        .unwrap()["layers"][0]["namespaces"][0]["types"][0]["id"]
        .clone()
}

#[test]
fn the_source_of_a_type_and_of_a_member_comes_from_the_project_folder() {
    let fixture = Fixture::new();
    let project = added(&fixture);
    let id = type_id(&fixture, project);
    let shown = fixture
        .call(
            "explorer.source",
            json!({ "project": project, "symbol": id }),
        )
        .unwrap();
    assert_eq!(shown["available"], true);
    assert_eq!(shown["path"], "Calculator.cs");
    assert_eq!(shown["first_line"], 3);
    assert_eq!(shown["lines"][0], "public class Calculator");
    assert_eq!(shown["lines"].as_array().unwrap().len(), 4);
    assert_eq!(shown["truncated"], false);
    let tokens = shown["tokens"].as_array().unwrap();
    assert!(tokens.iter().any(|token| token["line"] == 0
        && token["start"] == 0
        && token["end"] == 6
        && token["class"] == "keyword"));
    let member = fixture
        .call(
            "explorer.symbol",
            json!({ "project": project, "symbol": id }),
        )
        .unwrap()["members"][0]["id"]
        .clone();
    let line = fixture
        .call(
            "explorer.source",
            json!({ "project": project, "symbol": member }),
        )
        .unwrap();
    assert_eq!(
        line["lines"],
        json!(["    public int Add(int a, int b) { return a + b; }"])
    );
}

/// Turns the scanned folder project `id` into a Git project whose clone is a copy of the folder,
/// or into one without a clone when `clone` is false.
fn made_git_project(fixture: &Fixture, id: u64, clone: bool) {
    let store = SqliteStore::open(&fixture.locations.database(), NonZeroU32::MIN).unwrap();
    let url = codeskimr_domain::GitUrl::new("https://example.org/demo.git").unwrap();
    let branch = codeskimr_domain::BranchName::new("main").unwrap();
    if clone {
        let target = codeskimr_source::GitCache::new(fixture.locations.git_cache())
            .checkout_dir(&url, &branch);
        fs::create_dir_all(&target).unwrap();
        for entry in fs::read_dir(fixture.folder()).unwrap() {
            let entry = entry.unwrap();
            fs::copy(entry.path(), target.join(entry.file_name())).unwrap();
        }
    }
    let project = Project {
        id: ProjectId::new(id),
        name: ProjectName::new("app").unwrap(),
        source: ProjectSource::Git {
            url,
            branch,
            credential: None,
        },
        layers: Vec::new(),
    };
    store.save_project(&project).unwrap();
}

#[test]
fn the_source_of_a_git_project_comes_from_its_clone() {
    let fixture = Fixture::new();
    let project = added(&fixture);
    let id = type_id(&fixture, project);
    made_git_project(&fixture, project, true);
    let shown = fixture
        .call(
            "explorer.source",
            json!({ "project": project, "symbol": id }),
        )
        .unwrap();
    assert_eq!(shown["available"], true);
    assert_eq!(shown["lines"][0], "public class Calculator");
    assert_eq!(shown["stale"], false);
}

#[test]
fn a_git_project_without_a_clone_has_no_source_to_show() {
    let fixture = Fixture::new();
    let project = added(&fixture);
    let id = type_id(&fixture, project);
    made_git_project(&fixture, project, false);
    let shown = fixture
        .call(
            "explorer.source",
            json!({ "project": project, "symbol": id }),
        )
        .unwrap();
    assert_eq!(shown["available"], false);
    assert_eq!(shown["lines"], json!([]));
}

#[test]
fn short_pieces_of_code_are_coloured_by_the_language_of_their_file() {
    let fixture = Fixture::new();
    let shown = fixture
        .call(
            "code.highlight",
            json!({ "pieces": [
                { "path": "Calculator.cs", "text": "public int Add(int a, int b)" },
                { "path": "notes.unknownext", "text": "public int Add" },
                { "path": "../escape", "text": "public int Add" },
            ] }),
        )
        .unwrap();
    let pieces = shown["pieces"].as_array().unwrap();
    assert_eq!(pieces.len(), 3);
    assert!(
        pieces[0]["tokens"]
            .as_array()
            .unwrap()
            .iter()
            .any(|token| token["line"] == 0
                && token["start"] == 0
                && token["end"] == 6
                && token["class"] == "keyword")
    );
    assert_eq!(pieces[1]["tokens"], json!([]));
    assert_eq!(pieces[2]["tokens"], json!([]));
}

#[test]
fn code_highlight_colours_only_what_its_limits_allow() {
    let fixture = Fixture::new();
    let piece = |text: &str| json!({ "path": "Calculator.cs", "text": text });
    let mut pieces: Vec<Value> = (0..201).map(|_| piece("public int Add")).collect();
    pieces.push(piece(&"public ".repeat(100)));
    let shown = fixture
        .call("code.highlight", json!({ "pieces": pieces }))
        .unwrap();
    let out = shown["pieces"].as_array().unwrap();
    assert_ne!(out[199]["tokens"], json!([]));
    assert_eq!(out[200]["tokens"], json!([]));
    assert_eq!(out[201]["tokens"], json!([]));
    let exact = "a".repeat(593);
    let long = "a".repeat(594);
    let pieces =
        json!({ "pieces": [piece(&format!("public {exact}")), piece(&format!("public {long}"))] });
    let shown = fixture.call("code.highlight", pieces).unwrap();
    assert_eq!(shown["pieces"][1]["tokens"], json!([]));
    assert!(
        fixture
            .call("code.highlight", json!({ "pieces": [], "extra": 1 }))
            .is_err()
    );
}

#[test]
fn the_web_batch_size_is_the_limit_of_code_highlight() {
    let consts = include_str!("../../../../web/src/shared/code/consts.ts");
    let batch = consts
        .lines()
        .find_map(|line| line.strip_prefix("export const HIGHLIGHT_BATCH = "))
        .map(|rest| rest.trim_end_matches(';').parse::<usize>().unwrap());
    assert_eq!(batch, Some(super::consts::HIGHLIGHT_MAX_PIECES));
}

#[test]
fn the_source_is_refused_for_an_unknown_symbol_a_missing_scan_and_a_vanished_file() {
    let fixture = Fixture::new();
    let project = added(&fixture);
    assert_eq!(
        fixture.call(
            "explorer.source",
            json!({ "project": project, "symbol": 99999 })
        ),
        Err("MCP-202")
    );
    let id = type_id(&fixture, project);
    fs::remove_file(fixture.root.path().join("app/Calculator.cs")).unwrap();
    assert_eq!(
        fixture.call(
            "explorer.source",
            json!({ "project": project, "symbol": id })
        ),
        Err("SRC-201")
    );
}

#[test]
fn a_declaration_of_more_than_four_hundred_lines_is_returned_whole() {
    let fixture = Fixture::new();
    let method = "    public int M() => 1;\n";
    let body = method.repeat(600);
    let text = format!("namespace Demo;\n\npublic class Calculator\n{{\n{body}}}\n");
    fs::write(fixture.root.path().join("app/Calculator.cs"), text).unwrap();
    let project = added(&fixture);
    let id = type_id(&fixture, project);
    let shown = fixture
        .call(
            "explorer.source",
            json!({ "project": project, "symbol": id }),
        )
        .unwrap();
    assert_eq!(shown["lines"].as_array().unwrap().len(), 603);
    assert_eq!(shown["truncated"], false);
}

#[test]
fn the_source_of_a_project_without_a_scan_is_refused() {
    let fixture = Fixture::new();
    let project = fixture.register_unscanned();
    assert_eq!(
        fixture.call(
            "explorer.source",
            json!({ "project": project, "symbol": 1 })
        ),
        Err("MCP-203")
    );
}

const CALLER: &str = "namespace Demo;\n\npublic class Checkout\n{\n    public int Total(Calculator calculator)\n    {\n        return calculator.Add(1, 2);\n    }\n}\n";

pub(crate) fn member_id(fixture: &Fixture, project: u64, name: &str) -> Value {
    let id = type_id(fixture, project);
    fixture
        .call(
            "explorer.symbol",
            json!({ "project": project, "symbol": id }),
        )
        .unwrap()["members"]
        .as_array()
        .unwrap()
        .iter()
        .find(|member| member["name"] == name)
        .unwrap()["id"]
        .clone()
}

fn usages_of_add(fixture: &Fixture, project: u64, way: &str) -> Value {
    let add = member_id(fixture, project, "Add");
    fixture
        .call(
            "usages.query",
            json!({ "project": project, "symbol": add, "way": way, "depth": 2, "include_tests": true }),
        )
        .unwrap()
}

/// The usages answer for `Add` in a project where `Checkout.Total` calls it.
fn answer_with_caller() -> Value {
    let fixture = Fixture::new();
    fs::write(fixture.root.path().join("app/Checkout.cs"), CALLER).unwrap();
    let project = added(&fixture);
    usages_of_add(&fixture, project, "both")
}

#[test]
fn the_usages_of_a_method_name_the_caller_and_mark_every_hit_unchecked() {
    let answer = answer_with_caller();
    let hits = answer["incoming"]["hits"].as_array().unwrap();
    assert_eq!(hits.len(), 1);
    assert!(
        hits[0]["from"]["qualified_name"]
            .as_str()
            .unwrap()
            .ends_with("Checkout.Total")
    );
    assert_eq!(hits[0]["kind"], "call");
    assert_eq!(hits[0]["line"], 7);
    assert_eq!(hits[0]["verified"], false);
    assert_eq!(answer["summary"]["places"], 1);
    assert_eq!(answer["summary"]["unchecked"], 1);
    assert_eq!(answer["summary"]["verified"], 0);
    assert_eq!(answer["level2"], "unavailable");
    assert_eq!(answer["impact"]["total"], 1);
    assert_eq!(answer["impact"]["public_interfaces"], 1);
    assert_eq!(answer["summary"]["probable"], 0);
    assert_eq!(answer["summary"]["files"], 1);
    assert_eq!(answer["outgoing"]["total"], 0);
}

#[test]
fn the_code_of_a_hit_is_the_trimmed_line_from_the_project_folder() {
    let fixture = Fixture::new();
    let input = add_usages_input(&fixture, CALLER, "both", 2);
    let code = fixture.call("usages.code", input.clone()).unwrap();
    assert_eq!(code["available"], true);
    assert_eq!(
        code["lines"],
        json!([{ "path": "Checkout.cs", "line": 7, "text": "return calculator.Add(1, 2);" }])
    );
    fs::remove_file(fixture.root.path().join("app/Checkout.cs")).unwrap();
    let gone = fixture.call("usages.code", input).unwrap();
    assert_eq!(gone["lines"], json!([]));
}

#[test]
fn the_code_of_hits_is_refused_for_a_missing_scan() {
    let fixture = Fixture::new();
    let project = fixture.register_unscanned();
    let input = json!({ "project": project, "symbol": 1, "way": "both", "depth": 2, "include_tests": true });
    assert_eq!(fixture.call("usages.code", input), Err("MCP-203"));
}

#[test]
fn the_impact_counts_unchecked_symbols_apart() {
    let answer = answer_with_caller();
    assert_eq!(answer["impact"]["verified"], 0);
    assert_eq!(answer["impact"]["unchecked"], 1);
}

#[test]
fn a_direction_leaves_out_the_other_walk() {
    let fixture = Fixture::new();
    fs::write(fixture.root.path().join("app/Checkout.cs"), CALLER).unwrap();
    let project = added(&fixture);
    let upward = usages_of_add(&fixture, project, "incoming");
    assert_eq!(upward["outgoing"], Value::Null);
    let downward = usages_of_add(&fixture, project, "outgoing");
    assert_eq!(downward["incoming"], Value::Null);
    assert_eq!(downward["summary"]["places"], 1);
}

#[test]
fn the_usages_of_an_unknown_symbol_or_a_project_without_a_scan_are_refused() {
    let fixture = Fixture::new();
    let project = added(&fixture);
    let input = |project: u64, symbol: u64| json!({ "project": project, "symbol": symbol, "way": "both", "depth": 0, "include_tests": false });
    assert_eq!(
        fixture.call("usages.query", input(project, 999_999)),
        Err("MCP-202")
    );
    let unscanned = Fixture::new();
    let id = unscanned.register_unscanned();
    assert_eq!(unscanned.call("usages.query", input(id, 1)), Err("MCP-203"));
}

const LAYERED_UI: &str = "using Demo.Core;\n\nnamespace Demo.Ui;\n\npublic class Screen\n{\n    public int Show() { Engine engine = new Engine(); return engine.Run(); }\n}\n";
const LAYERED_CORE: &str =
    "namespace Demo.Core;\n\npublic class Engine\n{\n    public int Run() { return 1; }\n}\n";
const LAYER_RULES: &str = "[[layers]]\nname = \"ui\"\nnamespaces = [\"Demo.Ui\"]\n\n[[layers]]\nname = \"core\"\nnamespaces = [\"Demo.Core\"]\n";

/// A layered two-project fixture and the answer of `graph.layers` with the given extra input.
fn layered_graph(extra: &serde_json::Value) -> serde_json::Value {
    layered_graph_with(LAYER_RULES, extra)
}

/// Like [`layered_graph`], with the layers of the project file given.
fn layered_graph_with(rules: &str, extra: &serde_json::Value) -> serde_json::Value {
    let fixture = Fixture::new();
    let app = fixture.root.path().join("app");
    fs::write(app.join("Screen.cs"), LAYERED_UI).unwrap();
    fs::write(app.join("Engine.cs"), LAYERED_CORE).unwrap();
    fs::write(app.join(".codeskimr.toml"), rules).unwrap();
    let mut input = json!({ "project": added(&fixture) });
    input
        .as_object_mut()
        .unwrap()
        .extend(extra.as_object().unwrap().clone());
    fixture.call("graph.layers", input).unwrap()
}

/// The layers of the fixture with `core` in the side lane.
const SIDE_LAYER_RULES: &str = "[[layers]]\nname = \"ui\"\nnamespaces = [\"Demo.Ui\"]\n\n[[layers]]\nname = \"core\"\nnamespaces = [\"Demo.Core\"]\nlevel = \"side\"\n";

#[test]
fn the_links_to_a_layer_of_the_side_lane_end_at_its_box_in_the_column() {
    let graph = layered_graph_with(SIDE_LAYER_RULES, &json!({}));
    let boxes = graph["boxes"].as_array().unwrap();
    let find = |name: &str| {
        let found: Vec<_> = boxes.iter().filter(|one| one["name"] == name).collect();
        assert_eq!(found.len(), 1, "one box named {name}");
        found[0]
    };
    let (ui, core) = (find("ui"), find("core"));
    let links = graph["links"].as_array().unwrap();
    assert!(
        links
            .iter()
            .any(|link| link["from"] == "ui" && link["to"] == "core")
    );
    for link in links {
        find(link["from"].as_str().unwrap());
        find(link["to"].as_str().unwrap());
    }
    let ui_right = ui["x"].as_u64().unwrap() + ui["width"].as_u64().unwrap();
    assert!(
        core["x"].as_u64().unwrap() >= ui_right,
        "the lane is a column beside the rows"
    );
}

#[test]
fn the_graph_places_the_declared_layers_top_down_with_their_dependencies() {
    let graph = layered_graph(&json!({}));
    assert!(graph["snapshot"].is_u64());
    let boxes = graph["boxes"].as_array().unwrap();
    let names: Vec<_> = boxes.iter().map(|b| b["name"].as_str().unwrap()).collect();
    assert_eq!(names, ["ui", "core"]);
    assert!(boxes[0]["y"].as_u64() < boxes[1]["y"].as_u64());
    assert_eq!(boxes[0]["width"], 160);
    assert!(graph["width"].as_u64() >= boxes[0]["width"].as_u64());
    assert!(graph["height"].as_u64() > boxes[1]["y"].as_u64());
}

#[test]
fn the_layer_map_has_a_band_behind_every_layer_row() {
    let graph = layered_graph(&json!({}));
    let bands = graph["bands"].as_array().unwrap();
    let names: Vec<_> = bands.iter().map(|b| b["name"].as_str().unwrap()).collect();
    assert_eq!(names, ["ui", "core"]);
    let boxes = graph["boxes"].as_array().unwrap();
    assert!(bands[0]["y"].as_u64() <= boxes[0]["y"].as_u64());
    assert!(bands[0]["height"].as_u64() > boxes[0]["height"].as_u64());
    let end =
        |band: &serde_json::Value| band["y"].as_u64().unwrap() + band["height"].as_u64().unwrap();
    assert!(end(&bands[0]) <= bands[1]["y"].as_u64().unwrap());
    assert!(end(&bands[1]) <= graph["height"].as_u64().unwrap());
}

#[test]
fn the_namespace_level_puts_one_namespace_in_the_middle_with_its_neighbours() {
    let graph = layered_graph(&json!({ "level": "namespaces" }));
    let boxes = graph["boxes"].as_array().unwrap();
    let found: Vec<_> = boxes
        .iter()
        .map(|b| (b["name"].as_str().unwrap(), b["types"].as_u64().unwrap()))
        .collect();
    let typed = |suffix: &str| found.iter().find(|(name, _)| name.ends_with(suffix));
    assert_eq!(typed("Demo.Core").map(|found| found.1), Some(1));
    assert_eq!(typed("Demo.Ui").map(|found| found.1), Some(1));
    assert!(found.iter().all(|(_, types)| *types > 0));
    assert!(
        boxes
            .iter()
            .all(|b| !b["label"].as_str().unwrap().is_empty())
    );
    assert!(graph["focus"]["name"].is_string());
    assert!(graph["focus"]["symbol"].is_null());
    let links = graph["links"].as_array().unwrap();
    assert_eq!(links.len(), 1);
    assert!(links[0]["from"].as_str().unwrap().ends_with("Demo.Ui"));
    assert!(links[0]["to"].as_str().unwrap().ends_with("Demo.Core"));
}

#[test]
fn the_namespace_in_the_middle_can_be_chosen_and_its_neighbours_sit_above_and_below() {
    let ui = layered_graph(&json!({ "level": "namespaces", "namespace": "Demo.Ui" }));
    let core = layered_graph(&json!({ "level": "namespaces", "namespace": "Demo.Core" }));
    let row_of = |graph: &serde_json::Value, suffix: &str| {
        graph["boxes"]
            .as_array()
            .unwrap()
            .iter()
            .find(|b| b["name"].as_str().unwrap().ends_with(suffix))
            .map(|b| b["rank"].as_u64().unwrap())
    };
    assert!(ui["focus"]["name"].as_str().unwrap().ends_with("Demo.Ui"));
    assert!(row_of(&ui, "Demo.Ui") < row_of(&ui, "Demo.Core"));
    assert!(
        core["focus"]["name"]
            .as_str()
            .unwrap()
            .ends_with("Demo.Core")
    );
    assert!(row_of(&core, "Demo.Core") > row_of(&core, "Demo.Ui"));
    assert_eq!(core["bands"].as_array().unwrap().len(), 0);
}

#[test]
fn a_depth_merges_the_namespaces_and_leaves_no_dependency_to_itself() {
    let all = layered_graph(&json!({ "level": "namespaces" }));
    let top = layered_graph(&json!({ "level": "namespaces", "depth": 1 }));
    let names = |graph: &serde_json::Value| -> Vec<String> {
        graph["boxes"]
            .as_array()
            .unwrap()
            .iter()
            .map(|b| b["name"].as_str().unwrap().to_owned())
            .collect()
    };
    // The C# names carry a prefix (#137), so the first segment is not yet the namespace root; the
    // merge itself is tested on the domain graph.
    assert!(names(&top).iter().all(|name| !name.contains('.')));
    assert!(names(&top).len() <= names(&all).len());
    for link in top["links"].as_array().unwrap() {
        assert_ne!(link["from"], link["to"]);
    }
    assert_ne!(names(&top), Vec::<String>::new());
}

/// The id of the type `name` in the explorer outline of the project.
fn type_named(fixture: &Fixture, project: u64, name: &str) -> Value {
    let outline = fixture
        .call("explorer.outline", json!({ "project": project }))
        .unwrap();
    outline["layers"]
        .as_array()
        .unwrap()
        .iter()
        .flat_map(|layer| layer["namespaces"].as_array().unwrap())
        .flat_map(|space| space["types"].as_array().unwrap())
        .find(|found| found["name"] == name)
        .unwrap()["id"]
        .clone()
}

/// The map of the type level around `focus`.
fn type_map(fixture: &Fixture, project: u64, focus: &Value) -> Value {
    fixture
        .call(
            "graph.layers",
            json!({ "project": project, "level": "types", "focus": focus }),
        )
        .unwrap()
}

#[test]
fn the_type_level_puts_the_type_in_the_middle_between_its_users_and_what_it_uses() {
    let fixture = Fixture::new();
    fs::write(fixture.root.path().join("app/Checkout.cs"), CALLER).unwrap();
    let project = added(&fixture);
    let calculator = type_named(&fixture, project, "Calculator");
    let map = type_map(&fixture, project, &calculator);
    assert_eq!(map["focus"]["symbol"], calculator);
    assert_eq!(map["focus"]["users_more"], 0);
    let boxes = map["boxes"].as_array().unwrap();
    assert_eq!(boxes.len(), 2);
    let middle = boxes.iter().find(|b| b["symbol"] == calculator).unwrap();
    let user = boxes.iter().find(|b| b["symbol"] != calculator).unwrap();
    assert!(user["name"].as_str().unwrap().ends_with("Checkout"));
    assert!(user["y"].as_u64() < middle["y"].as_u64());
    assert_eq!(map["links"][0]["from"], user["name"]);
    assert_eq!(map["links"][0]["to"], middle["name"]);
    assert_eq!(map["links"][0]["count"], 2);
    assert_eq!(map["bands"], json!([]));
}

#[test]
fn the_type_level_refuses_a_missing_focus_and_something_that_is_no_type() {
    let fixture = Fixture::new();
    let project = added(&fixture);
    let member = member_id(&fixture, project, "Add");
    for focus in [json!(null), json!(99999), member] {
        assert_eq!(
            fixture.call(
                "graph.layers",
                json!({ "project": project, "level": "types", "focus": focus })
            ),
            Err("MCP-202")
        );
    }
}

#[test]
fn the_graph_of_a_project_without_layers_or_without_a_scan_is_empty() {
    let fixture = Fixture::new();
    let project = added(&fixture);
    let graph = fixture
        .call("graph.layers", json!({ "project": project }))
        .unwrap();
    assert_eq!(graph["boxes"], json!([]));
    assert_eq!(graph["links"], json!([]));
    let other = Fixture::new();
    let unscanned = other.register_unscanned();
    let graph = other
        .call("graph.layers", json!({ "project": unscanned }))
        .unwrap();
    assert_eq!(graph["snapshot"], Value::Null);
    assert_eq!(graph["boxes"], json!([]));
}

#[test]
fn the_graph_of_an_unknown_project_is_refused() {
    let fixture = Fixture::new();
    assert_eq!(
        fixture.call("graph.layers", json!({ "project": 99 })),
        Err("PRJ-201")
    );
}

/// A number of an answer as an index.
fn index(value: &Value) -> usize {
    usize::try_from(value.as_u64().unwrap()).unwrap()
}

#[test]
fn the_source_names_the_places_where_a_symbol_is_used() {
    let fixture = Fixture::new();
    fs::write(fixture.root.path().join("app/Checkout.cs"), CALLER).unwrap();
    let project = added(&fixture);
    let checkout = type_named(&fixture, project, "Checkout");
    let total = fixture
        .call(
            "explorer.symbol",
            json!({ "project": project, "symbol": checkout }),
        )
        .unwrap()["members"][0]["id"]
        .clone();
    let add = member_id(&fixture, project, "Add");
    let shown = fixture
        .call(
            "explorer.source",
            json!({ "project": project, "symbol": total }),
        )
        .unwrap();
    let lines = shown["lines"].as_array().unwrap();
    let call = shown["spans"]
        .as_array()
        .unwrap()
        .iter()
        .find(|span| span["symbol"] == add)
        .expect("the call of Add is a place");
    let line = lines[index(&call["line"])].as_str().unwrap();
    let chars: Vec<char> = line.chars().collect();
    let start = index(&call["start"]);
    let end = index(&call["end"]);
    assert_eq!(chars[start..end].iter().collect::<String>(), "Add");
}

#[test]
fn the_preferences_are_kept_on_the_server_and_checked() {
    let fixture = Fixture::new();
    let none = fixture.call("preferences.get", json!(null)).unwrap();
    assert_eq!(none, json!({"theme": null, "language": null}));
    let chosen = json!({"theme": "petrol", "language": "de"});
    assert_eq!(
        fixture.call("preferences.set", chosen.clone()).unwrap(),
        chosen
    );
    assert_eq!(
        fixture.call("preferences.get", json!(null)).unwrap(),
        chosen
    );
    let bad = fixture.call(
        "preferences.set",
        json!({"theme": "../x", "language": null}),
    );
    assert_eq!(bad, Err("API-101"));
    assert_eq!(
        fixture.call("preferences.get", json!(null)).unwrap(),
        chosen
    );
    let cleared = json!({"theme": null, "language": null});
    fixture.call("preferences.set", cleared.clone()).unwrap();
    assert_eq!(
        fixture.call("preferences.get", json!(null)).unwrap(),
        cleared
    );
}

#[test]
fn the_memory_limit_of_an_indexer_is_saved_checked_and_forgotten() {
    let fixture = Fixture::new();
    let none = fixture.call("ui_settings.get", json!(null)).unwrap();
    assert_eq!(none, json!({"indexer_memory_mb": {}, "values": {}}));
    let set = |indexer: &str, megabytes: Value| {
        fixture.call(
            "ui_settings.set_indexer_memory",
            json!({"indexer": indexer, "megabytes": megabytes}),
        )
    };
    let saved = json!({"indexer_memory_mb": {"scip-typescript": 8192}, "values": {}});
    assert_eq!(set("scip-typescript", json!(8192)).unwrap(), saved);
    assert_eq!(fixture.call("ui_settings.get", json!(null)).unwrap(), saved);
    assert_eq!(set("made-up", json!(1)), Err("API-101"));
    assert_eq!(set("scip-java", json!(4_294_967_295_u32)), Err("API-101"));
    assert_eq!(fixture.call("ui_settings.get", json!(null)).unwrap(), saved);
    assert_eq!(set("scip-typescript", json!(null)).unwrap(), none);
}

#[test]
fn only_a_manager_may_save_the_memory_limit_of_an_indexer() {
    let fixture = Fixture::new();
    let input = json!({"indexer": "scip-java", "megabytes": 2048});
    let as_reader = |id: &str, input: Value| run_as(&fixture, principal::reader(), id, input);
    assert!(as_reader("ui_settings.get", json!(null)).is_ok());
    assert_eq!(
        as_reader("ui_settings.set_indexer_memory", input).unwrap_err(),
        "AUTH-401"
    );
}

#[test]
fn the_log_level_is_checked_and_only_a_manager_may_change_the_log() {
    let fixture = Fixture::new();
    let status = fixture.call("log.status", json!(null)).unwrap();
    assert_eq!(
        status["levels"],
        json!(["off", "warn", "info", "debug", "trace"])
    );
    for word in ["error", "loud", ""] {
        assert_eq!(
            fixture.call("log.set_level", json!({"level": word})),
            Err("API-101")
        );
    }
    let as_reader = |id: &str, input: Value| run_as(&fixture, principal::reader(), id, input);
    for id in ["log.status", "log.tail", "log.clear", "log.open_folder"] {
        assert_eq!(as_reader(id, json!({"lines": 1})).unwrap_err(), "AUTH-401");
    }
    assert_eq!(
        as_reader("log.set_level", json!({"level": "debug"})).unwrap_err(),
        "AUTH-401"
    );
}

#[test]
fn only_a_manager_may_change_the_preferences() {
    let fixture = Fixture::new();
    let chosen = json!({"theme": "dunkel", "language": "en"});
    let as_reader = |id: &str, input: Value| run_as(&fixture, principal::reader(), id, input);
    assert!(as_reader("preferences.get", json!(null)).is_ok());
    assert_eq!(
        as_reader("preferences.set", chosen.clone()).unwrap_err(),
        "AUTH-401"
    );
    let nobody = run_as(
        &fixture,
        principal::nobody(),
        "preferences.get",
        json!(null),
    );
    assert_eq!(nobody.unwrap_err(), "AUTH-401");
    assert_eq!(
        fixture.call("preferences.get", json!(null)).unwrap(),
        json!({"theme": null, "language": null})
    );
}

#[test]
fn a_rescan_in_the_browser_shows_in_the_usages_of_the_running_server_at_once() {
    let fixture = Fixture::new();
    let input = add_usages_input(&fixture, CALLER, "incoming", 1);
    let places = |answer: &Value| answer["summary"]["places"].as_u64().unwrap();
    let before = fixture.call("usages.query", input.clone()).unwrap();
    // An unchanged file: a new snapshot that carries everything.
    fixture
        .call("projects.rescan", json!({ "project": input["project"] }))
        .unwrap();
    let same = fixture.call("usages.query", input.clone()).unwrap();
    assert_eq!(places(&same), places(&before));
    // A changed file: the new snapshot, not the one the server asked about before.
    let twice = CALLER.replace(
        "        return calculator.Add(1, 2);\n",
        "        var one = calculator.Add(1, 2);\n        return calculator.Add(one, 3);\n",
    );
    fs::write(fixture.root.path().join("app/Checkout.cs"), twice).unwrap();
    fixture
        .call("projects.rescan", json!({ "project": input["project"] }))
        .unwrap();
    let after = fixture.call("usages.query", input).unwrap();
    assert!(places(&after) > places(&before));
    assert!(after["snapshot"].as_u64() > before["snapshot"].as_u64());
}

/// The input of a rename preview of `Calculator.Add` to `Plus`, with a text file that names it.
fn rename_input(fixture: &Fixture) -> Value {
    fs::write(
        fixture.root.path().join("app/NOTES.md"),
        "Call Add first.\n",
    )
    .unwrap();
    let input = add_usages_input(fixture, CALLER, "both", 1);
    json!({ "project": input["project"], "symbol": input["symbol"], "new_name": "Plus" })
}

#[test]
fn a_rename_preview_lists_places_and_text_hits_and_changes_nothing() {
    let fixture = Fixture::new();
    let input = rename_input(&fixture);
    let preview = fixture.call("rename.preview", input).unwrap();
    assert_eq!(preview["old_name"], "Add");
    assert_eq!(preview["new_name"], "Plus");
    assert_eq!(preview["sites_total"], 2);
    assert_eq!(preview["files"], 2);
    assert_eq!(preview["text_searched"], true);
    assert_eq!(
        preview["sites"][0]["code"],
        "public int Add(int a, int b) { return a + b; }"
    );
    assert_eq!(preview["sites"][1]["code"], "return calculator.Add(1, 2);");
    assert_eq!(preview["text_hits"][0]["path"], "NOTES.md");
    assert_eq!(preview["text_hits"][0]["kind"], "documentation");
    assert_eq!(preview["text_kinds"][0]["kind"], "documentation");
    assert_eq!(preview["text_kinds"][0]["count"], 1);
    assert_eq!(
        fs::read_to_string(fixture.root.path().join("app/NOTES.md")).unwrap(),
        "Call Add first.\n"
    );
}

#[test]
fn a_rename_preview_without_the_right_to_read_source_does_not_search_the_folder() {
    let fixture = Fixture::new();
    let input = rename_input(&fixture);
    let preview = fixture
        .call_as(principal::reader(), "rename.preview", input)
        .unwrap();
    assert_eq!(preview["sites_total"], 2);
    assert_eq!(preview["text_searched"], false);
    assert_eq!(preview["text_total"], 0);
    assert_eq!(preview["sites"][0]["code"], Value::Null);
}

#[test]
fn a_rename_preview_refuses_a_bad_name_and_a_caller_without_the_right_to_read() {
    let fixture = Fixture::new();
    let input = rename_input(&fixture);
    for bad in ["", "two words", "Add"] {
        let mut asked = input.clone();
        asked["new_name"] = json!(bad);
        assert_eq!(
            fixture.call("rename.preview", asked).unwrap_err(),
            "API-101",
            "{bad:?}"
        );
    }
    let refused = fixture.call_as(principal::nobody(), "rename.preview", input);
    assert_eq!(refused.unwrap_err(), "AUTH-401");
}

const RING_UI: &str = "using Demo.Core;\n\nnamespace Demo.Ui;\n\npublic class Screen\n{\n    public int Show() { Engine engine = new Engine(); return engine.Run(); }\n    public int Title() { return 1; }\n}\n";
const RING_CORE: &str = "using Demo.Ui;\n\nnamespace Demo.Core;\n\npublic class Engine\n{\n    public int Run() { Screen screen = new Screen(); return screen.Title(); }\n}\n";
const RING_RULES: &str = "[[layers]]\nname = \"ui\"\nnamespaces = [\"Demo.Ui\"]\nmay_use = [\"core\"]\n\n[[layers]]\nname = \"core\"\nnamespaces = [\"Demo.Core\"]\nmay_use = []\n";

/// A project of two namespaces that use each other, scanned.
fn ring_project() -> (Fixture, serde_json::Value) {
    let fixture = Fixture::new();
    let app = fixture.root.path().join("app");
    fs::write(app.join("Screen.cs"), RING_UI).unwrap();
    fs::write(app.join("Engine.cs"), RING_CORE).unwrap();
    fs::write(app.join(".codeskimr.toml"), RING_RULES).unwrap();
    let project = json!({ "project": added(&fixture) });
    (fixture, project)
}

/// The answer of `graph.modules` for two namespaces that use each other.
fn module_map(extra: &serde_json::Value) -> serde_json::Value {
    let (fixture, mut input) = ring_project();
    input
        .as_object_mut()
        .unwrap()
        .extend(extra.as_object().unwrap().clone());
    fixture.call("graph.modules", input).unwrap()
}

#[test]
fn the_module_map_lists_the_modules_with_their_coupling_and_layer() {
    let map = module_map(&json!({}));
    assert!(map["snapshot"].is_u64());
    let rows = map["modules"].as_array().unwrap();
    let ui = rows.iter().find(|row| row["name"] == "Demo.Ui").unwrap();
    assert_eq!(ui["layer"], "ui");
    assert!(ui["incoming"].as_u64().unwrap() > 0);
    assert!(ui["outgoing"].as_u64().unwrap() > 0);
    assert!(ui["stability"].is_u64());
    assert_eq!(ui["in_cycle"], true);
    assert_eq!(map["modules_more"], 0);
    let boxes = map["boxes"].as_array().unwrap();
    assert_eq!(boxes.len(), rows.len());
    assert!(boxes.iter().any(|one| one["name"] == "Demo.Core"));
}

#[test]
fn the_module_map_names_the_cycle_the_edge_that_ends_it_and_the_layer_violation() {
    let map = module_map(&json!({}));
    let cycles = map["cycles"].as_array().unwrap();
    assert_eq!(cycles.len(), 1);
    assert_eq!(cycles[0]["modules"], json!(["Demo.Core", "Demo.Ui"]));
    assert_eq!(cycles[0]["resolution"].as_array().unwrap().len(), 1);
    let violations = map["violations"].as_array().unwrap();
    assert_eq!(violations.len(), 1);
    assert_eq!(violations[0]["edge"]["from"], "Demo.Core");
    assert_eq!(violations[0]["from_layer"], "core");
    assert_eq!(violations[0]["to_layer"], "ui");
    let links = map["links"].as_array().unwrap();
    assert!(links.iter().all(|link| link["in_cycle"] == true));
    assert!(links.iter().any(|link| link["violates_layering"] == true));
}

#[test]
fn the_module_map_of_a_project_without_a_scan_is_empty() {
    let fixture = Fixture::new();
    let unscanned = fixture.register_unscanned();
    let map = fixture
        .call("graph.modules", json!({ "project": unscanned }))
        .unwrap();
    assert!(map["snapshot"].is_null());
    assert_eq!(map["modules"], json!([]));
    assert_eq!(map["cycles"], json!([]));
}

#[test]
fn the_places_of_a_module_dependency_name_file_line_and_both_symbols() {
    let (fixture, mut input) = ring_project();
    input["from"] = json!("Demo.Core");
    input["to"] = json!("Demo.Ui");
    let found = fixture.call("graph.module_places", input).unwrap();
    assert!(found["snapshot"].is_u64());
    let places = found["places"].as_array().unwrap();
    assert_eq!(found["total"], places.len());
    assert_ne!(found["total"], 0);
    assert!(places[0]["path"].as_str().unwrap().ends_with("Engine.cs"));
    assert!(places[0]["line"].as_u64().unwrap() >= 1);
    assert!(places[0]["from"].as_str().unwrap().starts_with("Demo.Core"));
    assert!(places[0]["to"].as_str().unwrap().starts_with("Demo.Ui"));
}

#[test]
fn the_files_of_a_project_carry_module_layer_and_dependencies() {
    let (fixture, input) = ring_project();
    let found = fixture.call("graph.files", input).unwrap();
    assert!(found["snapshot"].is_u64());
    let files = found["files"].as_array().unwrap();
    assert!(files.len() >= 2);
    assert_eq!(found["files_more"], 0);
    assert!(files.iter().all(|file| file["path"].is_string()));
    assert!(
        files.iter().any(|file| file["module"] == "Demo.Core"),
        "{found}"
    );
    let links = found["links"].as_array().unwrap();
    assert_ne!(links.len(), 0);
    assert!(links.iter().all(|link| link["from"] != link["to"]));
}

#[test]
fn the_files_of_a_project_without_a_scan_are_empty() {
    let fixture = Fixture::new();
    let unscanned = fixture.register_unscanned();
    let found = fixture
        .call("graph.files", json!({ "project": unscanned }))
        .unwrap();
    assert!(found["snapshot"].is_null());
    assert_eq!(found["files"], json!([]));
}

#[test]
fn the_places_of_a_project_without_a_scan_are_empty() {
    let fixture = Fixture::new();
    let unscanned = fixture.register_unscanned();
    let found = fixture
        .call(
            "graph.module_places",
            json!({ "project": unscanned, "from": "A", "to": "B" }),
        )
        .unwrap();
    assert!(found["snapshot"].is_null());
    assert_eq!(found["total"], 0);
}

#[test]
fn the_signature_of_an_interface_method_is_coloured_as_a_method() {
    let fixture = Fixture::new();
    let shown = fixture
        .call(
            "code.highlight",
            json!({ "pieces": [{ "path": "Store.cs", "text": "Item Load(string name);" }] }),
        )
        .unwrap();
    let tokens = shown["pieces"][0]["tokens"].as_array().unwrap();
    assert!(tokens.iter().any(|token| token["line"] == 0
        && token["start"] == 5
        && token["end"] == 9
        && token["class"] == "function"));
}

/// Runs `edit` in a second thread while the lock of the project files is held here, and checks
/// that it waits (the file at `path` stays as it was) and finishes once the lock is released.
pub(super) fn waits_for_the_file_lock<T: Send>(
    path: &std::path::Path,
    edit: impl FnOnce() -> T + Send,
) {
    let before = std::fs::read_to_string(path).unwrap();
    let held = crate::project_file::lock_project_files();
    std::thread::scope(|scope| {
        let running = scope.spawn(edit);
        std::thread::sleep(std::time::Duration::from_millis(300));
        assert!(!running.is_finished());
        assert_eq!(std::fs::read_to_string(path).unwrap(), before);
        drop(held);
        running.join().unwrap();
    });
    assert_ne!(std::fs::read_to_string(path).unwrap(), before);
}
