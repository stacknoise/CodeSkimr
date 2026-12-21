//! The bridges of a project for the doors that are not the screen: the project file says which
//! rules there are, the store says which symbols they link (ADR 0126).

use std::sync::Arc;

use codeskimr_application::bridge_main_report::{
    MainBridgeReport, MainPorts, main_bridge_report, main_rules_report,
};
use codeskimr_application::bridge_main_view::{CrossNeighbour, MainViews};
use codeskimr_application::bridges::{BridgeIndex, BridgeLinks, BridgeView};
use codeskimr_application::bridges_main::check_sides;
use codeskimr_application::config::{BridgeRule, Bridges, Config, PROJECT_CONFIG_FILE};
use codeskimr_application::error::CodedError;
use codeskimr_application::ports::{BridgeSymbols, CodeIndex, ProjectGroups, ProjectRepository};
use codeskimr_domain::{Direction, Project, ProjectId, SnapshotId, SymbolId};

use codeskimr_storage::SqliteStore;

use crate::project_file::read_project_file;
use crate::project_roots::ProjectRoots;
use crate::rules_check::config_of;

/// Reads the rules of the project file and keeps the links of the newest snapshots in memory.
pub(crate) struct StoredBridges {
    index: BridgeIndex,
    roots: ProjectRoots,
    main: Option<MainContext>,
    views: MainViews,
}

/// What the bridges of a main project read besides the symbols (ADR 0256).
struct MainContext {
    projects: Arc<dyn ProjectRepository>,
    groups: Arc<dyn ProjectGroups>,
    index: Arc<dyn CodeIndex>,
    symbols: Arc<dyn BridgeSymbols>,
    stale_days: u32,
}

impl MainContext {
    /// The ports of the main bridges, borrowed from this context.
    fn ports(&self) -> MainPorts<'_> {
        MainPorts {
            projects: self.projects.as_ref(),
            groups: self.groups.as_ref(),
            index: self.index.as_ref(),
            symbols: self.symbols.as_ref(),
        }
    }
}

impl StoredBridges {
    /// Links over the symbols that `symbols` reads, with the project files found by `roots`.
    pub(crate) fn new(symbols: Arc<dyn BridgeSymbols>, roots: ProjectRoots) -> Self {
        Self {
            index: BridgeIndex::new(symbols),
            roots,
            main: None,
            views: MainViews::default(),
        }
    }

    /// Links over the store, which also knows the main projects and their sub projects: the
    /// bridges of a main project reach over its sub projects (ADR 0256). Scans that lie more than
    /// `projects.stale_hint` days apart are reported as stale.
    pub(crate) fn over_projects(
        store: &Arc<SqliteStore>,
        roots: ProjectRoots,
        config: &Config,
    ) -> Self {
        let mut links = Self::new(store.clone(), roots);
        links.main = Some(MainContext {
            projects: store.clone(),
            groups: store.clone(),
            index: store.clone(),
            symbols: store.clone(),
            stale_days: config.projects.stale_hint,
        });
        links
    }
}

impl BridgeLinks for StoredBridges {
    fn rules(&self, project: &Project) -> Result<Bridges, CodedError> {
        let text = read_project_file(&self.roots.file_dir(project).join(PROJECT_CONFIG_FILE))?;
        Ok(config_of(&text)?.bridges)
    }

    fn view(&self, project: &Project, snapshot: SnapshotId) -> Result<BridgeView, CodedError> {
        self.judged(&self.rules(project)?, snapshot)
    }

    fn judged(&self, bridges: &Bridges, snapshot: SnapshotId) -> Result<BridgeView, CodedError> {
        let outcomes = self.index.outcomes(snapshot, bridges)?;
        Ok(BridgeView {
            bridges: bridges.clone(),
            outcomes,
        })
    }

    fn check_main_rules(&self, project: ProjectId, rules: &[BridgeRule]) -> Result<(), CodedError> {
        let Some(main) = &self.main else {
            return Ok(());
        };
        let names: Vec<String> = main
            .groups
            .sub_projects(project)?
            .into_iter()
            .map(|(_, folder)| folder.as_str().to_owned())
            .collect();
        if names.is_empty() {
            return Ok(());
        }
        let wanted = Bridges {
            max_links: 0,
            rule: rules.to_vec(),
        };
        check_sides(
            &wanted,
            &names.iter().map(String::as_str).collect::<Vec<_>>(),
        )
    }

    fn main_report(&self, project: &Project) -> Result<Option<MainBridgeReport>, CodedError> {
        let Some(main) = &self.main else {
            return Ok(None);
        };
        if main.groups.sub_projects(project.id)?.is_empty() {
            return Ok(None);
        }
        main_bridge_report(
            &main.ports(),
            project,
            (&self.rules(project)?, main.stale_days),
        )
    }

    fn main_rules_report(&self, project: &Project) -> Result<Option<MainBridgeReport>, CodedError> {
        let Some(main) = &self.main else {
            return Ok(None);
        };
        main_rules_report(&main.ports(), project, &self.rules(project)?)
    }

    fn sub_uses(
        &self,
        project: ProjectId,
        symbol: SymbolId,
        direction: Direction,
    ) -> Result<Vec<CrossNeighbour>, CodedError> {
        let Some(main) = &self.main else {
            return Ok(Vec::new());
        };
        let Some(parent) = main
            .groups
            .placement(project)?
            .and_then(|found| found.parent)
        else {
            return Ok(Vec::new());
        };
        let parent = main.projects.project(parent)?;
        let bridges = self.rules(&parent)?;
        if bridges.rule.is_empty() {
            return Ok(Vec::new());
        }
        let ports = main.ports();
        let view = self.views.view(&ports, &parent, &bridges)?;
        view.neighbours(&ports, (project, symbol), direction)
    }
}
