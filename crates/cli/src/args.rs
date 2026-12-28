//! What the command line asks for, free of any parser type.

use std::ffi::OsString;
use std::path::PathBuf;

use crate::consts::{
    ARG_CONFIG, ARG_DATA_DIR, ARG_LANGUAGES, ARG_SET, BASE_PREFIX_BRANCH, BASE_PREFIX_COMMIT,
    BASE_PREFIX_RELEASE, BASE_PREFIX_TAG, LONG_FLAG_PREFIX, OVERRIDE_SEPARATOR,
};

/// Options that every command accepts.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct GlobalOptions {
    /// Folder for the database and the Git cache.
    pub data_dir: Option<PathBuf>,
    /// Folder with the language packs.
    pub languages_dir: Option<PathBuf>,
    /// User configuration file.
    pub config_file: Option<PathBuf>,
    /// Setting overrides as `(dotted key, raw TOML value)`, in the order given.
    pub overrides: Vec<(String, String)>,
}

impl GlobalOptions {
    /// The options as separate command line arguments, in the form the parser reads them again, so
    /// that a program started with them sees the same folders, file and settings (ADR 0071,
    /// decision 5). Every value is its own argument; nothing is joined for a shell.
    #[must_use]
    pub fn arguments(&self) -> Vec<OsString> {
        let flag = |name: &str| OsString::from(format!("{LONG_FLAG_PREFIX}{name}"));
        let paths = [
            (ARG_DATA_DIR, &self.data_dir),
            (ARG_LANGUAGES, &self.languages_dir),
            (ARG_CONFIG, &self.config_file),
        ];
        let mut arguments = Vec::new();
        for (name, value) in paths {
            if let Some(path) = value {
                arguments.push(flag(name));
                arguments.push(path.clone().into_os_string());
            }
        }
        for (key, value) in &self.overrides {
            arguments.push(flag(ARG_SET));
            arguments.push(OsString::from(format!("{key}{OVERRIDE_SEPARATOR}{value}")));
        }
        arguments
    }
}

/// Arguments of `codeskimr scan`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ScanArgs {
    /// A folder or a Git URL.
    pub source: String,
    /// Branch of a Git source.
    pub branch: Option<String>,
    /// Print the summary as JSON.
    pub json: bool,
    /// Keep running after the scan and re-scan whenever files change.
    pub watch: bool,
    /// Name of the stored credential that logs in to a Git source.
    pub credential: Option<String>,
    /// Display name of the project; it also renames a project that is registered already.
    pub name: Option<String>,
    /// Scan this state (a tag, a branch or a commit of the clone) as the base of a comparison
    /// instead of the project itself (ADR 0305).
    pub base: Option<Box<BaseArg>>,
}

/// Arguments of `codeskimr scope`: show the scope of a project, or change it first (ADR 0102).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ScopeArgs {
    /// Id of the project, or the folder or Git URL it was scanned from.
    pub project: String,
    /// Languages to leave out.
    pub without_languages: Vec<String>,
    /// Languages to take back in.
    pub with_languages: Vec<String>,
    /// Folders to leave out.
    pub without_folders: Vec<String>,
    /// Folders to take back in.
    pub with_folders: Vec<String>,
    /// Take everything back in before the other changes apply.
    pub reset: bool,
    /// Print the answer as JSON.
    pub json: bool,
}

impl ScopeArgs {
    /// Whether the command changes the scope; without a change it only shows it.
    #[must_use]
    pub fn changes(&self) -> bool {
        self.reset
            || [
                &self.without_languages,
                &self.with_languages,
                &self.without_folders,
                &self.with_folders,
            ]
            .iter()
            .any(|list| !list.is_empty())
    }
}

/// Arguments of `codeskimr mcp-stats` (ADR 0239): what agents do with the MCP tools.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct McpStatsArgs {
    /// Only the calls of this client.
    pub client: Option<String>,
    /// Only the calls of this tool.
    pub tool: Option<String>,
    /// Only the calls that failed.
    pub errors_only: bool,
    /// Only the calls of the last this many days.
    pub since_days: Option<u32>,
    /// Print the answer as JSON.
    pub json: bool,
}

/// Arguments of `codeskimr mcp-functions get` (ADR 0295): which MCP tools are on.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct McpFunctionsArgs {
    /// Folder of a scanned project; without it the switches of the app are shown.
    pub project: Option<PathBuf>,
    /// Print the answer as JSON.
    pub json: bool,
}

/// Arguments of `codeskimr mcp`.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct McpArgs {
    /// Folder of the scanned project; the current folder if absent.
    pub project: Option<PathBuf>,
    /// Offer only the core tools (`--tools core`, ADR 0241); all tools if false.
    pub core_tools: bool,
}

/// Arguments of `codeskimr agent-setup` (ADR 0248): the texts that set an agent up for a project.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct AgentSetupArgs {
    /// The project folder; the current folder if absent.
    pub project: Option<PathBuf>,
    /// Offer the agent only the short tool list (`--tools core`, ADR 0241).
    pub core_tools: bool,
    /// Print the answer as JSON.
    pub json: bool,
}

/// Arguments of `codeskimr serve`: none yet; the port comes from the setting `server.port`.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct ServeArgs;
/// Arguments of `codeskimr codes`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CodesArgs {
    /// The id of the code to explain, such as `SRC-201`; all codes are listed if it is `None`.
    pub code: Option<String>,
}

/// How `codeskimr check` prints its report (ADR 0159).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum CheckFormat {
    /// Text for people, in the language of the user.
    #[default]
    Text,
    /// One line of JSON.
    Json,
    /// Markdown for an issue or a comment, the same text as the button of the screen.
    Markdown,
    /// SARIF 2.1.0 for code scanning.
    Sarif,
}

/// Arguments of `codeskimr check`.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct CheckArgs {
    /// Files or folders to check, relative to the current folder; all of it if empty.
    pub paths: Vec<PathBuf>,
    /// How the report is printed.
    pub format: CheckFormat,
    /// Write every finding as the new baseline of known findings instead of reporting them
    /// (ADR 0142); needs the whole project, so it does not go with `paths`.
    pub update_baseline: bool,
    /// List the known findings of the baseline after the new ones.
    pub include_known: bool,
    /// Count warnings as errors for the exit code (ADR 0161).
    pub strict: bool,
}

/// Arguments of `codeskimr open`.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct OpenArgs {
    /// Only create the launch file and print its path; do not start a browser.
    pub no_browser: bool,
    /// Print the address with the one-time code instead of writing a launch file (opt-in, ADR 0088).
    /// The parser demands `no_browser` with it.
    pub print_url: bool,
}

/// Arguments of the bare `codeskimr`.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct StartArgs {
    /// Stay in this console window instead of running in the system tray (ADR 0067).
    pub console: bool,
    /// The start that the system makes at login (ADR 0271): the tray icon without a browser.
    pub autostart: bool,
}

/// Arguments of `codeskimr export`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ExportArgs {
    /// Id of the project, or the folder or Git URL it was scanned from.
    pub project: String,
    /// The HTML file to write.
    pub html: PathBuf,
}

/// The platforms that `credential login` can sign in to.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ProviderChoice {
    /// GitHub.
    GitHub,
    /// GitLab.
    GitLab,
}

/// What `codeskimr credential` is asked to do. The secret is never an argument: it is read from
/// the terminal without echo or from standard input.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CredentialAction {
    /// Stores or replaces the credential `id` for the user name `user`.
    Set {
        /// Name of the credential.
        id: String,
        /// User name that goes with the secret.
        user: String,
    },
    /// Removes the credential `id`.
    Delete {
        /// Name of the credential.
        id: String,
    },
    /// Signs in with the OAuth device flow and stores the token as the credential `id`.
    Login {
        /// Name of the credential.
        id: String,
        /// The platform.
        provider: ProviderChoice,
        /// Id of the OAuth application that is registered at the platform.
        client_id: String,
        /// Address of a self-managed installation, for example `https://git.example.com`.
        host: Option<String>,
    },
}

/// What `codeskimr level2` is asked to do. Both ways are local and interactive: nothing else, not
/// MCP, not the REST API, not a flag, can confirm level 2 (ADR 0033, decision 10).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Level2Action {
    /// Allows the indexers for the project after the user typed the confirmation word.
    Confirm {
        /// Id of the project, or the folder or Git URL it was scanned from.
        project: String,
        /// The window was opened by the server for the page in the browser (`--from-ui`,
        /// ADR 0071): it says so, and waits for Enter at the end. The consent is the same.
        from_ui: bool,
    },
    /// Forbids them again.
    Revoke {
        /// Id of the project, or the folder or Git URL it was scanned from.
        project: String,
    },
    /// Chooses the container engine of the project, or forgets the choice (ADR 0138).
    Container {
        /// Id of the project, or the folder or Git URL it was scanned from.
        project: String,
        /// The engine; `None` forgets the choice.
        engine: Option<ContainerEngineArg>,
    },
    /// Releases a daemon that runs as root for the containers of the project after the user typed
    /// its name, or takes the release back (ADR 0138, point 4).
    ContainerRoot {
        /// Id of the project, or the folder or Git URL it was scanned from.
        project: String,
        /// Take the release back instead of giving it.
        withdraw: bool,
    },
}

/// The container engines the command line names.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ContainerEngineArg {
    /// Docker Engine or Docker Desktop.
    Docker,
    /// Podman.
    Podman,
}

/// A symbol as the command line names it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SymbolArg {
    /// Kind label, such as `class` or `method`.
    pub kind: String,
    /// Qualified name.
    pub name: String,
    /// Parameter types, to tell overloads apart.
    pub parameters: Vec<String>,
}

/// Where a page of a list starts and how long it may be.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct PageArgs {
    /// Rows to skip.
    pub offset: Option<u32>,
    /// Rows to return.
    pub limit: Option<u32>,
}

/// The fields of an annotation that the command line can set. A field that is `None` is not sent.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct AnnotationFields {
    /// Title of a task.
    pub title: Option<String>,
    /// The text.
    pub text: Option<String>,
    /// Status of a task.
    pub status: Option<String>,
    /// Due date in seconds since the Unix epoch.
    pub due: Option<i64>,
    /// Assignee of a task.
    pub assignee: Option<String>,
}

/// Arguments of `codeskimr annotations list`. `project` is an id, or the folder or Git URL the
/// project was scanned from.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ListAnnotations {
    /// The project.
    pub project: String,
    /// Only this symbol.
    pub symbol: Option<SymbolArg>,
    /// Only this kind.
    pub kind: Option<String>,
    /// Only tasks in this status.
    pub status: Option<String>,
    /// The page.
    pub page: PageArgs,
    /// Print JSON.
    pub json: bool,
}

/// Arguments of `codeskimr annotations add`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AddAnnotation {
    /// The project.
    pub project: String,
    /// The symbol.
    pub symbol: SymbolArg,
    /// `critical`, `note` or `task`.
    pub kind: String,
    /// What it says.
    pub fields: AnnotationFields,
    /// Print JSON.
    pub json: bool,
}

/// Which fields `codeskimr annotations update` removes.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Clears {
    /// Remove the text.
    pub text: bool,
    /// Remove the due date.
    pub due: bool,
    /// Remove the assignee.
    pub assignee: bool,
}

/// Arguments of `codeskimr annotations update`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UpdateAnnotation {
    /// The project.
    pub project: String,
    /// Id of the annotation.
    pub id: u64,
    /// Assigns it to another symbol.
    pub symbol: Option<SymbolArg>,
    /// What to set.
    pub fields: AnnotationFields,
    /// What to remove.
    pub clears: Clears,
    /// Print JSON.
    pub json: bool,
}

/// Arguments of `codeskimr annotations remove` and `codeskimr alerts dismiss`: one id of a project.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ById {
    /// The project.
    pub project: String,
    /// Id of the annotation or the alert.
    pub id: u64,
    /// Print JSON.
    pub json: bool,
}

/// What `codeskimr annotations` is asked to do.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AnnotationsAction {
    /// Lists the annotations of a project.
    List(ListAnnotations),
    /// Adds an annotation.
    Add(AddAnnotation),
    /// Changes an annotation.
    Update(UpdateAnnotation),
    /// Deletes an annotation.
    Remove(ById),
}

/// Arguments of `codeskimr instructions list`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ListInstructions {
    /// The project.
    pub project: String,
    /// Print JSON.
    pub json: bool,
}

/// What `codeskimr instructions` is asked to do. The console only reads; writing and approving
/// need the UI (ADR 0153).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum InstructionsAction {
    /// Lists the instructions of a project.
    List(ListInstructions),
    /// Shows one instruction with its proposals.
    Get(ById),
}

/// Arguments of `codeskimr alerts list`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ListAlerts {
    /// The project.
    pub project: String,
    /// `open` or `dismissed`.
    pub state: Option<String>,
    /// Only these kinds.
    pub kinds: Vec<String>,
    /// The page.
    pub page: PageArgs,
    /// Print JSON.
    pub json: bool,
}

/// Arguments of `codeskimr alerts dismiss-all`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DismissAlerts {
    /// The project.
    pub project: String,
    /// Only these kinds.
    pub kinds: Vec<String>,
    /// The explicit confirmation (`--yes`).
    pub confirm: bool,
    /// Print JSON.
    pub json: bool,
}

/// What `codeskimr alerts` is asked to do.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AlertsAction {
    /// Lists the alerts of a project.
    List(ListAlerts),
    /// Dismisses one alert.
    Dismiss(ById),
    /// Dismisses every open alert of a filter.
    DismissAll(DismissAlerts),
}

/// What every query command takes: the project and the output form.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct QueryTarget {
    /// Id of the project, or the folder or Git URL it was scanned from; the project of the
    /// current folder if absent.
    pub project: Option<String>,
    /// Print JSON.
    pub json: bool,
}

/// Arguments of `codeskimr symbols`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SymbolsQuery {
    /// Part of the name.
    pub query: String,
    /// Only this kind.
    pub kind: Option<String>,
    /// Number of hits.
    pub limit: Option<u32>,
    /// Rows to skip, to read the next page (the `next_offset` of the answer).
    pub offset: Option<u32>,
    /// Project and output.
    pub target: QueryTarget,
}

/// Arguments of `codeskimr constants`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ConstantsQuery {
    /// Part of the constant name.
    pub query: String,
    /// Number of hits.
    pub limit: Option<u32>,
    /// Rows to skip, to read the next page (the `next_offset` of the answer).
    pub offset: Option<u32>,
    /// Project and output.
    pub target: QueryTarget,
}

/// Arguments of `codeskimr similar`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SimilarQuery {
    /// Id or qualified name of the function to compare; absent with a file.
    pub symbol: Option<String>,
    /// File with the code to compare; absent with a symbol.
    pub file: Option<String>,
    /// Id of the language pack the code of the file is written in.
    pub language: Option<String>,
    /// Smallest similarity in percent.
    pub min_similarity: Option<u32>,
    /// Number of hits.
    pub limit: Option<u32>,
    /// Rows to skip, to read the next page (the `next_offset` of the answer).
    pub offset: Option<u32>,
    /// Project and output.
    pub target: QueryTarget,
}

/// Arguments of `codeskimr usages`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UsagesQuery {
    /// Id or qualified name.
    pub symbol: String,
    /// `incoming` or `outgoing`.
    pub direction: Option<String>,
    /// Steps of the walk.
    pub depth: Option<u32>,
    /// References from tests count.
    pub include_tests: bool,
    /// Number of usages.
    pub limit: Option<u32>,
    /// Rows to skip, to read the next page (the `next_offset` of the answer).
    pub offset: Option<u32>,
    /// Project and output.
    pub target: QueryTarget,
}

/// Arguments of `codeskimr path` (ADR 0217).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PathQuery {
    /// Id or qualified name of the start.
    pub from: String,
    /// Id or qualified name of the target.
    pub to: String,
    /// Most steps of a path.
    pub depth: Option<u32>,
    /// Number of paths.
    pub paths: Option<usize>,
    /// References from tests count.
    pub include_tests: bool,
    /// Project and output.
    pub target: QueryTarget,
}

/// Arguments of `codeskimr impact`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ImpactQuery {
    /// Id or qualified name.
    pub symbol: String,
    /// Number of symbols.
    pub limit: Option<u32>,
    /// Rows to skip, to read the next page (the `next_offset` of the answer).
    pub offset: Option<u32>,
    /// Project and output.
    pub target: QueryTarget,
}

/// Arguments of `codeskimr context`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ContextQuery {
    /// Id or qualified name.
    pub symbol: String,
    /// `short`, `medium` or `long`.
    pub budget: Option<String>,
    /// Project and output.
    pub target: QueryTarget,
}

/// Arguments of `codeskimr unused`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UnusedQuery {
    /// `all`, `types` or `functions`.
    pub kind: Option<String>,
    /// Only symbols of this language pack.
    pub language: Option<String>,
    /// `likely`, `public` or `approximate`.
    pub assessment: Option<String>,
    /// `private`, `internal`, `public` or `approximate`.
    pub reason: Option<String>,
    /// Test code counts.
    pub include_tests: bool,
    /// Number of symbols.
    pub limit: Option<u32>,
    /// Rows to skip, to read the next page (the `next_offset` of the answer).
    pub offset: Option<u32>,
    /// Project and output.
    pub target: QueryTarget,
}

/// Arguments of `codeskimr tests`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TestsQuery {
    /// The symbol whose tests are listed; the code no test reaches if left out.
    pub symbol: Option<String>,
    /// `needs_test`, `not_reached`, `indirect` or `all`.
    pub filter: Option<String>,
    /// Only symbols with this visibility.
    pub visibility: Option<String>,
    /// Only symbols of this language pack.
    pub language: Option<String>,
    /// Count only ways of certain references.
    pub only_checked: bool,
    /// The column the list is sorted by before it is cut.
    pub sort: Option<String>,
    /// The largest value (or last text) first.
    pub descending: bool,
    /// Number of symbols.
    pub limit: Option<u32>,
    /// Rows to skip, to read the next page (the `next_offset` of the answer).
    pub offset: Option<u32>,
    /// Project and output.
    pub target: QueryTarget,
}

/// Arguments of `codeskimr rules`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RulesQuery {
    /// Number of violations listed per rule.
    pub limit: Option<u32>,
    /// Rows to skip, to read the next page (the `next_offset` of the answer).
    pub offset: Option<u32>,
    /// Updates the baseline instead of judging: every violation of now becomes known.
    pub hold: bool,
    /// Lists every place of every violation, not only the first.
    pub explain: bool,
    /// Project and output.
    pub target: QueryTarget,
}

/// Arguments of `codeskimr modules`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ModulesQuery {
    /// Merge the namespaces into their first `depth` segments; all of them if left out.
    pub depth: Option<u32>,
    /// Number of modules listed.
    pub limit: Option<u32>,
    /// Rows to skip, to read the next page (the `next_offset` of the answer).
    pub offset: Option<u32>,
    /// With `to`: the depending module of one dependency, whose places are listed instead.
    pub from: Option<String>,
    /// With `from`: the module that is depended on.
    pub to: Option<String>,
    /// Project and output.
    pub target: QueryTarget,
}

/// Arguments of `codeskimr layers suggest`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LayersSuggestQuery {
    /// The most layers proposed; the configured `graph.suggest_max_layers` if left out.
    pub max_layers: Option<u32>,
    /// Writes the proposal into the project file.
    pub write: bool,
    /// Writes over layers the project file has already.
    pub confirmed: bool,
    /// Project and output.
    pub target: QueryTarget,
}

/// Arguments of `codeskimr preview-rename`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RenameQuery {
    /// Id or qualified name of the symbol.
    pub symbol: String,
    /// The name it would get.
    pub new_name: String,
    /// Number of places and text lines listed.
    pub limit: Option<u32>,
    /// Rows to skip, to read the next page (the `next_offset` of the answer).
    pub offset: Option<u32>,
    /// Project and output.
    pub target: QueryTarget,
}

/// Arguments of `codeskimr scans`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ScansQuery {
    /// Project and output.
    pub target: QueryTarget,
}

/// Arguments of `codeskimr snapshots`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SnapshotsQuery {
    /// Project and output.
    pub target: QueryTarget,
}

/// Arguments of `codeskimr drift` (ADR 0219).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DriftQuery {
    /// Only the scans of the last days; all scans if `None`.
    pub window_days: Option<u32>,
    /// `scan`, `day` or `week`; `scan` if `None`.
    pub grouping: Option<String>,
    /// Project and output.
    pub target: QueryTarget,
}

/// Arguments of `codeskimr patterns`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PatternsQuery {
    /// Only the places of this pattern.
    pub pattern: Option<String>,
    /// `certain` or `probable`.
    pub certainty: Option<String>,
    /// The column the places are sorted by before they are cut.
    pub sort: Option<String>,
    /// The last text first.
    pub descending: bool,
    /// Number of places.
    pub limit: Option<u32>,
    /// Rows to skip, to read the next page (the `next_offset` of the answer).
    pub offset: Option<u32>,
    /// Project and output.
    pub target: QueryTarget,
}

/// Arguments of `codeskimr coupling` (ADR 0220).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CouplingQuery {
    /// Shared scans a pair needs at least.
    pub min_shared: Option<u32>,
    /// Only pairs without a dependency in the code.
    pub hidden: bool,
    /// Number of pairs.
    pub limit: Option<u32>,
    /// Rows to skip, to read the next page (the `next_offset` of the answer).
    pub offset: Option<u32>,
    /// Project and output.
    pub target: QueryTarget,
}

/// Arguments of `codeskimr syntax-errors`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SyntaxErrorsQuery {
    /// Project and output.
    pub target: QueryTarget,
}

/// Arguments of `codeskimr db-sizes`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DbSizesQuery {
    /// Project and output.
    pub target: QueryTarget,
}

/// Arguments of `codeskimr compact`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CompactQuery {
    /// Project and output.
    pub target: QueryTarget,
}

/// One side of `codeskimr compare-symbols` (ADR 0154).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SideArg {
    /// The id of a symbol.
    Symbol(u64),
    /// The qualified name of a symbol.
    Name(String),
    /// The lines of a file, `path:first-last`.
    Place {
        /// Path of the file, relative to the project folder.
        path: String,
        /// First line.
        first_line: u32,
        /// Last line.
        last_line: u32,
    },
}

/// Arguments of `codeskimr compare-symbols`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CompareSymbolsQuery {
    /// Project and output.
    pub target: QueryTarget,
    /// The left side.
    pub left: SideArg,
    /// The right side.
    pub right: SideArg,
    /// Lines that differ only in white space count as equal.
    pub ignore_whitespace: bool,
}

/// Arguments of `codeskimr explain` (ADR 0158).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ExplainQuery {
    /// Project and output.
    pub target: QueryTarget,
    /// The symbol: an id or a qualified name.
    pub symbol: String,
    /// The view: `flow`.
    pub mode: String,
}

/// Arguments of `codeskimr trace` (ADR 0311).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TraceQuery {
    /// Project and output.
    pub target: QueryTarget,
    /// The file that holds the trace, `-` for the standard input.
    pub file: String,
    /// The scan whose snapshot the trace is mapped onto; the newest if absent.
    pub scan: Option<u64>,
    /// The language: `csharp` or `java`; recognised from the text if absent.
    pub language: Option<String>,
}

/// What `codeskimr retention` changes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RetentionChange {
    /// List this many last scans.
    Count(u32),
    /// Go back to the default (`scans.recent_count`).
    Default,
}

/// Arguments of `codeskimr retention`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RetentionQuery {
    /// Project and output.
    pub target: QueryTarget,
    /// The change of the number of last scans listed (ADR 0155), `None` to only show it.
    pub recent: Option<RetentionChange>,
}

/// Arguments of `codeskimr bridges`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BridgesQuery {
    /// Project and output.
    pub target: QueryTarget,
}

/// Which side of the metric changes `codeskimr compare --metrics` prints.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MetricsSide {
    /// Both lists.
    Both,
    /// Only what got worse.
    Worse,
    /// Only what got better.
    Better,
}

impl MetricsSide {
    /// Which lists are printed: the worse ones, the better ones.
    #[must_use]
    pub const fn lists(self) -> (bool, bool) {
        (!matches!(self, Self::Better), !matches!(self, Self::Worse))
    }
}

/// What `codeskimr compare --metrics` is asked for (ADR 0114).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MetricsOptions {
    /// Which list is printed; the JSON always holds both.
    pub side: MetricsSide,
    /// Only objects in which one of these metrics moved; every judged metric if empty.
    pub only: Vec<String>,
    /// `module`, `type` or `member`; `member` if left out.
    pub level: Option<String>,
    /// Whether test code is looked at too.
    pub include_tests: bool,
}

/// Which symbols `compare` and `change` list; empty fields let everything pass (#826).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ChangeFilterArgs {
    /// Text that the qualified name contains, ignoring case.
    pub name: Option<String>,
    /// `added`, `changed`, `removed` or `moved`.
    pub cause: Option<String>,
    /// The kind of the symbol.
    pub kind: Option<String>,
    /// Only symbols that are visible everywhere.
    pub public_only: bool,
    /// Only symbols with places that no change touches.
    pub only_open: bool,
    /// Only symbols that an older one of several `--target` snapshots has (ADR 0278).
    pub in_between: bool,
}

/// The base of `compare` and `change`: a snapshot, or a state a scan read (ADR 0263).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum BaseArg {
    /// The id of a snapshot.
    Snapshot(u64),
    /// A tag, as in `tag:v1.0`.
    Tag(String),
    /// A commit, whole or the start of its hash, as in `commit:3fa9c21`.
    Commit(String),
    /// A branch, as in `branch:main`.
    Branch(String),
    /// A release, as in `release:v1.0.0` (ADR 0290).
    Release(String),
}

impl BaseArg {
    /// Reads `4`, `tag:v1.0`, `commit:3fa9c21`, `branch:main` or `release:v1.0.0`.
    ///
    /// # Errors
    /// The text of the failure to read a snapshot id, if it names no state.
    pub fn parse(text: &str) -> Result<Self, String> {
        let named = |prefix: &str| text.strip_prefix(prefix).map(str::to_owned);
        if let Some(tag) = named(BASE_PREFIX_TAG) {
            Ok(Self::Tag(tag))
        } else if let Some(commit) = named(BASE_PREFIX_COMMIT) {
            Ok(Self::Commit(commit))
        } else if let Some(branch) = named(BASE_PREFIX_BRANCH) {
            Ok(Self::Branch(branch))
        } else if let Some(release) = named(BASE_PREFIX_RELEASE) {
            Ok(Self::Release(release))
        } else {
            text.parse::<u64>()
                .map(Self::Snapshot)
                .map_err(|error| error.to_string())
        }
    }
}

/// Arguments of `codeskimr compare` and `codeskimr change`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CompareQuery {
    /// Which symbols to list.
    pub filter: ChangeFilterArgs,
    /// The older scan: a snapshot id or a tag, commit or branch a scan read (ADR 0263); the scan
    /// before the newer one if left out.
    pub base: Option<BaseArg>,
    /// Snapshot id of the newer scan; the newest scan if left out.
    pub newer: Option<u64>,
    /// More snapshot ids that form one target together with `newer` (ADR 0278).
    pub more_newer: Vec<u64>,
    /// Print Markdown for a comment on a pull request (`change` only); never with `--json`.
    pub markdown: bool,
    /// The metric changes instead of the changed symbols (`compare --metrics` only).
    pub metrics: Option<MetricsOptions>,
    /// Project and output.
    pub target: QueryTarget,
}

/// What `codeskimr symbols`, `usages`, `impact`, `context`, `unused`, `rules` and `preview-rename` are asked
/// to do. The
/// limits and defaults are the configured ones of the MCP tools, so the answers are the same.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum QueryAction {
    /// Searches symbols by name.
    Symbols(SymbolsQuery),
    /// Lists where a symbol is used, or what it uses.
    Usages(UsagesQuery),
    /// Finds the shortest call path between two symbols.
    Path(PathQuery),
    /// Lists what a change of a symbol can reach.
    Impact(ImpactQuery),
    /// Gives signature, callers, dependencies, files and notes of a symbol.
    Context(ContextQuery),
    /// Lists the symbols for which no usage was found, with the reason.
    Unused(UnusedQuery),
    /// Says which tests reach a symbol and which code no test reaches.
    Tests(TestsQuery),
    /// Judges the architecture rules of the project; fails only for new violations.
    Rules(RulesQuery),
    /// Shows what a new name for a symbol would hit; changes nothing.
    Rename(RenameQuery),
    /// Shows the modules with cycles, coupling and stability.
    Modules(ModulesQuery),
    /// Proposes layers from the dependencies; writes them only with `--write`.
    LayersSuggest(LayersSuggestQuery),
    /// Finds constants and keys by name.
    Constants(ConstantsQuery),
    /// Finds functions that resemble a function or a piece of code.
    Similar(SimilarQuery),
    /// Lists the retained scans of the project.
    Scans(ScansQuery),
    /// Lists the kept snapshots of the project (ADR 0155).
    Snapshots(SnapshotsQuery),
    /// Shows the drift of the architecture over the scans (ADR 0219).
    Drift(DriftQuery),
    /// Lists the design patterns that the structure of the newest scan shows.
    Patterns(PatternsQuery),
    /// Lists the files that change in the same scans (ADR 0220).
    Coupling(CouplingQuery),
    /// Lists the files of the newest scan that were read with syntax errors.
    SyntaxErrors(SyntaxErrorsQuery),
    /// Lists the room the tables and indexes of the file of the project take.
    DbSizes(DbSizesQuery),
    /// Writes the database file of the project anew without its free pages.
    Compact(CompactQuery),
    /// Shows or sets how many scans the project keeps.
    Retention(RetentionQuery),
    /// Lists the bridge rules of the project and what they link.
    Bridges(BridgesQuery),
    /// Compares two retained scans.
    Compare(CompareQuery),
    /// Shows what the difference between two retained scans hits.
    Change(CompareQuery),
    /// Shows the code of two symbols or places side by side (ADR 0154).
    CompareSymbols(CompareSymbolsQuery),
    /// Explains the code of a symbol (ADR 0158).
    Explain(ExplainQuery),
    /// Maps a pasted stack trace onto the symbols of a snapshot (ADR 0311).
    Trace(TraceQuery),
}

impl QueryAction {
    /// The project and the output form, whichever command it is.
    #[must_use]
    pub const fn target(&self) -> &QueryTarget {
        match self {
            Self::Symbols(SymbolsQuery { target, .. })
            | Self::Usages(UsagesQuery { target, .. })
            | Self::Path(PathQuery { target, .. })
            | Self::Impact(ImpactQuery { target, .. })
            | Self::Context(ContextQuery { target, .. })
            | Self::Unused(UnusedQuery { target, .. })
            | Self::Tests(TestsQuery { target, .. })
            | Self::Rules(RulesQuery { target, .. })
            | Self::Rename(RenameQuery { target, .. })
            | Self::Modules(ModulesQuery { target, .. })
            | Self::LayersSuggest(LayersSuggestQuery { target, .. })
            | Self::Constants(ConstantsQuery { target, .. })
            | Self::Similar(SimilarQuery { target, .. })
            | Self::Patterns(PatternsQuery { target, .. })
            | Self::Coupling(CouplingQuery { target, .. })
            | Self::Scans(ScansQuery { target })
            | Self::Snapshots(SnapshotsQuery { target })
            | Self::Drift(DriftQuery { target, .. })
            | Self::SyntaxErrors(SyntaxErrorsQuery { target })
            | Self::DbSizes(DbSizesQuery { target })
            | Self::Compact(CompactQuery { target })
            | Self::Retention(RetentionQuery { target, .. })
            | Self::Bridges(BridgesQuery { target })
            | Self::Compare(CompareQuery { target, .. })
            | Self::Change(CompareQuery { target, .. })
            | Self::CompareSymbols(CompareSymbolsQuery { target, .. })
            | Self::Explain(ExplainQuery { target, .. })
            | Self::Trace(TraceQuery { target, .. }) => target,
        }
    }
}

/// The command to run.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Action {
    /// `codeskimr symbols`, `usages`, `impact`, `context` or `unused`.
    Query(Box<QueryAction>),
    /// `codeskimr annotations`.
    Annotations(Box<AnnotationsAction>),
    /// `codeskimr alerts`.
    Alerts(Box<AlertsAction>),
    /// `codeskimr instructions`.
    Instructions(Box<InstructionsAction>),
    /// `codeskimr credential`.
    Credential(CredentialAction),
    /// `codeskimr level2`.
    Level2(Level2Action),
    /// `codeskimr` without a command: start the server and open the browser, in the tray where
    /// the system has one.
    Start(StartArgs),
    /// `codeskimr scan <source>`.
    Scan(ScanArgs),
    /// `codeskimr mcp`.
    Mcp(McpArgs),
    /// `codeskimr serve`.
    Serve(ServeArgs),
    /// `codeskimr check`.
    Check(CheckArgs),
    /// `codeskimr codes`.
    Codes(CodesArgs),
    /// `codeskimr open`.
    Open(OpenArgs),
    /// `codeskimr export`.
    Export(ExportArgs),
    /// `codeskimr scope`.
    Scope(ScopeArgs),
    /// `codeskimr mcp-stats`.
    McpStats(McpStatsArgs),
    /// `mcp-functions get`.
    McpFunctions(McpFunctionsArgs),
    /// `codeskimr agent-setup`.
    AgentSetup(AgentSetupArgs),
}

/// A parsed command line.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Invocation {
    /// Options of every command.
    pub global: GlobalOptions,
    /// The command.
    pub action: Action,
}

/// The result of parsing: a request to run, or text to show (help, version) before exiting.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Parsed {
    /// Run this request.
    Run(Invocation),
    /// Print this text to standard output and exit successfully.
    Display(String),
}
