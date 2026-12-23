//! The adapter behind the `IndexRunner` port that runs the indexer in a container (ADR 0138).
//!
//! The runner copies the project into a named volume of the run, so the build can write its
//! folders without touching the project, and takes only the index file back. The container never
//! sees the host: no mount of the project, no network yet (the proxy comes with the next package),
//! and everything of the run is removed by its label when the run ends, whatever way it ends.

use codeskimr_domain::RelativePath;
use codeskimr_shared::INDEX_FILE_NAME;
use std::path::Path;
use std::sync::Arc;

use codeskimr_application::cancel::CancelToken;
use codeskimr_application::error::CodedError;
use codeskimr_application::ports::{
    ContainerEngine, ContainerPlan, CopyIn, CopyOut, EngineFailure, EngineKind, IndexArtifact,
    IndexJob, IndexRunner, IndexerSpec, IndexerStatus, Injected, PLACEHOLDER_OUTPUT,
    PLACEHOLDER_PROJECT, PLACEHOLDER_PROXY_HOST, PLACEHOLDER_PROXY_PORT, ToolIssue, ToolProblem,
};

use crate::args::{ContainerSpec, Network, create_args};
use crate::consts::{
    BAD_IMAGE_TEXT, BYTES_PER_MB, COMPILE_DB_PLACES, CONTAINER_CPUS, CONTAINER_INDEX_FILE,
    CONTAINER_PIDS, CONTAINER_SEPARATOR, CONTAINER_SUFFIX, CONTAINER_USER, EGRESS_PORT,
    EGRESS_PROXY_IMAGE, LEFTOVER_CODE, LOG_CODE, LOG_RUN, NAME_JOIN, NETWORK_NAME_PREFIX,
    NO_ENGINE_TEXT, NO_ROUTE_DNS, OUTPUT_DIR_PREFIX, OWNER_HASH_PRIME, OWNER_HASH_START,
    PROJECT_DIR, PROXY_ENV_NAMES, PROXY_URL_SCHEME, REMOTE_DAEMON_TEXT, ROOT_DAEMON_TEXT,
    RUN_ID_RANDOM_BYTES, RUN_ID_RANDOM_MASK, RUN_LOCK_TEXT, SWEPT_CODE, TEMP_DIR, VOLUME_SUFFIX,
    WORK_DIR,
};
use crate::database::prepare_database;
use crate::egress::{self, Egress};
use crate::engine::Engine;
use crate::error::{ContainerRunError, Failure, failure_text};
use crate::files::project_files;
use crate::image::ImageRef;
use crate::info::classify_info;
use crate::lock::{RunLock, forget, is_dead};
use crate::provider::{EngineProvider, FixedEngine};
use crate::verify::confirm;

/// The checked compilation database of a run: where it goes in the container, its bytes, and the
/// places in the project that the runner left out of the copy.
struct Database {
    target: RelativePath,
    bytes: Vec<u8>,
    places: Vec<String>,
}

/// Runs indexers in containers through a [`ContainerEngine`]. The temporary folder of every index
/// lives inside `data_dir` and is removed when the returned [`IndexArtifact`] is dropped.
pub struct ContainerIndexRunner {
    engines: Arc<dyn EngineProvider>,
    data_dir: std::path::PathBuf,
    /// Places of the compilation database that the owner named (`level2.compile_commands`), tried
    /// before the usual ones.
    database_places: Vec<String>,
}

impl ContainerIndexRunner {
    /// A runner that keeps its temporary folders in `data_dir`.
    #[must_use]
    pub fn new(engine: Arc<dyn ContainerEngine>, data_dir: std::path::PathBuf) -> Self {
        Self::with_provider(Arc::new(FixedEngine(engine)), data_dir)
    }

    /// A runner that asks `engines` for its engine before every check and run, with the folder
    /// that no program of the engine may come from (the project of the run, or `data_dir` for a
    /// check).
    #[must_use]
    pub fn with_provider(engines: Arc<dyn EngineProvider>, data_dir: std::path::PathBuf) -> Self {
        Self {
            engines,
            data_dir,
            database_places: Vec::new(),
        }
    }

    /// Names the places of the compilation database below the project folder that are tried
    /// before the usual ones (`level2.compile_commands`, checked when the configuration is read).
    #[must_use]
    pub fn with_database_places(mut self, places: Vec<String>) -> Self {
        self.database_places = places;
        self
    }

    /// The places of the compilation database, the owner's first.
    fn places(&self) -> Vec<&str> {
        self.database_places
            .iter()
            .map(String::as_str)
            .chain(COMPILE_DB_PLACES.iter().copied())
            .collect()
    }

    fn kind_of(engine: &dyn ContainerEngine) -> Engine {
        match engine.kind() {
            EngineKind::Docker => Engine::Docker,
            EngineKind::Podman => Engine::Podman,
        }
    }

    /// What is wrong with the engine, the daemon or the image; empty if the run may start.
    /// `root_released` is the release of a root daemon that the owner gave for this project.
    fn problems(
        engine: &dyn ContainerEngine,
        plan: &ContainerPlan,
        root_released: bool,
    ) -> Vec<ToolProblem> {
        let program = Self::kind_of(engine).program();
        let unrunnable = |output: String| ToolProblem {
            program: program.to_owned(),
            issue: ToolIssue::NotRunnable { output },
        };
        if let Some(output) = Self::refusal(engine, plan, root_released) {
            return vec![unrunnable(output)];
        }
        let mut images = vec![plan.image.as_str()];
        if !plan.allowed_hosts.is_empty() {
            images.push(EGRESS_PROXY_IMAGE);
        }
        let mut problems = Vec::new();
        for image in images {
            match engine.has_image(image) {
                Ok(true) => {}
                Ok(false) => problems.push(ToolProblem {
                    program: image.to_owned(),
                    issue: ToolIssue::Missing,
                }),
                Err(failure) => problems.push(unrunnable(failure_text(&failure))),
            }
        }
        problems
    }

    /// Why the engine cannot run the plan at all (a bad image name, a remote or root daemon, an
    /// engine that does not answer), if it cannot.
    fn refusal(
        engine: &dyn ContainerEngine,
        plan: &ContainerPlan,
        root_released: bool,
    ) -> Option<String> {
        if ImageRef::parse(&plan.image).is_err() {
            return Some(BAD_IMAGE_TEXT.to_owned());
        }
        match engine.is_local() {
            Ok(true) => {}
            Ok(false) => return Some(REMOTE_DAEMON_TEXT.to_owned()),
            Err(failure) => return Some(failure_text(&failure)),
        }
        let info = match engine.info() {
            Ok(info) => info,
            Err(failure) => return Some(failure_text(&failure)),
        };
        match classify_info(Self::kind_of(engine), &info) {
            Err(error) => Some(error.to_string()),
            Ok(daemon) if !daemon.may_run(root_released) => Some(ROOT_DAEMON_TEXT.to_owned()),
            Ok(_) => None,
        }
    }

    /// Runs the job in the engine that was checked: the lock and the id of the run, the guard that
    /// cleans up, the egress proxy if hosts are allowed, and the container.
    fn run_planned(
        &self,
        engine: &dyn ContainerEngine,
        (job, plan): (&IndexJob<'_>, &ContainerPlan),
        cancel: &CancelToken,
    ) -> Result<IndexArtifact, ContainerRunError> {
        let run_id = Self::next_run_id(&self.data_dir)?;
        // Held until the run is removed (it is dropped after `_cleanup`): it tells other
        // processes that this run is alive.
        let _lock = self.start_run(engine, &run_id)?;
        let _cleanup = Cleanup {
            engine,
            run_id: &run_id,
        };
        let prefix = format!("{NETWORK_NAME_PREFIX}{run_id}{NAME_JOIN}");
        let egress = start_egress(engine, (job, plan), &run_id, &prefix, cancel)?;
        let spec = container_spec(job, plan, &run_id, egress.as_ref())?;
        let result = self.run_container(engine, job, &spec, cancel);
        if let Some(egress) = &egress {
            egress::report_refused(engine, &run_id, egress);
        }
        result
    }

    fn execute(
        &self,
        job: &IndexJob<'_>,
        cancel: &CancelToken,
    ) -> Result<IndexArtifact, ContainerRunError> {
        let plan = plan_of(job)?;
        // The engine and the release of a root daemon are the owner's choice for this project.
        let choice = job
            .permit
            .container_choice()
            .map_err(ContainerRunError::NotConfirmed)?;
        let Some(kind) = choice.engine else {
            return Err(ContainerRunError::Unavailable(vec![ToolProblem {
                program: plan.image.clone(),
                issue: ToolIssue::NotRunnable {
                    output: NO_ENGINE_TEXT.to_owned(),
                },
            }]));
        };
        let engine = self
            .engines
            .engine(kind, job.permit.project_root())
            .map_err(|failure| unavailable_by(plan, &failure))?;
        let engine = engine.as_ref();
        let problems = Self::problems(engine, plan, choice.root_release);
        if !problems.is_empty() {
            return Err(ContainerRunError::Unavailable(problems));
        }
        self.run_planned(engine, (job, plan), cancel)
    }

    /// Takes the lock of the run, then removes what dead runs of earlier processes left.
    fn start_run(
        &self,
        engine: &dyn ContainerEngine,
        run_id: &str,
    ) -> Result<RunLock, ContainerRunError> {
        let lock = RunLock::acquire(&self.data_dir, run_id)
            .map_err(|_| failed(Failure::Io(RUN_LOCK_TEXT.to_owned())))?;
        sweep_dead_runs(engine, &self.data_dir, run_id);
        Ok(lock)
    }

    /// A new id of 128 bits in hexadecimal: the first 32 bits name the data folder of this program
    /// (so a program with another data folder on the same engine never takes the run for a
    /// leftover of its own), the other 96 are random, so no other process, and no run left behind
    /// by an earlier crash, can have the same name.
    fn next_run_id(data_dir: &std::path::Path) -> Result<String, ContainerRunError> {
        let mut bytes = [u8::default(); RUN_ID_RANDOM_BYTES];
        getrandom::fill(&mut bytes).map_err(|error| failed(Failure::Io(error.to_string())))?;
        let random = u128::from_be_bytes(bytes) & RUN_ID_RANDOM_MASK;
        Ok(format!("{}{random:024x}", owner_tag(data_dir)))
    }

    /// Makes the volume and the container and copies the project in; gives the id of the container,
    /// by which every later call names it.
    fn prepare(
        engine: &dyn ContainerEngine,
        job: &IndexJob<'_>,
        spec: &ContainerSpec,
        database: Option<&Database>,
        cancel: &CancelToken,
    ) -> Result<String, ContainerRunError> {
        let args = create_args(spec).map_err(|error| failed(Failure::Spec(error)))?;
        if let Some((volume, _)) = &spec.volume {
            engine
                .create_volume(volume, &spec.run_id)
                .map_err(|failure| engine_failed(&failure))?;
        }
        let id = engine
            .create(&args)
            .map_err(|failure| engine_failed(&failure))?;
        confirm(engine, spec, &id)?;
        let root = job.permit.project_root();
        let files = Self::copy_list(root, database)?;
        let copy = CopyIn {
            container: &id,
            root,
            files: &files,
            work: WORK_DIR,
            injected: &database
                .map(|found| Injected {
                    path: &found.target,
                    bytes: &found.bytes,
                })
                .into_iter()
                .collect::<Vec<_>>(),
        };
        engine.copy_in(&copy, cancel).map_err(started_failed)?;
        Ok(id)
    }

    /// The files of the project that go into the container. The databases of the project stay
    /// out of the copy: only the checked bytes go in, and they must be the only file at their
    /// place.
    fn copy_list(
        root: &Path,
        database: Option<&Database>,
    ) -> Result<Vec<RelativePath>, ContainerRunError> {
        let mut files = project_files(root).map_err(|error| failed(Failure::Copy(error)))?;
        if let Some(found) = database {
            files.retain(|file| {
                !file.as_str().eq_ignore_ascii_case(found.target.as_str())
                    && !found
                        .places
                        .iter()
                        .any(|place| place.eq_ignore_ascii_case(file.as_str()))
            });
        }
        Ok(files)
    }

    /// The checked compilation database and the place it goes to, if the language needs one. The
    /// databases of the project are taken out of the copy list in `prepare`: only these bytes
    /// reach the container. The database is looked for with `symlink_metadata` on the whole path,
    /// so a folder `build` that is a link is followed here; that is harmless, because the
    /// container gets the checked copy and nothing of the linked folder.
    fn database_of(
        &self,
        job: &IndexJob<'_>,
        root: &Path,
    ) -> Result<Option<Database>, ContainerRunError> {
        let Some(name) = job
            .spec
            .container
            .as_ref()
            .map(|plan| plan.compile_db.as_str())
            .filter(|name| !name.is_empty())
        else {
            return Ok(None);
        };
        let path = RelativePath::new(name).map_err(|_| failed(Failure::Io(name.to_owned())))?;
        let places = self.places();
        let bytes = prepare_database(root, &places).map_err(ContainerRunError::CompileDb)?;
        Ok(Some(Database {
            target: path,
            bytes,
            places: places.into_iter().map(str::to_owned).collect(),
        }))
    }

    fn run_container(
        &self,
        engine: &dyn ContainerEngine,
        job: &IndexJob<'_>,
        spec: &ContainerSpec,
        cancel: &CancelToken,
    ) -> Result<IndexArtifact, ContainerRunError> {
        if cancel.is_cancelled() {
            return Err(ContainerRunError::Cancelled);
        }
        // The database is read and checked before anything is created: a refusal costs nothing.
        let database = self.database_of(job, job.permit.project_root())?;
        let id = Self::prepare(engine, job, spec, database.as_ref(), cancel)?;
        if cancel.is_cancelled() {
            return Err(ContainerRunError::Cancelled);
        }
        // Consent is read again right before the container starts.
        job.permit
            .recheck()
            .map_err(ContainerRunError::NotConfirmed)?;
        let exit = engine
            .start(&id, job.limits.timeout, cancel)
            .map_err(started_failed)?;
        if exit.out_of_memory {
            return Err(ContainerRunError::MemoryLimit);
        }
        if exit.code != Some(0) {
            return Err(failed(Failure::Exit(exit.code)));
        }
        self.fetch_index(engine, &id, job.limits.max_output_bytes, cancel)
    }

    fn fetch_index(
        &self,
        engine: &dyn ContainerEngine,
        container: &str,
        largest: u64,
        cancel: &CancelToken,
    ) -> Result<IndexArtifact, ContainerRunError> {
        let folder = tempfile::Builder::new()
            .prefix(OUTPUT_DIR_PREFIX)
            .tempdir_in(&self.data_dir)
            .map_err(|error| failed(Failure::Io(error.to_string())))?;
        let target = folder.path().join(INDEX_FILE_NAME);
        engine
            .copy_out(
                &CopyOut {
                    container,
                    from: CONTAINER_INDEX_FILE,
                    to: &target,
                    max_bytes: largest,
                },
                cancel,
            )
            .map_err(|failure| match failure {
                EngineFailure::TooLarge => ContainerRunError::OutputTooLarge,
                EngineFailure::Cancelled | EngineFailure::TimedOut => started_failed(failure),
                _ => failed(Failure::NoIndex),
            })?;
        let found = std::fs::symlink_metadata(&target).map_err(|_| failed(Failure::NoIndex))?;
        if !found.is_file() {
            return Err(failed(Failure::NoIndex));
        }
        if found.len() > largest {
            return Err(ContainerRunError::OutputTooLarge);
        }
        Ok(IndexArtifact::new(target, Box::new(folder)))
    }
}

/// Removes everything of a run, also if the run ends early or panics.
struct Cleanup<'a> {
    engine: &'a dyn ContainerEngine,
    run_id: &'a str,
}

impl Drop for Cleanup<'_> {
    fn drop(&mut self) {
        if !self.engine.remove_run(self.run_id) {
            tracing::warn!({ LOG_RUN } = %self.run_id, { LOG_CODE } = LEFTOVER_CODE);
        }
    }
}

/// The name of a data folder in the first 32 bits of a run id (FNV-1a over its path, in hex). It
/// separates the programs that share one engine; it is no secret and no protection.
#[must_use]
pub fn owner_tag(data_dir: &std::path::Path) -> String {
    let hash = data_dir
        .to_string_lossy()
        .bytes()
        .fold(OWNER_HASH_START, |hash, byte| {
            (hash ^ u32::from(byte)).wrapping_mul(OWNER_HASH_PRIME)
        });
    format!("{hash:08x}")
}

/// The container plan of the pack, or the answer that the language has none.
fn plan_of<'a>(job: &'a IndexJob<'_>) -> Result<&'a ContainerPlan, ContainerRunError> {
    job.spec.container.as_ref().ok_or_else(|| {
        ContainerRunError::Unavailable(vec![ToolProblem {
            program: job.spec.name.clone(),
            issue: ToolIssue::Missing,
        }])
    })
}

/// Removes what runs of earlier processes left in the engine (rule 16 of ADR 0138): objects with
/// the run label whose run no longer holds its lock. A run of another process that is alive, and
/// this run, are never touched. A failure is only logged; the run goes on.
fn sweep_dead_runs(engine: &dyn ContainerEngine, data_dir: &std::path::Path, own: &str) {
    let Ok(ids) = engine.leftover_runs() else {
        return;
    };
    let tag = owner_tag(data_dir);
    // Only runs that this data folder made: a run of another program on the same engine has no
    // lock file here and would look dead.
    for id in ids
        .iter()
        .filter(|id| id.as_str() != own && id.starts_with(&tag))
    {
        if is_dead(data_dir, id) {
            let removed = engine.remove_run(id);
            if removed {
                forget(data_dir, id);
            }
            tracing::info!({ LOG_RUN } = %id, { LOG_CODE } = SWEPT_CODE, removed);
        }
    }
}

/// Starts the internal network and the proxy if the pack names hosts; without hosts, and for a
/// pack that says `network = "off"` (ADR 0180, issue #1357), the container has no network at all:
/// no internal network and no proxy, whatever hosts the plan names.
fn start_egress(
    engine: &dyn ContainerEngine,
    (job, plan): (&IndexJob<'_>, &ContainerPlan),
    run_id: &str,
    prefix: &str,
    cancel: &CancelToken,
) -> Result<Option<Egress>, ContainerRunError> {
    if job.spec.network_off || plan.allowed_hosts.is_empty() {
        return Ok(None);
    }
    egress::start(engine, run_id, prefix, &plan.allowed_hosts, cancel).map(Some)
}

/// The environment of the indexer: the variables of the pack with the address of the proxy put
/// in, and the proxy variables for tools that read them.
fn container_env(plan: &ContainerPlan, egress: Option<&Egress>) -> Vec<(String, String)> {
    let Some(egress) = egress else {
        return plan.env.clone();
    };
    let host = egress.proxy.to_string();
    let port = EGRESS_PORT.to_string();
    let mut env: Vec<(String, String)> = plan
        .env
        .iter()
        .map(|(name, value)| {
            let value = value
                .replace(PLACEHOLDER_PROXY_HOST, &host)
                .replace(PLACEHOLDER_PROXY_PORT, &port);
            (name.clone(), value)
        })
        .collect();
    let url = format!("{PROXY_URL_SCHEME}{}", egress.address());
    env.extend(
        PROXY_ENV_NAMES
            .iter()
            .map(|name| ((*name).to_owned(), url.clone())),
    );
    env
}

fn container_spec(
    job: &IndexJob<'_>,
    plan: &ContainerPlan,
    run_id: &str,
    egress: Option<&Egress>,
) -> Result<ContainerSpec, ContainerRunError> {
    let image =
        ImageRef::parse(&plan.image).map_err(|_| ContainerRunError::Unavailable(Vec::new()))?;
    let prefix = format!("{NETWORK_NAME_PREFIX}{run_id}{NAME_JOIN}");
    let megabytes = job.limits.max_memory_bytes / BYTES_PER_MB;
    let mut env = container_env(plan, egress);
    env.extend(job.spec.env.iter().cloned());
    Ok(ContainerSpec {
        run_id: run_id.to_owned(),
        name: format!("{prefix}{CONTAINER_SUFFIX}"),
        image,
        network: egress.map_or(Network::None, |e| Network::Internal(e.network.clone())),
        ip: None,
        dns: egress.map(|_| NO_ROUTE_DNS),
        memory_mb: u32::try_from(megabytes).unwrap_or(u32::MAX).max(1),
        cpus: CONTAINER_CPUS,
        pids: CONTAINER_PIDS,
        user: CONTAINER_USER.to_owned(),
        workdir: workdir(job.workspace.map(codeskimr_domain::RelativePath::as_str)),
        env,
        tmpfs: vec![TEMP_DIR.to_owned()],
        volume: Some((format!("{prefix}{VOLUME_SUFFIX}"), WORK_DIR.to_owned())),
        command: command(job.spec),
    })
}

/// The working folder: the copy of the project, or a workspace folder inside it.
fn workdir(workspace: Option<&str>) -> String {
    workspace.map_or_else(
        || PROJECT_DIR.to_owned(),
        |folder| format!("{PROJECT_DIR}{CONTAINER_SEPARATOR}{folder}"),
    )
}

/// The indexer program and its arguments, with the places in the container.
fn command(spec: &IndexerSpec) -> Vec<String> {
    let mut command = vec![spec.indexer.program.clone()];
    command.extend(spec.args.iter().map(|arg| {
        arg.replace(PLACEHOLDER_PROJECT, PROJECT_DIR)
            .replace(PLACEHOLDER_OUTPUT, CONTAINER_INDEX_FILE)
    }));
    command
}

/// The problem when no engine program can be started at all.
fn not_runnable(plan: &ContainerPlan, failure: &EngineFailure) -> ToolProblem {
    ToolProblem {
        program: plan.image.clone(),
        issue: ToolIssue::NotRunnable {
            output: failure_text(failure),
        },
    }
}

fn unavailable_by(plan: &ContainerPlan, failure: &EngineFailure) -> ContainerRunError {
    ContainerRunError::Unavailable(vec![not_runnable(plan, failure)])
}

fn failed(failure: Failure) -> ContainerRunError {
    ContainerRunError::Failed(failure)
}

fn engine_failed(failure: &EngineFailure) -> ContainerRunError {
    failed(Failure::Engine(failure_text(failure)))
}

fn started_failed(failure: EngineFailure) -> ContainerRunError {
    match failure {
        EngineFailure::TimedOut => ContainerRunError::Timeout,
        EngineFailure::Cancelled => ContainerRunError::Cancelled,
        other => engine_failed(&other),
    }
}

impl IndexRunner for ContainerIndexRunner {
    fn check(&self, spec: &IndexerSpec) -> IndexerStatus {
        let Some(plan) = spec.container.as_ref() else {
            return IndexerStatus::unavailable(vec![ToolProblem {
                program: spec.name.clone(),
                issue: ToolIssue::Missing,
            }]);
        };
        // A check has no project, so it cannot know the choice: the tool is ready if one of the
        // engines could run it, and a root daemon counts as usable because the release is the
        // owner's decision for each project. The run itself asks the choice again.
        let mut problems = Vec::new();
        for kind in [EngineKind::Docker, EngineKind::Podman] {
            let found = match self.engines.engine(kind, &self.data_dir) {
                Ok(engine) => Self::problems(engine.as_ref(), plan, true),
                Err(failure) => vec![not_runnable(plan, &failure)],
            };
            if found.is_empty() {
                return IndexerStatus::ready();
            }
            problems.extend(found);
        }
        IndexerStatus::unavailable(problems)
    }

    fn has_project_file(&self, spec: &IndexerSpec, root: &Path) -> bool {
        spec.project_files.is_empty()
            || std::fs::read_dir(root).is_ok_and(|entries| {
                entries.filter_map(Result::ok).any(|entry| {
                    let name = entry.file_name().to_string_lossy().into_owned();
                    spec.project_files.iter().any(|wanted| {
                        codeskimr_application::ports::matches_project_file(wanted, &name)
                    })
                })
            })
    }

    fn run(&self, job: &IndexJob<'_>, cancel: &CancelToken) -> Result<IndexArtifact, CodedError> {
        self.execute(job, cancel).map_err(CodedError::caused_by)
    }
}
