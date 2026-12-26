//! Running an external indexer for level 2 references (ADR 0033, decisions 1, 8 and 11; adapter:
//! `codeskimr_indexer`).
//!
//! Only the data lives here. What to run, which version it needs and how to install it is
//! language knowledge and comes from the language pack; the limits come from the configuration.

use std::any::Any;
use std::path::{Path, PathBuf};
use std::time::Duration;

use codeskimr_domain::{LanguageId, RelativePath, SymbolKind};

use crate::cancel::CancelToken;
use crate::consts::PROJECT_FILE_WILDCARD;
use crate::error::CodedError;

use super::{RunPermit, ToolVersion};

pub use crate::consts::{
    PLACEHOLDER_CONFIG, PLACEHOLDER_FILES, PLACEHOLDER_OUTPUT, PLACEHOLDER_PACKAGE,
    PLACEHOLDER_PROJECT, PLACEHOLDER_PROXY_HOST, PLACEHOLDER_PROXY_PORT, PLACEHOLDER_SCRIPT,
    PLACEHOLDER_SEPARATOR,
};

/// One program the user has to install: the indexer itself or a tool of the language's toolchain.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct ToolSpec {
    /// Name of the executable, looked up in the `PATH` of the user (never in the project).
    pub program: String,
    /// Arguments that make it print its version.
    pub version_args: Vec<String>,
    /// Oldest version that works.
    pub min_version: ToolVersion,
    /// The version the pack was checked with, if it names one (ADR 0180): a tool that is ready but
    /// has another version is `not_tested`.
    pub tested_version: Option<ToolVersion>,
    /// The name of an npm package that is installed globally instead of a program on the `PATH`
    /// (`@abaplint/core`, ADR 0180): the check asks `npm root -g` for the folder and reads the
    /// version from the `package.json` in it; `program` then only names the tool in messages.
    /// Empty for an ordinary program.
    pub npm_package: String,
}

/// How to run the indexer of one language, from `[indexer]` of the language pack.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct IndexerSpec {
    /// Name of the indexer for messages, such as `scip-dotnet`.
    pub name: String,
    /// The indexer program.
    pub indexer: ToolSpec,
    /// What else has to be installed, such as the SDK or the runtime.
    pub toolchain: Vec<ToolSpec>,
    /// Arguments of the indexer. `{project}` and `{output}` are replaced; the indexer runs with the
    /// project root as its working folder and must write its index to `{output}`.
    pub args: Vec<String>,
    /// Names of environment variables the indexer needs besides the base list of the adapter.
    pub env_allow: Vec<String>,
    /// Folders the indexer needs from the real home of the user, as (variable, path below the
    /// home): the indexer runs with an empty home, so the variable names the folder explicitly
    /// (`CARGO_HOME` for `.cargo`). It is set only if the application did not pass the variable
    /// itself and the folder exists.
    pub home_dirs: Vec<(String, String)>,
    /// Variables set to a fixed value, such as the switch that stops `rustup` from installing a
    /// toolchain by itself.
    pub env: Vec<(String, String)>,
    /// Variables whose value depends on the memory limit of the run: `{heap_mb}` in the value is
    /// replaced by the share of the limit that a managed heap may use (Node.js stops with
    /// "heap out of memory" at about 4 GB unless it is told more).
    pub memory_env: Vec<(String, String)>,
    /// Texts of the console output of a failed run that say the indexer ran out of memory by its
    /// own count (Node.js: "JavaScript heap out of memory"); such a run ends as a memory limit,
    /// not as a plain failure. Empty: a failed run stays a failure.
    pub memory_markers: Vec<String>,
    /// Texts of the console output of a failed run that say the indexer found nothing to index
    /// (scip-typescript: "no files got indexed"); such a run is no failure but a hint, like too
    /// little material (ADR 0170). Empty: a failed run stays a failure.
    pub empty_markers: Vec<String>,
    /// File names that the indexer needs in the project folder (`Cargo.toml`); a name that starts
    /// with `*` matches a file name ending in the rest (`*.sln`). Empty: the indexer needs none.
    pub project_files: Vec<String>,
    /// File names whose folders are workspaces of the indexer, for an indexer that names no
    /// `project_files` (`tsconfig.json`): with one of them in the project folder or above it, the
    /// indexer runs once at the root; otherwise in the outermost folders that hold one; and in a
    /// project that has none, once at the root, as without this list (ADR 0285). Unlike
    /// `project_files` they do not mark a folder as a project in the scope page.
    pub workspace_files: Vec<String>,
    /// Folders of the project that the indexer or its build tool writes into (`obj`, `bin`); the
    /// scan summary names them (ADR 0164). Empty: it writes nowhere into the project.
    pub writes_folders: Vec<String>,
    /// Files that the indexer writes into the folder of the run for its own use and removes at the
    /// end (`tsconfig.json` of `--infer-tsconfig`). A run that did not end normally leaves them
    /// behind, and they would count as part of the project (the state of the `tsconfig.json`
    /// files is part of the naming rules of a scan, ADR 0146), so the runner removes a file of
    /// this list that was not there before the run. Empty: the indexer leaves no such file.
    pub scratch_files: Vec<String>,
    /// How the user installs the indexer, shown when it is missing.
    pub install_hint: String,
    /// What the index says a definition is, by the name of its SCIP kind (`SymbolInformation.kind`),
    /// mapped onto the symbol kinds of the model. Level 2 creates symbols only for these kinds
    /// (ADR 0055); a language without a table gets none.
    pub symbol_kinds: Vec<(String, SymbolKind)>,
    /// The name of an embedded script that the runner writes into the folder of the run and that
    /// `{script}` stands for (ADR 0180). Empty: the indexer is a program of the user.
    pub script: String,
    /// For an indexer that reads the files it indexes from a configuration (`tsconfig.json`): the
    /// text of a configuration for the files that no other run covered, in which `{files_json}`
    /// stands for the list of their absolute paths as a JSON array (ADR 0298). Empty: no such run.
    pub config: String,
    /// Whether this is the run for the files that no other run covered (`[[indexer.second_run]]`
    /// with a `config`, ADR 0298), not a run for another operating system (ADR 0266).
    pub rest_run: bool,
    /// The separator of qualified names of the language (`::` for Rust), which joins the name of
    /// a created symbol to the qualified name of its parent.
    pub separator: String,
    /// The file name of the root that wins when the index gives one module symbol to several
    /// files of a package and the folders do not decide (`lib.rs` for Rust, ADR 0061); empty if
    /// the pack names none.
    pub library_root: String,
    /// Whether the language pack names symbols after the path of their file (`file_in_names`), so
    /// that the holders of a name may only repeat that path (issue #2247).
    pub names_after_file: bool,
    /// How to run it in a container; `None`: the language has no container run.
    pub container: Option<ContainerPlan>,
    /// The pack says the indexer needs no network (`network = "off"`, ADR 0180). Only a container
    /// run enforces it (no network at all); a native run cannot, and the confirmation text of
    /// level 2 says that native indexers are not sandboxed. The container run reads it: no
    /// network at all, no internal network and no proxy, even if hosts are named (issue #1357).
    pub network_off: bool,
}

/// How the indexer runs in a container, from `[indexer.container]` of the language pack
/// (ADR 0138). Without it the language has no container run.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct ContainerPlan {
    /// The image, named by its digest (`name@sha256:<64 hex>`).
    pub image: String,
    /// Variables set in the container, such as `JVM_VERSION`.
    pub env: Vec<(String, String)>,
    /// Hosts the egress proxy lets through for the restore of dependencies (port 443 only).
    pub allowed_hosts: Vec<String>,
    /// The name of the compilation database that the runner puts into the project folder of the
    /// container (`compile_commands.json`), after it has read, rewritten and checked the one of
    /// the project (ADR 0186). Empty: the indexer needs none.
    pub compile_db: String,
}

/// Whether the file name `name` is the one `wanted` names; `*` at the start of `wanted` matches
/// any prefix (`*.sln`).
#[must_use]
pub fn matches_project_file(wanted: &str, name: &str) -> bool {
    wanted
        .strip_prefix(PROJECT_FILE_WILDCARD)
        .map_or_else(|| wanted == name, |suffix| name.ends_with(suffix))
}

/// Limits of one run, from `level2.*` of the configuration.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct IndexLimits {
    /// Longest run time; then the process group is killed.
    pub timeout: Duration,
    /// Most memory of the whole process tree, in bytes.
    pub max_memory_bytes: u64,
    /// Most bytes written in total: console output and files of the output folder.
    pub max_output_bytes: u64,
}

/// Limits of the import of one index, from `level2.*` of the configuration (ADR 0167).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ImportLimits {
    /// Largest index file that is read, in bytes.
    pub max_index_bytes: u64,
    /// Smallest share of mapped uses among the uses of project symbols, from 0 to 1.
    pub min_mapped: f64,
    /// Fewest uses of project symbols an index must hold for a verdict; fewer is the hint
    /// `RES-305` (ADR 0170). 0 asks for none.
    pub min_project_uses: u32,
    /// Smallest share of the lines of code of the project that a language must hold for a failed
    /// import (`RES-302`) to count; below it the hint `RES-305` is given (ADR 0254). 0 asks for
    /// none.
    pub min_language_share: f64,
    /// Most symbols the import may create.
    pub max_created_symbols: u32,
}

/// What to run for one language of one project.
#[derive(Debug, Clone, Copy)]
pub struct IndexJob<'a> {
    /// The language the index is for.
    pub language: &'a LanguageId,
    /// How to run its indexer.
    pub spec: &'a IndexerSpec,
    /// The limits of the run.
    pub limits: IndexLimits,
    /// The folder below the project root in which the indexer runs (a workspace, ADR 0100); `None`
    /// is the project root itself. The index names its files relative to this folder.
    pub workspace: Option<&'a RelativePath>,
    /// The files of the language that the index is for, relative to the project root; written to
    /// the file that `{files}` stands for.
    pub files: &'a [RelativePath],
    /// Proof that consent and permission were checked, and the folder of the project the indexer
    /// runs in. The runner reads the consent once more before it starts the process.
    pub permit: &'a RunPermit,
}

/// Why a tool is not usable.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ToolIssue {
    /// The program is not found.
    Missing,
    /// It is found, but its version command fails: it crashes or does not start.
    NotRunnable {
        /// What it printed about the failure, shortened and redacted; empty if it printed nothing.
        output: String,
    },
    /// It is found but older than required, or its version cannot be read.
    TooOld {
        /// What it reports, shortened and redacted; empty if the output has no version.
        found: String,
        /// What the language pack requires.
        required: ToolVersion,
    },
}

/// One tool that is not usable.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ToolProblem {
    /// Name of the program.
    pub program: String,
    /// What is wrong.
    pub issue: ToolIssue,
}

/// A tool that was found and is new enough, with the version it reported.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ToolSeen {
    /// Name of the program.
    pub program: String,
    /// The version it reported.
    pub version: ToolVersion,
}

/// Whether an indexer can run on this machine.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum IndexerStatus {
    /// The indexer and its toolchain are installed in a usable version.
    Ready {
        /// The version of every tool.
        found: Vec<ToolSeen>,
    },
    /// Something is missing or too old; level 1 stays.
    Unavailable {
        /// What is wrong.
        problems: Vec<ToolProblem>,
        /// The tools that are fine, with their versions.
        found: Vec<ToolSeen>,
    },
}

impl IndexerStatus {
    /// Ready, without versions (a runner that does not report them).
    #[must_use]
    pub const fn ready() -> Self {
        Self::Ready { found: Vec::new() }
    }

    /// Unavailable, without versions of the other tools.
    #[must_use]
    pub fn unavailable(problems: Vec<ToolProblem>) -> Self {
        Self::Unavailable {
            problems,
            found: Vec::new(),
        }
    }

    /// The tools that are not usable; empty if the indexer is ready.
    #[must_use]
    pub fn problems(&self) -> &[ToolProblem] {
        match self {
            Self::Ready { .. } => &[],
            Self::Unavailable { problems, .. } => problems,
        }
    }

    /// The tools that were found and are new enough, with their versions.
    #[must_use]
    pub fn found(&self) -> &[ToolSeen] {
        match self {
            Self::Ready { found } | Self::Unavailable { found, .. } => found,
        }
    }
}

/// The index file of a finished run. The folder it lives in is removed when this value is dropped.
pub struct IndexArtifact {
    path: PathBuf,
    // Held only for its `Drop`: removes the temporary output folder.
    _guard: Box<dyn Any + Send + Sync>,
}

impl IndexArtifact {
    /// An index at `path` that stays until `guard` is dropped.
    #[must_use]
    pub fn new(path: PathBuf, guard: Box<dyn Any + Send + Sync>) -> Self {
        Self {
            path,
            _guard: guard,
        }
    }

    /// The index file.
    #[must_use]
    pub fn path(&self) -> &Path {
        &self.path
    }
}

impl std::fmt::Debug for IndexArtifact {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_tuple(std::any::type_name::<Self>())
            .field(&self.path)
            .finish()
    }
}

/// Runs the indexer of a language. The job carries the [`RunPermit`] that only
/// [`crate::level2::authorize_run`] hands out.
pub trait IndexRunner: Send + Sync {
    /// Checks, without running any project code, whether the indexer and its toolchain exist and
    /// have a usable version. Every tool that is usable is reported with the version it printed.
    fn check(&self, spec: &IndexerSpec) -> IndexerStatus;

    /// Where `program` is found on the search path of the user, for a listing. `None` if it is
    /// not found, or if the runner cannot tell.
    fn locate(&self, _program: &str) -> Option<String> {
        None
    }

    /// Where `tool` of `spec` is found, for a listing: the program on the search path, or for a
    /// tool that is an npm package the folder of the package. `None` if it is not found.
    fn locate_tool(&self, _spec: &IndexerSpec, tool: &ToolSpec) -> Option<String> {
        self.locate(&tool.program)
    }

    /// Whether the project folder holds a file that `spec` needs (`IndexerSpec::project_files`);
    /// true if the spec names none or the runner cannot tell.
    fn has_project_file(&self, _spec: &IndexerSpec, _root: &Path) -> bool {
        true
    }

    /// The folders in which `spec` has to run so that it finds its project files, for the source
    /// `files` of its languages (paths relative to `root`); `None` is the project root. A folder
    /// above or at the root that holds a project file gives one run for the whole project; else
    /// every outermost folder below the root that holds one and has source files gives one run
    /// (a Cargo workspace or a solution in a subfolder, ADR 0100). Empty if there is nowhere the
    /// indexer could find a project file.
    fn workspaces(
        &self,
        spec: &IndexerSpec,
        root: &Path,
        _files: &[&RelativePath],
    ) -> Vec<Option<RelativePath>> {
        if self.has_project_file(spec, root) {
            vec![None]
        } else {
            Vec::new()
        }
    }

    /// Runs the indexer once and returns its index file.
    ///
    /// # Errors
    /// `SEC-301` if the consent was withdrawn since the permit was issued, `RES-201` if a tool is missing or too old, `RES-502` on timeout, `RES-503` when the output
    /// limit is exceeded, `RES-504` when the memory limit is exceeded, `RES-601` if it cannot be
    /// started or ends with an error, `PRJ-303` if `cancel` was raised. The process group is gone
    /// in every case.
    fn run(&self, job: &IndexJob<'_>, cancel: &CancelToken) -> Result<IndexArtifact, CodedError>;
}
