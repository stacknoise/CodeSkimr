//! The two commands of the knowledge distribution per module (ADR 0263, package 5): one starts the
//! reading as a background job, the other answers with what the last reading stored.
//!
//! A person is named only as the project shows authors, at most five for a module, and only for a
//! module of enough lines. Outside the screen the key of a person is another one in every module,
//! so persons cannot be added up over modules. There is no list of persons and no ranking.

use std::collections::HashMap;
use std::sync::Arc;
use std::thread;

use codeskimr_application::{
    access,
    activity::{Activity, JobHandle},
    cancel::CancelToken,
    error::CodedError,
    ports::{Clock, CodeIndex, GitBlameReader, GitHistoryStore, ProjectRepository},
    registry::{Command, CommandDescriptor, Request, UiProof},
};
use codeskimr_codes::ErrorCode;
use codeskimr_domain::{
    AuthorDisplay, GitHistorySettings, JobKind, NamespaceFiles, Permission, ProjectId,
    StoredAuthor, StoredKnowledge, StoredKnowledgeModule,
};
use serde::Serialize;

use crate::consts::{
    GIT_HISTORY_KNOWLEDGE, GIT_HISTORY_KNOWLEDGE_DESCRIPTION, GIT_HISTORY_KNOWLEDGE_READ,
    GIT_HISTORY_KNOWLEDGE_READ_DESCRIPTION, GIT_HISTORY_KNOWLEDGE_READ_TITLE,
    GIT_HISTORY_KNOWLEDGE_TITLE, GIT_KNOWLEDGE_THREAD_NAME, KNOWLEDGE_BUS_ONLY,
    KNOWLEDGE_BUS_TIGHT, KNOWLEDGE_FILES_MAX, KNOWLEDGE_PERSON_MIN_PERCENT, KNOWLEDGE_PERSONS_MAX,
    LOG_GIT_IMPORT_DONE, LOG_GIT_KNOWLEDGE_ENDED, PERCENT,
};
use crate::git_history::GitHistoryProject;
use crate::git_history_blame::BlameState;
use crate::git_history_import::{Running, cutoff};
use crate::git_knowledge_job::{Plan, Worker, files_module};

/// What the two commands read and write, and the projects that are being read.
pub struct GitKnowledgePorts {
    /// The projects, to check that the one asked for exists, and the files of the newest scan.
    pub projects: Arc<dyn ProjectRepository>,
    /// The settings and the stored sums.
    pub store: Arc<dyn GitHistoryStore>,
    /// The reader of the repository of a project.
    pub reader: Arc<dyn GitBlameReader>,
    /// The namespaces of the newest scan, which are the modules.
    pub index: Arc<dyn CodeIndex>,
    /// The list of background processes.
    pub activity: Activity,
    /// The time, for the depth and the deadline.
    pub clock: Arc<dyn Clock>,
    /// The projects that are read just now: at most one reading each.
    pub running: Arc<Running>,
    /// The lock that lets one blame run at a time, shared with `git_history.blame`.
    pub state: Arc<BlameState>,
}

impl GitKnowledgePorts {
    /// The project with its settings, `PRJ-201` if there is no such project.
    fn known(&self, id: u64) -> Result<(ProjectId, GitHistorySettings), CodedError> {
        let project = ProjectId::new(id);
        self.projects.project(project)?;
        Ok((project, self.store.git_settings(project)?))
    }
}

/// The answer of `git_history.knowledge_read`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub struct GitKnowledgeStarted {
    /// `false` if the project was being read already, or there is no scan or no readable head.
    pub started: bool,
}

/// Starts the reading of the knowledge distribution of a project.
pub struct GitHistoryKnowledgeRead {
    /// What it works with.
    pub ports: Arc<GitKnowledgePorts>,
}

impl Command for GitHistoryKnowledgeRead {
    type Input = GitHistoryProject;
    type Output = GitKnowledgeStarted;

    /// The reading stores personal data: only the screen starts it (ADR 0263).
    const UI_PROOF: UiProof = UiProof::Required;

    const DESCRIPTOR: CommandDescriptor = CommandDescriptor {
        read_only: false,
        permission: Permission::Manage,
        ..crate::diff_descriptor(
            GIT_HISTORY_KNOWLEDGE_READ,
            GIT_HISTORY_KNOWLEDGE_READ_TITLE,
            GIT_HISTORY_KNOWLEDGE_READ_DESCRIPTION,
        )
    };

    /// # Errors
    /// `AUTH-401` without the right to manage, `PRJ-201` for an unknown project, `PRJ-115` if the
    /// history of the project is off.
    fn execute(&self, request: Request<'_, Self>) -> Result<GitKnowledgeStarted, CodedError> {
        access::require(request.principal, Permission::Manage)?;
        let (project, settings) = self.ports.known(request.input.project)?;
        if !settings.enabled {
            return Err(CodedError::new(ErrorCode::GitHistoryOff));
        }
        Ok(GitKnowledgeStarted {
            started: launch(&self.ports, project, &settings)?,
        })
    }
}

/// Takes the place of the project, builds the plan and starts the thread.
fn launch(
    ports: &Arc<GitKnowledgePorts>,
    project: ProjectId,
    settings: &GitHistorySettings,
) -> Result<bool, CodedError> {
    let Some(slot) = ports.running.take(project) else {
        return Ok(false);
    };
    let Some(plan) = plan_of(ports, project, settings)? else {
        return Ok(false);
    };
    let token = CancelToken::new();
    let handle = ports
        .activity
        .begin(JobKind::GitKnowledge, project, Some(token.clone()));
    let worker = Arc::clone(ports);
    Ok(thread::Builder::new()
        .name(GIT_KNOWLEDGE_THREAD_NAME.to_owned())
        .spawn(move || {
            let _slot = slot;
            run_job(&worker, &plan, &token, handle);
        })
        .is_ok())
}

/// What to read: the files of the newest scan with their modules; `None` without a scan or head.
fn plan_of(
    ports: &GitKnowledgePorts,
    project: ProjectId,
    settings: &GitHistorySettings,
) -> Result<Option<Plan>, CodedError> {
    let (Some(snapshot), Some(head)) = (
        ports.index.latest_snapshot(project)?,
        ports.reader.head(project)?,
    ) else {
        return Ok(None);
    };
    let graph = ports.index.namespace_graph(snapshot.id)?;
    let names: Vec<String> = graph
        .namespaces
        .iter()
        .map(|node| node.name.as_str().to_owned())
        .collect();
    let modules = module_of_path(ports.index.namespace_files(snapshot.id, &names)?);
    let paths = ports
        .projects
        .latest_files(project)?
        .into_iter()
        .map(|file| file.path.as_str().to_owned())
        .collect();
    let (files, left_over) = files_to_read(paths, &modules);
    Ok(Some(Plan {
        project,
        since: cutoff(settings, ports.clock.now().0),
        depth_months: settings.depth_months,
        head,
        files,
        left_over,
    }))
}

/// The namespace of each file that holds symbols; a file of two namespaces goes to the first by name.
fn module_of_path(namespaces: Vec<NamespaceFiles>) -> HashMap<String, String> {
    let mut sorted = namespaces;
    sorted.sort_by(|a, b| a.name.cmp(&b.name));
    let mut modules = HashMap::new();
    for one in sorted {
        for path in one.paths {
            modules.entry(path).or_insert_with(|| one.name.clone());
        }
    }
    modules
}

/// The files to blame with their modules, in the order of their path and at most
/// [`KNOWLEDGE_FILES_MAX`], and the number of files that are left over.
fn files_to_read(
    mut paths: Vec<String>,
    modules: &HashMap<String, String>,
) -> (Vec<(String, String)>, u32) {
    paths.sort();
    let left_over = paths.len().saturating_sub(KNOWLEDGE_FILES_MAX);
    paths.truncate(KNOWLEDGE_FILES_MAX);
    let files = paths
        .into_iter()
        .map(|path| {
            let module = modules
                .get(&path)
                .cloned()
                .unwrap_or_else(|| files_module(&path));
            (path, module)
        })
        .collect();
    (files, u32::try_from(left_over).unwrap_or(u32::MAX))
}

/// Runs the reading and closes the row of the job with the outcome.
fn run_job(ports: &GitKnowledgePorts, plan: &Plan, token: &CancelToken, handle: JobHandle) {
    let worker = Worker {
        reader: ports.reader.as_ref(),
        state: &ports.state,
        clock: ports.clock.as_ref(),
    };
    let total = u32::try_from(plan.files.len()).unwrap_or(u32::MAX);
    let result = crate::git_knowledge_job::run(
        &worker,
        plan,
        token,
        (
            &mut |done| handle.step(u32::try_from(done).unwrap_or(u32::MAX), total),
            &mut |read| {
                ports
                    .store
                    .store_git_knowledge(plan.project, read, ports.clock.now().0)
            },
        ),
    );
    tracing::info!(
        event = LOG_GIT_KNOWLEDGE_ENDED,
        project = plan.project.get(),
        files = total,
        ended = result.err().map_or(LOG_GIT_IMPORT_DONE, ErrorCode::id)
    );
    handle.finish(result);
}

/// Whether there is a stored reading.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum GitKnowledgeState {
    /// Nothing was read yet, or the history is off.
    None,
    /// The answer holds the last reading.
    Ready,
}

/// What a reader should know about the hold on a module.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum GitKnowledgeHint {
    /// One person holds more than half of the lines.
    OnlyOne,
    /// Two persons hold more than half of the lines.
    Tight,
    /// No person holds half of the lines, which is a short history rather than a good spread.
    HistoryTooShort,
}

/// One person who holds lines of a module.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct GitKnowledgePerson {
    /// Who, as far as the caller may see it; the key of this module outside the screen.
    pub who: Option<String>,
    /// The share of the lines of the module in percent.
    pub share: u32,
}

/// One module of the answer.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct GitKnowledgeModule {
    /// The namespace, or `(files)/<folder>`.
    pub name: String,
    /// The lines of the files that were read.
    pub lines: u32,
    /// The files that were read.
    pub files: u32,
    /// The files that could not be read.
    pub files_left_out: u32,
    /// The share of lines that no person counts for, in percent.
    pub nobody: u32,
    /// The fewest persons who hold more than half of the lines; `null` if nobody does.
    pub bus_factor: Option<u32>,
    /// The hint; `null` if three or more persons hold the lines.
    pub hint: Option<GitKnowledgeHint>,
    /// At most five persons, the largest share first.
    pub persons: Vec<GitKnowledgePerson>,
    /// The share in percent of the persons that are not named.
    pub others: u32,
}

/// The answer of `git_history.knowledge`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct GitKnowledgeAnswer {
    /// `false` if the Git history of the project is off.
    pub enabled: bool,
    /// Whether there is a reading.
    pub state: GitKnowledgeState,
    /// The repository moved on, or the depth changed, since the reading.
    pub old: bool,
    /// When the reading ended, in seconds since the Unix epoch.
    pub computed: Option<i64>,
    /// Files were left out because of the file limit or the deadline.
    pub partial: bool,
    /// The files that were left out for that reason.
    pub files_left_out: u32,
    /// The depth of the history in months, `null` for all of it.
    pub depth_months: Option<u32>,
    /// The modules, by name.
    pub modules: Vec<GitKnowledgeModule>,
}

impl GitKnowledgeAnswer {
    fn none(enabled: bool) -> Self {
        Self {
            enabled,
            state: GitKnowledgeState::None,
            old: false,
            computed: None,
            partial: false,
            files_left_out: u32::default(),
            depth_months: None,
            modules: Vec::new(),
        }
    }
}

/// Answers with the last reading.
pub struct GitHistoryKnowledge {
    /// What it works with.
    pub ports: Arc<GitKnowledgePorts>,
}

impl Command for GitHistoryKnowledge {
    type Input = GitHistoryProject;
    type Output = GitKnowledgeAnswer;

    const UI_PROOF: UiProof = UiProof::Optional;

    const DESCRIPTOR: CommandDescriptor = crate::diff_descriptor(
        GIT_HISTORY_KNOWLEDGE,
        GIT_HISTORY_KNOWLEDGE_TITLE,
        GIT_HISTORY_KNOWLEDGE_DESCRIPTION,
    );

    /// # Errors
    /// `AUTH-401` without the right to read, `PRJ-201` for an unknown project.
    fn execute(&self, request: Request<'_, Self>) -> Result<GitKnowledgeAnswer, CodedError> {
        access::require(request.principal, Permission::Read)?;
        let (project, settings) = self.ports.known(request.input.project)?;
        if !settings.enabled {
            return Ok(GitKnowledgeAnswer::none(false));
        }
        let Some(stored) = self.ports.store.git_knowledge(project)? else {
            return Ok(GitKnowledgeAnswer::none(true));
        };
        let head = self.ports.reader.head(project)?;
        let old =
            head.as_ref() != Some(&stored.head) || stored.depth_months != settings.depth_months;
        Ok(answer_of(&stored, old, (&settings, request.ui_proven)))
    }
}

/// `part` of `whole` in percent, rounded down.
fn percent(part: u32, whole: u32) -> u32 {
    if whole == u32::default() {
        return u32::default();
    }
    let share = u64::from(part) * u64::from(PERCENT) / u64::from(whole);
    u32::try_from(share).unwrap_or(PERCENT)
}

fn answer_of(
    stored: &StoredKnowledge,
    old: bool,
    (settings, in_ui): (&GitHistorySettings, bool),
) -> GitKnowledgeAnswer {
    GitKnowledgeAnswer {
        enabled: true,
        state: GitKnowledgeState::Ready,
        old,
        computed: Some(stored.computed),
        partial: stored.partial,
        files_left_out: stored.files_left_out,
        depth_months: stored.depth_months,
        modules: stored
            .modules
            .iter()
            .map(|module| module_of(module, (settings, in_ui)))
            .collect(),
    }
}

fn hint_of(lines: u32, bus_factor: Option<u32>) -> Option<GitKnowledgeHint> {
    if lines == u32::default() {
        return None;
    }
    match bus_factor {
        Some(KNOWLEDGE_BUS_ONLY) => Some(GitKnowledgeHint::OnlyOne),
        Some(KNOWLEDGE_BUS_TIGHT) => Some(GitKnowledgeHint::Tight),
        None => Some(GitKnowledgeHint::HistoryTooShort),
        Some(_) => None,
    }
}

/// Who a person is for the caller: as the project shows authors in the screen, and outside it only
/// the key of the module, whatever `names_in_exports` says, so that nobody can follow a person
/// from module to module (ADR 0263).
fn who_of(author: &StoredAuthor, settings: &GitHistorySettings, in_ui: bool) -> Option<String> {
    if in_ui || settings.display == AuthorDisplay::Off {
        author.shown(settings, in_ui)
    } else {
        Some(author.pseudonym.clone())
    }
}

/// One module: the persons that may be named (enough lines, a share of 5 %, at most five, a display
/// other than "Off"), the rest as one share.
fn module_of(
    module: &StoredKnowledgeModule,
    (settings, in_ui): (&GitHistorySettings, bool),
) -> GitKnowledgeModule {
    let named = codeskimr_domain::names_persons(module.lines);
    let persons: Vec<GitKnowledgePerson> = module
        .persons
        .iter()
        .filter(|holder| {
            named && percent(holder.lines, module.lines) >= KNOWLEDGE_PERSON_MIN_PERCENT
        })
        .filter_map(|holder| {
            who_of(&holder.author, settings, in_ui).map(|who| GitKnowledgePerson {
                who: Some(who),
                share: percent(holder.lines, module.lines),
            })
        })
        .take(KNOWLEDGE_PERSONS_MAX)
        .collect();
    let held = module.lines.saturating_sub(module.nobody_lines);
    let shown: u32 = persons.iter().map(|one| one.share).sum();
    GitKnowledgeModule {
        name: module.name.clone(),
        lines: module.lines,
        files: module.files,
        files_left_out: module.files_left_out,
        nobody: percent(module.nobody_lines, module.lines),
        bus_factor: module.bus_factor,
        hint: hint_of(module.lines, module.bus_factor),
        persons,
        others: percent(held, module.lines).saturating_sub(shown),
    }
}

#[cfg(test)]
mod tests {
    use codeskimr_domain::{AuthorDisplay, StoredAuthor, StoredHolder};

    use super::*;

    fn holder(number: u32, lines: u32) -> StoredHolder {
        StoredHolder {
            author: StoredAuthor {
                pseudonym: format!("M-{number:08x}"),
                name: Some(format!("Person {number}")),
            },
            lines,
        }
    }

    fn module(lines: u32, held: &[u32]) -> StoredKnowledgeModule {
        let persons: Vec<StoredHolder> = held
            .iter()
            .zip(1_u32..)
            .map(|(lines, number)| holder(number, *lines))
            .collect();
        let sum: u32 = held.iter().sum();
        StoredKnowledgeModule {
            name: "Shop.Orders".to_owned(),
            lines,
            files: 3,
            files_left_out: 0,
            nobody_lines: lines - sum,
            bus_factor: Some(1),
            persons,
        }
    }

    fn settings(display: AuthorDisplay) -> GitHistorySettings {
        GitHistorySettings {
            display,
            ..GitHistorySettings::default()
        }
    }

    fn names(answer: &GitKnowledgeModule) -> Vec<Option<&str>> {
        answer
            .persons
            .iter()
            .map(|one| one.who.as_deref())
            .collect()
    }

    #[test]
    fn the_screen_sees_the_names_and_the_rest_is_one_share() {
        let found = module_of(
            &module(1000, &[600, 200, 30]),
            (&settings(AuthorDisplay::Name), true),
        );
        assert_eq!(names(&found), [Some("Person 1"), Some("Person 2")]);
        assert_eq!(found.persons[0].share, 60);
        assert_eq!((found.nobody, found.others), (17, 3));
    }

    #[test]
    fn at_most_five_persons_are_named_and_the_others_are_counted() {
        let held = [200, 150, 130, 120, 110, 100, 90];
        let found = module_of(&module(900, &held), (&settings(AuthorDisplay::Name), true));
        assert_eq!(found.persons.len(), KNOWLEDGE_PERSONS_MAX);
        assert_eq!(
            found.others, 23,
            "what the five shares leave of the held lines"
        );
    }

    #[test]
    fn outside_the_screen_a_person_is_the_key_of_the_module() {
        let found = module_of(
            &module(1000, &[600]),
            (&settings(AuthorDisplay::Name), false),
        );
        assert_eq!(names(&found), [Some("M-00000001")]);
        let other = module_of(
            &module(1000, &[600]),
            (&settings(AuthorDisplay::Pseudonym), true),
        );
        assert_eq!(names(&other), [Some("M-00000001")]);
    }

    #[test]
    fn no_person_is_named_with_the_display_off_or_in_a_small_module() {
        let off = module_of(&module(1000, &[600]), (&settings(AuthorDisplay::Off), true));
        assert_eq!((off.persons.len(), off.others), (0, 60));
        let small = module_of(&module(150, &[100]), (&settings(AuthorDisplay::Name), true));
        assert_eq!((small.persons.len(), small.bus_factor), (0, Some(1)));
    }

    #[test]
    fn the_hint_follows_the_bus_factor() {
        assert_eq!(hint_of(1, Some(1)), Some(GitKnowledgeHint::OnlyOne));
        assert_eq!(hint_of(1, Some(2)), Some(GitKnowledgeHint::Tight));
        assert_eq!(hint_of(1, None), Some(GitKnowledgeHint::HistoryTooShort));
        assert_eq!(hint_of(1, Some(3)), None);
        assert_eq!(
            hint_of(u32::default(), None),
            None,
            "a module without lines has no hint"
        );
    }

    #[test]
    fn names_in_exports_never_show_a_name_outside_the_screen() {
        for display in [AuthorDisplay::Name, AuthorDisplay::Initials] {
            let open = GitHistorySettings {
                display,
                names_in_exports: true,
                ..GitHistorySettings::default()
            };
            let found = module_of(&module(1000, &[600]), (&open, false));
            assert_eq!(names(&found), [Some("M-00000001")], "{display:?}");
        }
    }

    #[test]
    fn a_file_of_two_namespaces_goes_to_the_first_by_name_and_a_file_without_one_to_its_folder() {
        let spaces = vec![
            NamespaceFiles {
                name: "B.Two".to_owned(),
                paths: vec!["x.rs".to_owned(), "y.rs".to_owned()],
            },
            NamespaceFiles {
                name: "A.One".to_owned(),
                paths: vec!["x.rs".to_owned()],
            },
        ];
        let modules = module_of_path(spaces);
        let paths = ["y.rs", "x.rs", "docs/a.md", "README.md"].map(str::to_owned);
        let (files, left) = files_to_read(paths.to_vec(), &modules);
        let found: Vec<(&str, &str)> = files
            .iter()
            .map(|(path, module)| (path.as_str(), module.as_str()))
            .collect();
        assert_eq!(
            found,
            [
                ("README.md", "(files)/."),
                ("docs/a.md", "(files)/docs"),
                ("x.rs", "A.One"),
                ("y.rs", "B.Two"),
            ]
        );
        assert_eq!(left, 0);
    }

    #[test]
    fn files_beyond_the_limit_are_counted_as_left_over() {
        let paths: Vec<String> = (0..KNOWLEDGE_FILES_MAX + 7)
            .map(|number| format!("f{number:06}.rs"))
            .collect();
        let (files, left) = files_to_read(paths, &HashMap::new());
        assert_eq!((files.len(), left), (KNOWLEDGE_FILES_MAX, 7));
    }

    #[test]
    fn a_project_has_one_reading_at_a_time_and_the_place_comes_back() {
        let running = Arc::new(Running::default());
        let project = ProjectId::new(1);
        let slot = running.take(project);
        assert!(slot.is_some());
        assert!(running.take(project).is_none());
        assert!(running.take(ProjectId::new(2)).is_some());
        drop(slot);
        assert!(running.take(project).is_some());
    }
}
