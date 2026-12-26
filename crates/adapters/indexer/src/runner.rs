//! The adapter behind the [`IndexRunner`] port.

use codeskimr_shared::INDEX_FILE_NAME;
use std::collections::{BTreeSet, HashMap};
use std::ffi::OsString;
use std::path::{Path, PathBuf};
use std::sync::OnceLock;
use std::time::SystemTime;

use codeskimr_application::cancel::CancelToken;
use codeskimr_application::error::CodedError;
use codeskimr_application::ports::{
    IndexArtifact, IndexJob, IndexRunner, IndexerSpec, IndexerStatus, PLACEHOLDER_CONFIG,
    PLACEHOLDER_FILES, PLACEHOLDER_OUTPUT, PLACEHOLDER_PACKAGE, PLACEHOLDER_PROJECT,
    PLACEHOLDER_SCRIPT, PLACEHOLDER_SEPARATOR, ToolProblem, ToolSeen, ToolSpec,
    matches_project_file,
};
use codeskimr_codes::Coded;
use codeskimr_domain::RelativePath;
use tempfile::TempDir;

use crate::consts::{
    BYTES_PER_MB, EXCERPT_BYTES, HEAP_SHARE_PERCENT, HOME_DIR_NAME, LOG_CODE, LOG_EXCERPT,
    LOG_FILE, LOG_INDEXER, LOG_PROJECT, NODE_PATH_ENV, OUTPUT_DIR_PREFIX, PATH_ENV, PERCENT,
    PERMISSION_GRANT_ASSIGN, PERMISSION_GRANT_PREFIX, PERMISSION_LIST_MARKS,
    PERMISSION_PATH_REFUSED, PLACEHOLDER_HEAP_MB, SCRATCH_DIR_NAME, SCRATCH_FILE_MAX_BYTES,
    SCRATCH_REMOVED_EVENT, SURVIVED_CODE,
};
use crate::env::{self, Environment, Folders};
use crate::error::{FailureReason, IndexerError};
use crate::inputs::{self, Inputs};
use crate::orphans;
use crate::package::{self, Installed};
use crate::process::{Finished, Launch, Limits, RunError, Stop, run_guarded};
use crate::redact::{Redact, excerpt};
use crate::tools::{Probe, check_tool, resolve};

/// Runs indexers as child processes. The temporary output of every run lives in a folder inside
/// `data_dir` that is removed when the returned [`IndexArtifact`] is dropped.
pub struct ProcessIndexRunner {
    data_dir: PathBuf,
    redact: Redact,
    /// The environment of the application, read once; the allow list picks from it.
    source_env: Vec<(OsString, OsString)>,
    /// Set once the folders that an earlier, killed application left behind were cleaned up.
    swept: OnceLock<()>,
}

impl ProcessIndexRunner {
    /// A runner that keeps its temporary folders in `data_dir` and passes everything the indexer
    /// printed through `redact` before it is logged or put in an error.
    #[must_use]
    pub fn new(data_dir: PathBuf, redact: Redact) -> Self {
        Self {
            data_dir,
            redact,
            source_env: std::env::vars_os().collect(),
            swept: OnceLock::new(),
        }
    }

    /// The same runner, taking the variables to pick from out of `source_env` instead of the
    /// environment of this process (for tests and for a composition root that has its own).
    #[must_use]
    pub fn with_environment(mut self, source_env: Vec<(OsString, OsString)>) -> Self {
        self.source_env = source_env;
        self
    }

    fn environment(&self, spec: &IndexerSpec, folders: &Folders<'_>) -> Environment {
        env::build(self.source_env.iter().cloned(), spec, folders)
    }

    /// Runs `ask` with a probe that looks outside every project: in the environment of `spec`, from
    /// the data folder.
    fn with_neutral_probe<T>(&self, spec: &IndexerSpec, ask: impl FnOnce(&Probe<'_>) -> T) -> T {
        let neutral = if self.data_dir.is_dir() {
            self.data_dir.clone()
        } else {
            std::env::temp_dir()
        };
        let root = neutral.clone();
        let environment = self.environment(
            spec,
            &Folders {
                scratch: &neutral,
                home: &neutral,
                project_root: &root,
            },
        );
        ask(&Probe {
            env: &environment,
            redact: self.redact,
            neutral_dir: &neutral,
            project_root: &root,
            npm_home: &env::real_home_variables(&self.source_env),
        })
    }

    /// Asks every tool of `spec` once: what is wrong, and the version of every tool that is fine.
    fn examine(spec: &IndexerSpec, probe: &Probe<'_>) -> (Vec<ToolProblem>, Vec<ToolSeen>) {
        let mut problems = Vec::new();
        let mut found = Vec::new();
        for tool in std::iter::once(&spec.indexer).chain(&spec.toolchain) {
            // A tool that is an npm package is looked up by its package, not on the `PATH`.
            let checked = if tool.npm_package.is_empty() {
                check_tool(tool, probe)
            } else {
                package::check(tool, probe)
            };
            match checked {
                Ok(seen) => found.push(seen),
                Err(problem) => problems.push(problem),
            }
        }
        (problems, found)
    }

    fn excerpt(&self, finished: &Finished) -> String {
        let console = [finished.stdout_text(), finished.stderr_text()].concat();
        excerpt(&console, EXCERPT_BYTES, self.redact)
    }

    fn execute(
        &self,
        job: &IndexJob<'_>,
        cancel: &CancelToken,
    ) -> Result<IndexArtifact, IndexerError> {
        // Once per start: what an application that was killed left running and in the data folder.
        self.swept.get_or_init(|| orphans::sweep(&self.data_dir));
        // A compilation database is foreign input that only the container run checks (ADR 0186).
        if job
            .spec
            .container
            .as_ref()
            .is_some_and(|plan| !plan.compile_db.is_empty())
        {
            return Err(failed(FailureReason::NeedsContainer, String::new()));
        }
        let output = OutputDir::create(&self.data_dir)?;
        let environment = self.environment(
            job.spec,
            &Folders {
                scratch: &output.scratch,
                home: &output.home,
                project_root: job.permit.project_root(),
            },
        );
        let npm_home = env::real_home_variables(&self.source_env);
        let probe = Probe {
            env: &environment,
            redact: self.redact,
            neutral_dir: &output.scratch,
            project_root: job.permit.project_root(),
            npm_home: &npm_home,
        };
        let (problems, _) = Self::examine(job.spec, &probe);
        if !problems.is_empty() {
            return Err(IndexerError::Unavailable(problems));
        }
        let launch = Self::prepare(job, (&environment, &probe), &output)?;
        self.run_launched(job, &launch, cancel, output)
    }

    /// Writes the inputs and builds the command: the script is compared with the embedded text and
    /// the consent read again right before the start.
    fn prepare(
        job: &IndexJob<'_>,
        (environment, probe): (&Environment, &Probe<'_>),
        output: &OutputDir,
    ) -> Result<Launch, IndexerError> {
        let inputs = inputs::write(output.dir.path(), job)?;
        let installed = installed_package(job.spec, probe);
        let launch = launch_of(
            job,
            environment,
            output,
            &Prepared {
                inputs: &inputs,
                installed: installed.as_ref(),
            },
        )?;
        // The script is compared with the embedded text once more, right before the start.
        inputs.verify()?;
        // Consent is read again right before the process starts: it may have been withdrawn, or
        // the project pointed elsewhere, since the permit was issued.
        job.permit.recheck().map_err(IndexerError::NotConfirmed)?;
        Ok(launch)
    }

    /// Runs the process and turns its end into the result; a leader that outlived the kill keeps
    /// the run folder for the sweep.
    fn run_launched(
        &self,
        job: &IndexJob<'_>,
        launch: &Launch,
        cancel: &CancelToken,
        output: OutputDir,
    ) -> Result<IndexArtifact, IndexerError> {
        let (error, survived) = match run_guarded(launch, cancel) {
            Ok(finished) => return self.finish(job.spec, &finished, output),
            Err(RunError::Io(cause)) => (io_failure(&cause), false),
            Err(RunError::Watch { cause, survived }) => (io_failure(&cause), survived),
            Err(RunError::Stopped {
                stop,
                survived,
                console,
            }) => (
                stopped(stop, excerpt(&console, EXCERPT_BYTES, self.redact)),
                survived,
            ),
        };
        if survived {
            Self::keep_for_sweep(&job.spec.name, output);
        }
        Err(error)
    }

    /// The leader outlived the kill: the folder with the notes stays, so that the next start finds
    /// the process and ends it. Nothing of the indexer's output or of paths goes into the log.
    fn keep_for_sweep(name: &str, output: OutputDir) {
        drop(output.dir.keep());
        tracing::warn!({ LOG_INDEXER } = %name, { LOG_CODE } = SURVIVED_CODE);
    }

    fn finish(
        &self,
        spec: &IndexerSpec,
        finished: &Finished,
        output: OutputDir,
    ) -> Result<IndexArtifact, IndexerError> {
        let index = output.index();
        if !finished.success {
            if ran_out_of_memory(spec, finished) {
                return Err(IndexerError::MemoryLimit {
                    excerpt: self.excerpt(finished),
                });
            }
            if says_nothing_to_index(spec, finished) {
                return Err(IndexerError::NothingToIndex {
                    excerpt: self.excerpt(finished),
                });
            }
            return Err(failed(
                FailureReason::Exit(finished.code),
                self.excerpt(finished),
            ));
        }
        // A link that the indexer put in place of the index is not an index.
        if !index.symlink_metadata().is_ok_and(|meta| meta.is_file()) {
            return Err(failed(FailureReason::NoIndex, self.excerpt(finished)));
        }
        Ok(IndexArtifact::new(index, Box::new(output.dir)))
    }

    fn log(job: &IndexJob<'_>, error: &IndexerError) {
        let (spec, project) = (job.spec, job.permit.project());
        let excerpt = match error {
            IndexerError::Failed { excerpt, .. }
            | IndexerError::Timeout { excerpt }
            | IndexerError::MemoryLimit { excerpt }
            | IndexerError::NothingToIndex { excerpt } => excerpt.as_str(),
            _ => Default::default(),
        };
        // A cancel by the user or a missing tool is routine, not a warning.
        if matches!(
            error,
            IndexerError::Cancelled | IndexerError::Unavailable(_)
        ) {
            tracing::info!({ LOG_PROJECT } = %project, { LOG_INDEXER } = %spec.name, { LOG_CODE } = error.code().id());
            return;
        }
        tracing::warn!({ LOG_PROJECT } = %project, { LOG_INDEXER } = %spec.name, { LOG_CODE } = error.code().id(), { LOG_EXCERPT } = %excerpt);
    }
}

/// Whether the console of a failed run says that the indexer found nothing to index.
fn says_nothing_to_index(spec: &IndexerSpec, finished: &Finished) -> bool {
    let console = [finished.stdout_text(), finished.stderr_text()].concat();
    spec.empty_markers
        .iter()
        .any(|marker| console.contains(marker.as_str()))
}

/// Whether the console of a failed run says that the indexer used up its own memory budget.
fn ran_out_of_memory(spec: &IndexerSpec, finished: &Finished) -> bool {
    let console = [finished.stdout_text(), finished.stderr_text()].concat();
    spec.memory_markers
        .iter()
        .any(|marker| console.contains(marker.as_str()))
}

fn io_failure(cause: &std::io::Error) -> IndexerError {
    failed(FailureReason::Io(cause.to_string()), String::new())
}

fn failed(reason: FailureReason, excerpt: String) -> IndexerError {
    IndexerError::Failed { reason, excerpt }
}

fn stopped(stop: Stop, excerpt: String) -> IndexerError {
    match stop {
        Stop::Timeout => IndexerError::Timeout { excerpt },
        Stop::Memory => IndexerError::MemoryLimit { excerpt },
        Stop::Output => IndexerError::OutputTooLarge,
        Stop::Cancelled => IndexerError::Cancelled,
    }
}

/// The temporary output folder of one run: the index goes into it, the indexer's own temporary
/// files go into `scratch` below it, and `home` is the empty home of the indexer.
struct OutputDir {
    dir: TempDir,
    scratch: PathBuf,
    home: PathBuf,
}

impl OutputDir {
    fn create(data_dir: &Path) -> Result<Self, IndexerError> {
        let io = |cause: std::io::Error| {
            failed(FailureReason::OutputDir(cause.to_string()), String::new())
        };
        std::fs::create_dir_all(data_dir).map_err(io)?;
        let dir = tempfile::Builder::new()
            .prefix(OUTPUT_DIR_PREFIX)
            .tempdir_in(data_dir)
            .map_err(io)?;
        let scratch = dir.path().join(SCRATCH_DIR_NAME);
        std::fs::create_dir(&scratch).map_err(io)?;
        let home = dir.path().join(HOME_DIR_NAME);
        std::fs::create_dir(&home).map_err(io)?;
        // Without the note another instance would take the folder for abandoned after the grace
        // period and end the run; so a run that cannot be noted does not start.
        orphans::note_owner(dir.path()).map_err(io)?;
        Ok(Self { dir, scratch, home })
    }

    fn index(&self) -> PathBuf {
        self.dir.path().join(INDEX_FILE_NAME)
    }
}

/// The program of the indexer, looked up in the `PATH` of its environment.
fn program_of(job: &IndexJob<'_>, environment: &Environment) -> Result<PathBuf, IndexerError> {
    let path = environment
        .iter()
        .find(|(name, _)| name.to_string_lossy().eq_ignore_ascii_case(PATH_ENV))
        .map(|(_, value)| value.clone())
        .unwrap_or_default();
    resolve(&job.spec.indexer.program, &path, job.permit.project_root()).ok_or_else(|| {
        IndexerError::Unavailable(vec![ToolProblem {
            program: job.spec.indexer.program.clone(),
            issue: codeskimr_application::ports::ToolIssue::Missing,
        }])
    })
}

/// What the run prepared besides the output folder: the files it wrote and the npm package it
/// found (ADR 0180).
struct Prepared<'a> {
    inputs: &'a Inputs,
    installed: Option<&'a Installed>,
}

/// Where the npm package of the pack is installed, if the pack asks for one.
fn installed_package(spec: &IndexerSpec, probe: &Probe<'_>) -> Option<Installed> {
    std::iter::once(&spec.indexer)
        .chain(&spec.toolchain)
        .find(|tool| !tool.npm_package.is_empty())
        .and_then(|tool| package::locate(tool, probe))
}

/// The path as text, empty if there is none.
fn text_of(path: Option<&PathBuf>) -> String {
    path.map(|path| path.to_string_lossy().into_owned())
        .unwrap_or_default()
}

/// The arguments of the indexer with the placeholders filled in.
///
/// An argument that grants access to the file system (`--allow-fs-read=`, `--allow-fs-write=` of
/// the permission model of Node.js) must name exactly the paths that were meant: Node reads a
/// comma as the end of a path and `*` as a pattern, so a value with one of them is refused and the
/// run does not start.
fn args_of(
    workdir: &Path,
    index: &Path,
    args: &[String],
    made: &Prepared<'_>,
) -> Result<Vec<OsString>, IndexerError> {
    let root = workdir.to_string_lossy();
    let index_text = index.to_string_lossy();
    let script = text_of(made.inputs.script.as_ref().map(|(path, _)| path));
    let files = made.inputs.files.to_string_lossy();
    let config = text_of(made.inputs.config.as_ref());
    let package = made
        .installed
        .map(|found| found.folder.to_string_lossy().into_owned())
        .unwrap_or_default();
    let replacements = [
        (PLACEHOLDER_PROJECT, root.as_ref()),
        (PLACEHOLDER_OUTPUT, index_text.as_ref()),
        (PLACEHOLDER_SCRIPT, script.as_str()),
        (PLACEHOLDER_FILES, files.as_ref()),
        (PLACEHOLDER_CONFIG, config.as_str()),
        (PLACEHOLDER_PACKAGE, package.as_str()),
        (PLACEHOLDER_SEPARATOR, std::path::MAIN_SEPARATOR_STR),
    ];
    args.iter()
        .map(|arg| {
            let text = substitute(arg, &replacements);
            if grants_access(&text) && !is_exact_grant(&text) {
                return Err(failed(
                    FailureReason::Inputs(PERMISSION_PATH_REFUSED.to_owned()),
                    String::new(),
                ));
            }
            Ok(OsString::from(text))
        })
        .collect()
}

/// Whether a grant has the form `--allow-<name>=<value>` with a name and a value. A grant in
/// another form (the path as the next argument, no `=`) is not read by the check of the path.
fn has_grant_form(arg: &str) -> bool {
    arg.strip_prefix(PERMISSION_GRANT_PREFIX)
        .and_then(|rest| rest.split_once(PERMISSION_GRANT_ASSIGN))
        .is_some_and(|(name, value)| !name.is_empty() && !value.is_empty())
}

/// Whether a grant names its path exactly: the form `--allow-<name>=<value>`, and no comma or
/// asterisk in the value.
fn is_exact_grant(arg: &str) -> bool {
    has_grant_form(arg) && !arg.contains(PERMISSION_LIST_MARKS)
}

/// Whether an argument is a grant of the permission model.
fn grants_access(arg: &str) -> bool {
    arg.starts_with(PERMISSION_GRANT_PREFIX)
}

/// The environment of the run with `NODE_PATH` set to the folder of the global packages, if the
/// pack uses one.
fn with_package_path(environment: Environment, installed: Option<&Installed>) -> Environment {
    let mut result = environment;
    if let Some(found) = installed {
        result.retain(|(name, _)| !name.to_string_lossy().eq_ignore_ascii_case(NODE_PATH_ENV));
        result.push((
            OsString::from(NODE_PATH_ENV),
            found.root.clone().into_os_string(),
        ));
    }
    result
}

fn launch_of(
    job: &IndexJob<'_>,
    environment: &Environment,
    output: &OutputDir,
    made: &Prepared<'_>,
) -> Result<Launch, IndexerError> {
    let workdir = workdir_of(job)?;
    Ok(Launch {
        program: program_of(job, environment)?,
        args: args_of(&workdir, &output.index(), &job.spec.args, made)?,
        env: with_package_path(with_memory_env(job, environment), made.installed),
        cwd: workdir,
        limits: Limits {
            timeout: job.limits.timeout,
            max_memory_bytes: job.limits.max_memory_bytes,
            max_output_bytes: job.limits.max_output_bytes,
        },
        watch_dir: Some(output.dir.path().to_path_buf()),
        note_dir: Some(output.dir.path().to_path_buf()),
    })
}

/// The folder the indexer runs in: the project root, or the workspace below it (ADR 0100). A
/// workspace that is no folder inside the project (a link that leads out of it, or a folder that
/// is gone) is refused, so the indexer never runs outside the project.
fn workdir_of(job: &IndexJob<'_>) -> Result<PathBuf, IndexerError> {
    let root = job.permit.project_root();
    let Some(workspace) = job.workspace else {
        return Ok(root.to_path_buf());
    };
    let outside = || failed(FailureReason::Workspace, String::new());
    let wanted = root.join(workspace.as_str());
    let folder = std::fs::canonicalize(&wanted).map_err(|_| outside())?;
    let base = std::fs::canonicalize(root).map_err(|_| outside())?;
    if folder.starts_with(&base) && folder.is_dir() {
        // The resolved form is only for the check: on Windows it starts with `\\?\`, which the
        // indexers do not all understand. The run gets the form of the project folder.
        Ok(wanted)
    } else {
        Err(outside())
    }
}

/// The heap share of a memory limit, in megabytes.
fn heap_mb(max_memory_bytes: u64) -> u64 {
    (max_memory_bytes / BYTES_PER_MB).saturating_mul(HEAP_SHARE_PERCENT) / PERCENT
}

/// The environment with the variables that the pack derives from the memory limit of the run.
fn with_memory_env(job: &IndexJob<'_>, environment: &Environment) -> Environment {
    let heap = heap_mb(job.limits.max_memory_bytes).to_string();
    let mut result = environment.clone();
    for (name, value) in &job.spec.memory_env {
        result.retain(|(existing, _)| !existing.to_string_lossy().eq_ignore_ascii_case(name));
        let text = substitute(value, &[(PLACEHOLDER_HEAP_MB, heap.as_str())]);
        result.push((OsString::from(name), OsString::from(text)));
    }
    result
}

/// Replaces the placeholders in one pass, so that a value that holds the text of a placeholder
/// (a project folder named `{output}`) is not replaced again.
fn substitute(arg: &str, replacements: &[(&str, &str)]) -> String {
    let mut result = String::new();
    let mut rest = arg;
    while let Some((at, placeholder, value)) = replacements
        .iter()
        .filter_map(|(placeholder, value)| {
            rest.find(placeholder).map(|at| (at, *placeholder, *value))
        })
        .min_by_key(|(at, _, _)| *at)
    {
        result.push_str(rest.get(..at).unwrap_or_default());
        result.push_str(value);
        rest = rest
            .get(at.saturating_add(placeholder.len())..)
            .unwrap_or_default();
    }
    result.push_str(rest);
    result
}

impl IndexRunner for ProcessIndexRunner {
    fn check(&self, spec: &IndexerSpec) -> IndexerStatus {
        let (problems, found) = self.with_neutral_probe(spec, |probe| Self::examine(spec, probe));
        if problems.is_empty() {
            IndexerStatus::Ready { found }
        } else {
            IndexerStatus::Unavailable { problems, found }
        }
    }

    fn locate_tool(&self, spec: &IndexerSpec, tool: &ToolSpec) -> Option<String> {
        if tool.npm_package.is_empty() {
            return self.locate(&tool.program);
        }
        self.with_neutral_probe(spec, |probe| package::locate(tool, probe))
            .map(|installed| installed.folder.to_string_lossy().into_owned())
    }

    fn locate(&self, program: &str) -> Option<String> {
        let path = self
            .source_env
            .iter()
            .find(|(name, _)| name.to_string_lossy().eq_ignore_ascii_case(PATH_ENV))
            .map(|(_, value)| value.clone())?;
        // No project here: the data folder stands in for the folder `PATH` must not lead into.
        resolve(program, &path, &self.data_dir).map(|found| found.to_string_lossy().into_owned())
    }

    fn has_project_file(&self, spec: &IndexerSpec, root: &Path) -> bool {
        spec.project_files.is_empty() || project_file_near(&spec.project_files, root)
    }

    fn workspaces(
        &self,
        spec: &IndexerSpec,
        root: &Path,
        files: &[&RelativePath],
    ) -> Vec<Option<RelativePath>> {
        if spec.project_files.is_empty() {
            return workspaces_by_hint(&spec.workspace_files, root, files);
        }
        if self.has_project_file(spec, root) {
            return vec![None];
        }
        outermost_project_folders(&spec.project_files, root, files)
            .into_iter()
            .map(Some)
            .collect()
    }

    fn run(&self, job: &IndexJob<'_>, cancel: &CancelToken) -> Result<IndexArtifact, CodedError> {
        let absent = absent_scratch_files(job);
        let began = SystemTime::now();
        let result = self.execute(job, cancel);
        remove_scratch_files(&absent, began);
        result.map_err(|error| {
            Self::log(job, &error);
            CodedError::caused_by(error)
        })
    }
}

/// The places of the scratch files of the indexer (`scratch_files` of the pack) that do not exist
/// in the folder of the run yet: only a file that the run itself made may be removed afterwards.
fn absent_scratch_files(job: &IndexJob<'_>) -> Vec<PathBuf> {
    let Ok(workdir) = workdir_of(job) else {
        return Vec::new();
    };
    job.spec
        .scratch_files
        .iter()
        .map(|name| workdir.join(name))
        .filter(|place| place.symlink_metadata().is_err())
        .collect()
}

/// Removes the scratch files that the run left in the project folder. Only a small regular file
/// that was written after the run began goes: a link, a folder, a large file or one that is older
/// than the run is not the indexer's. A failure to remove one is no failure of the run.
fn remove_scratch_files(places: &[PathBuf], began: SystemTime) {
    for place in places {
        let written_by_the_run = place.symlink_metadata().is_ok_and(|meta| {
            meta.is_file()
                && meta.len() <= SCRATCH_FILE_MAX_BYTES
                && meta.modified().is_ok_and(|time| time >= began)
        });
        if written_by_the_run && std::fs::remove_file(place).is_ok() {
            let name = place.file_name().map(|name| name.to_string_lossy());
            tracing::info!({ LOG_CODE } = SCRATCH_REMOVED_EVENT, { LOG_FILE } = %name.as_deref().unwrap_or_default());
        }
    }
}

/// The workspaces of an indexer that names `workspace_files` and no `project_files`: the
/// root if it or a folder above holds one of them, else the outermost folders that do, and
/// the root again if no folder does (ADR 0285).
fn workspaces_by_hint(
    wanted: &[String],
    root: &Path,
    files: &[&RelativePath],
) -> Vec<Option<RelativePath>> {
    if wanted.is_empty() || project_file_near(wanted, root) {
        return vec![None];
    }
    let found = outermost_project_folders(wanted, root, files);
    if found.is_empty() {
        return vec![None];
    }
    found.into_iter().map(Some).collect()
}

/// The outermost folders below `root` that hold one of the `wanted` files and have a source file
/// among `files` (ADR 0100). A folder inside such a folder is part of its workspace: the indexer
/// finds the members from the outer manifest. Sorted, without duplicates.
fn outermost_project_folders(
    wanted: &[String],
    root: &Path,
    files: &[&RelativePath],
) -> Vec<RelativePath> {
    let mut checked: HashMap<String, bool> = HashMap::new();
    let mut found: BTreeSet<RelativePath> = BTreeSet::new();
    for file in files {
        // The folders of the file from the outermost to the innermost.
        let mut folders: Vec<&Path> = Path::new(file.as_str())
            .ancestors()
            .skip(1)
            .filter(|folder| !folder.as_os_str().is_empty())
            .collect();
        folders.reverse();
        for folder in folders {
            let key = folder.to_string_lossy().into_owned();
            let holds = *checked
                .entry(key.clone())
                .or_insert_with(|| folder_holds(wanted, &root.join(folder)));
            if holds {
                found.extend(RelativePath::new(key).ok());
                break;
            }
        }
    }
    found.into_iter().collect()
}

/// Whether `folder` itself (not a folder above it) holds one of the `wanted` files.
fn folder_holds(wanted: &[String], folder: &Path) -> bool {
    std::fs::read_dir(folder).is_ok_and(|entries| lists_project_file(wanted, entries))
}

/// Whether one of the `entries` of a folder is a file that `wanted` names.
fn lists_project_file(wanted: &[String], entries: std::fs::ReadDir) -> bool {
    entries
        .filter_map(Result::ok)
        .map(|entry| entry.file_name().to_string_lossy().into_owned())
        .any(|name| wanted.iter().any(|want| matches_project_file(want, &name)))
}

/// Whether one of the `wanted` files lies in `root` or in a folder above it (the indexers look
/// upwards, too). A folder that cannot be listed counts as a find: the run then reports what is
/// wrong.
fn project_file_near(wanted: &[String], root: &Path) -> bool {
    root.ancestors().any(|dir| {
        std::fs::read_dir(dir).map_or(true, |entries| lists_project_file(wanted, entries))
    })
}

#[cfg(test)]
mod tests {
    use std::ffi::OsString;
    use std::path::{Path, PathBuf};

    use super::{
        Inputs, Installed, Prepared, args_of, heap_mb, matches_project_file,
        outermost_project_folders, project_file_near, substitute, with_package_path,
        workspaces_by_hint,
    };

    fn texts(args: &[OsString]) -> Vec<String> {
        args.iter()
            .map(|arg| arg.to_string_lossy().into_owned())
            .collect()
    }

    fn prepared<'a>(inputs: &'a Inputs, installed: Option<&'a Installed>) -> Prepared<'a> {
        Prepared { inputs, installed }
    }

    fn inputs() -> Inputs {
        Inputs {
            script: Some((PathBuf::from("/run/input/s.cjs"), "text")),
            files: PathBuf::from("/run/input/files.txt"),
            config: None,
        }
    }

    fn installed() -> Installed {
        Installed {
            root: PathBuf::from("/g/node_modules"),
            folder: PathBuf::from("/g/node_modules/@abaplint/core"),
            version: codeskimr_application::ports::ToolVersion::parse("2.0.0").unwrap(),
        }
    }

    fn args(list: &[&str]) -> Vec<String> {
        list.iter().map(|arg| (*arg).to_owned()).collect()
    }

    #[test]
    fn every_placeholder_of_an_argument_is_replaced() {
        let inputs = inputs();
        let found = installed();
        let made = prepared(&inputs, Some(&found));
        let list = args(&[
            "{script}",
            "{files}",
            "{package}{sep}",
            "{project}",
            "{output}",
            "--allow-fs-read={project}{sep}",
        ]);
        let result = args_of(Path::new("/p"), Path::new("/run/index.scip"), &list, &made).unwrap();
        let sep = std::path::MAIN_SEPARATOR;
        assert_eq!(
            texts(&result),
            [
                "/run/input/s.cjs".to_owned(),
                "/run/input/files.txt".to_owned(),
                format!("/g/node_modules/@abaplint/core{sep}"),
                "/p".to_owned(),
                "/run/index.scip".to_owned(),
                format!("--allow-fs-read=/p{sep}"),
            ]
        );
    }

    #[test]
    fn a_comma_or_an_asterisk_in_a_granted_path_stops_the_run() {
        let inputs = inputs();
        let made = prepared(&inputs, None);
        let list = args(&["--allow-fs-read={project}{sep}"]);
        for folder in ["/home/u/a,b", "/data/proj*"] {
            let result = args_of(Path::new(folder), Path::new("/run/i"), &list, &made);
            assert!(result.is_err(), "{folder}");
        }
        // The same folder in an argument that grants nothing is only text.
        let plain = args(&["--project", "{project}"]);
        assert!(args_of(Path::new("/home/u/a,b"), Path::new("/run/i"), &plain, &made).is_ok());
    }

    #[test]
    fn a_grant_that_is_not_in_the_form_name_equals_value_stops_the_run() {
        let inputs = inputs();
        let made = prepared(&inputs, None);
        for bad in [
            "--allow-fs-read",
            "--allow-fs-read=",
            "--allow-=x",
            "--allow-child-process",
        ] {
            let list = args(&[bad, "/data"]);
            let result = args_of(Path::new("/p"), Path::new("/run/i"), &list, &made);
            assert!(result.is_err(), "{bad}");
        }
    }

    #[test]
    fn node_path_is_replaced_in_any_spelling_and_not_doubled() {
        let environment = vec![
            (OsString::from("Node_Path"), OsString::from("/planted")),
            (OsString::from("PATH"), OsString::from("/bin")),
        ];
        let found = installed();
        let result = with_package_path(environment, Some(&found));
        let node_paths: Vec<&OsString> = result
            .iter()
            .filter(|(name, _)| name.to_string_lossy().eq_ignore_ascii_case("NODE_PATH"))
            .map(|(_, value)| value)
            .collect();
        assert_eq!(node_paths, [&OsString::from("/g/node_modules")]);
    }

    fn wanted(names: &[&str]) -> Vec<String> {
        names.iter().map(|name| (*name).to_owned()).collect()
    }

    fn paths(names: &[&str]) -> Vec<codeskimr_domain::RelativePath> {
        names
            .iter()
            .map(|name| codeskimr_domain::RelativePath::new(*name).expect("path"))
            .collect()
    }

    #[test]
    fn the_outermost_folder_with_a_project_file_is_the_workspace() {
        let dir = tempfile::tempdir().expect("temporary folder");
        let root = dir.path();
        for folder in ["cli/crates/inner", "tools/gen", "plain"] {
            std::fs::create_dir_all(root.join(folder)).expect("folders");
        }
        std::fs::write(root.join("cli").join("Cargo.toml"), "").expect("file");
        std::fs::write(root.join("cli/crates/inner").join("Cargo.toml"), "").expect("file");
        std::fs::write(root.join("tools/gen").join("Cargo.toml"), "").expect("file");
        let files = paths(&[
            "cli/crates/inner/src/lib.rs",
            "cli/src/main.rs",
            "tools/gen/main.rs",
            "plain/loose.rs",
            "top.rs",
        ]);
        let refs: Vec<&codeskimr_domain::RelativePath> = files.iter().collect();
        let found = outermost_project_folders(&wanted(&["Cargo.toml"]), root, &refs);
        assert_eq!(found, paths(&["cli", "tools/gen"]));
    }

    #[test]
    fn a_workspace_hint_runs_in_the_folders_that_hold_the_file_and_else_at_the_root() {
        let dir = tempfile::tempdir().expect("temporary folder");
        let root = dir.path();
        std::fs::create_dir_all(root.join("web/src")).expect("folders");
        std::fs::create_dir_all(root.join("tools")).expect("folders");
        let files = paths(&["web/src/a.tsx", "tools/b.ts"]);
        let refs: Vec<&codeskimr_domain::RelativePath> = files.iter().collect();
        let hint = wanted(&["tsconfig.json"]);
        assert_eq!(workspaces_by_hint(&hint, root, &refs), vec![None]);
        std::fs::write(root.join("web/tsconfig.json"), "{}").expect("file");
        let found = workspaces_by_hint(&hint, root, &refs);
        assert_eq!(found, vec![Some(paths(&["web"]).remove(0))]);
        std::fs::write(root.join("tsconfig.json"), "{}").expect("file");
        assert_eq!(workspaces_by_hint(&hint, root, &refs), vec![None]);
    }

    #[test]
    fn no_project_file_below_the_root_gives_no_workspace() {
        let dir = tempfile::tempdir().expect("temporary folder");
        std::fs::create_dir_all(dir.path().join("src")).expect("folders");
        let files = paths(&["src/a.rs"]);
        let refs: Vec<&codeskimr_domain::RelativePath> = files.iter().collect();
        let found = outermost_project_folders(&wanted(&["Cargo.toml"]), dir.path(), &refs);
        assert_eq!(found, Vec::<codeskimr_domain::RelativePath>::new());
    }

    #[test]
    fn a_project_file_in_a_subfolder_does_not_count() {
        let dir = tempfile::tempdir().expect("temporary folder");
        let root = dir.path().join("project");
        std::fs::create_dir_all(root.join("cli")).expect("folders");
        std::fs::write(root.join("cli").join("Cargo.toml"), "").expect("file");
        assert!(!project_file_near(&wanted(&["Cargo.toml"]), &root));
        std::fs::write(root.join("Cargo.toml"), "").expect("file");
        assert!(project_file_near(&wanted(&["Cargo.toml"]), &root));
    }

    #[test]
    fn a_project_file_is_found_by_suffix_and_above_the_folder() {
        let dir = tempfile::tempdir().expect("temporary folder");
        let root = dir.path().join("work").join("project");
        std::fs::create_dir_all(&root).expect("folders");
        assert!(!project_file_near(&wanted(&["*.sln"]), &root));
        std::fs::write(dir.path().join("work").join("App.sln"), "").expect("file");
        assert!(project_file_near(&wanted(&["*.sln"]), &root));
    }

    #[test]
    fn the_heap_is_three_quarters_of_the_limit() {
        assert_eq!(heap_mb(16 * 1024 * 1024 * 1024), 12_288);
        assert_eq!(heap_mb(4096 * 1024 * 1024), 3072);
    }

    #[test]
    fn an_empty_folder_has_no_project_file() {
        let dir = tempfile::tempdir().expect("temporary folder");
        assert!(!project_file_near(
            &wanted(&["Cargo.toml", "*.csproj"]),
            dir.path()
        ));
    }

    #[test]
    fn a_project_file_matches_by_name_or_suffix() {
        assert!(matches_project_file("Cargo.toml", "Cargo.toml"));
        assert!(!matches_project_file("Cargo.toml", "cargo.lock"));
        assert!(matches_project_file("*.sln", "App.sln"));
        assert!(!matches_project_file("*.sln", "App.slnx"));
    }

    #[test]
    fn placeholders_are_replaced_in_one_pass() {
        let replacements = [("{project}", "/work/{output}"), ("{output}", "/out/index")];
        assert_eq!(
            substitute("--in={project}:{output}", &replacements),
            "--in=/work/{output}:/out/index"
        );
        assert_eq!(substitute("plain", &replacements), "plain");
    }
}
