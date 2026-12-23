//! The adapter behind the `ContainerEngine` port: starts the program of Docker or Podman.
//!
//! The program is looked up by its absolute path in the search path of the user (never in the
//! working folder or the project), runs with a neutral working folder and an environment of a
//! short allow list (`DOCKER_HOST`, `DOCKER_CONTEXT`, `CONTAINER_HOST` and `DOCKER_CONFIG` are
//! not passed on), takes its arguments as an argument vector (no shell) and has its input closed.
//! What it prints is shortened before it goes into an error.

use std::ffi::{OsStr, OsString};
use std::io::Read;
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::sync::Arc;
use std::time::{Duration, Instant};

use codeskimr_application::cancel::CancelToken;
use codeskimr_application::ports::{
    ContainerEngine, CopyIn, CopyOut, EngineExit, EngineFailure, EngineKind,
};

use crate::consts::{
    CONTAINER_ID_MAX_CHARS, CONTAINER_ID_MIN_CHARS, CONTAINER_ID_MISSING, COPY_COMMAND,
    COPY_CONTENTS_SUFFIX, COPY_PATH_SEPARATOR, COPY_SECONDS, COPY_TO_STDOUT, DOCKER_ENDPOINT_ARGS,
    DOCKER_OUTSIDE_NETWORK, ENGINE_ENV_ALLOW, ERROR_LINE_START, EXITED_STATUS, IMAGE_INSPECT_ARGS,
    INFO_ARGS, INSPECT_ARGS, KILL_ARGS, LABEL_FILTER, LABEL_OPTION, LABEL_VALUE_SEPARATOR,
    LIST_CONTAINER_NAMES_ARGS, LIST_CONTAINERS_ARGS, LIST_NETWORK_NAMES_ARGS, LIST_NETWORKS_ARGS,
    LIST_VOLUME_NAMES_ARGS, LIST_VOLUMES_ARGS, LOGS_ARGS, MESSAGE_LIMIT_CHARS, NAME_JOIN,
    NETWORK_CONNECT_ARGS, NETWORK_CREATE_ARGS, NETWORK_EXISTS_TEXT, NETWORK_INSPECT_ARGS,
    NETWORK_NAME_PREFIX, NO_STATE_TEXT, NOT_FOUND_TEXT, NOT_STARTED_TEXT, OOM_TRUE, OPTION_END,
    OUTPUT_LIMIT_BYTES, PODMAN_OUTSIDE_NETWORK, POLL_MILLIS, QUICK_SECONDS, REMOVE_CONTAINERS_ARGS,
    REMOVE_NETWORKS_ARGS, REMOVE_VOLUMES_ARGS, RUN_ID_HEX_CHARS, RUN_LABEL_KEY, RUNNING_ARGS,
    START_ARGS, START_BACKGROUND_ARGS, STATE_ARGS, STATE_ATTEMPTS, STATE_RETRY_MILLIS, STEP_ENDED,
    STEP_FAILED, STEP_JOIN, STEP_LEFT, STEP_LISTING_FAILED, SUBNET_OPTION, TRUE_TEXT,
    VOLUME_CREATE_ARGS, VOLUME_EXISTS_TEXT, VOLUME_INSPECT_ARGS, WINDOWS_PROGRAM_SUFFIX,
};
use crate::engine::Engine;
use crate::info::{docker_endpoint_is_local, podman_service_is_local};
use crate::provider::EngineProvider;
use crate::staging::stage_with;
use crate::tar::read_single_file;

/// The result of one call of the program.
struct Exec {
    code: Option<i32>,
    stdout: Vec<u8>,
    stderr: String,
    /// The whole standard error, not shortened: `logs` returns the standard error of the
    /// container there.
    stderr_full: String,
}

/// Docker or Podman, run as a program.
pub struct CliEngine {
    kind: EngineKind,
    program: PathBuf,
    scratch: PathBuf,
    env: Vec<(OsString, OsString)>,
}

impl CliEngine {
    /// Read the exit code and the memory-kill flag of a container that was waited for.
    ///
    /// Rootless Podman can report a state other than `exited` for a short moment after the
    /// attached start returned, so the state is read again a bounded number of times.
    fn exited_state(&self, name: &str) -> Result<(Option<i32>, bool), EngineFailure> {
        for attempt in 0..STATE_ATTEMPTS {
            if attempt > 0 {
                std::thread::sleep(Duration::from_millis(STATE_RETRY_MILLIS));
            }
            let state = self.succeed(STATE_ARGS, &[OPTION_END, name])?;
            let mut parts = state.split_whitespace();
            let code = parts.next().and_then(|text| text.parse::<i32>().ok());
            let killed = parts.next().map(|text| text == OOM_TRUE);
            if killed.is_some() && parts.next() == Some(EXITED_STATUS) {
                return Ok((code, killed == Some(true)));
            }
        }
        Err(EngineFailure::Failed(NO_STATE_TEXT.to_owned()))
    }

    /// The engine `kind`, found by its absolute path in `search_path`. A folder of the search
    /// path that lies inside `project_root` is skipped, and so is a program that resolves into it.
    /// `scratch` is the neutral working folder of the program and the place where files are
    /// staged for a copy. `source_env` is the environment of the application; only the allow list
    /// is taken from it.
    ///
    /// # Errors
    /// [`EngineFailure::Unavailable`] if the program is not found.
    pub fn new(
        kind: EngineKind,
        search_path: &OsStr,
        project_root: &Path,
        scratch: PathBuf,
        source_env: &[(OsString, OsString)],
    ) -> Result<Self, EngineFailure> {
        let program = locate(program_name(kind), search_path, project_root)
            .ok_or_else(|| EngineFailure::Unavailable(NOT_FOUND_TEXT.to_owned()))?;
        let env = source_env
            .iter()
            .filter(|(name, _)| {
                let name = name.to_string_lossy();
                ENGINE_ENV_ALLOW
                    .iter()
                    .any(|allowed| allowed.eq_ignore_ascii_case(&name))
            })
            .cloned()
            .collect();
        Ok(Self {
            kind,
            program,
            scratch,
            env,
        })
    }

    fn command(&self, args: &[&str], more: &[&str]) -> Command {
        let mut command = Command::new(&self.program);
        command
            .args(args)
            .args(more)
            .env_clear()
            .envs(self.env.iter().cloned())
            .current_dir(&self.scratch)
            .stdin(Stdio::null())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped());
        command
    }

    /// Runs the program with `args` and waits at most `limit` (and until `cancel` is raised).
    fn exec(
        &self,
        args: &[&str],
        more: &[&str],
        limit: Duration,
        cancel: Option<&CancelToken>,
    ) -> Result<Exec, EngineFailure> {
        let mut child = self
            .command(args, more)
            .spawn()
            .map_err(|_| EngineFailure::Unavailable(NOT_STARTED_TEXT.to_owned()))?;
        let stdout = reader(child.stdout.take());
        let stderr = reader(child.stderr.take());
        let outcome = wait(&mut child, limit, cancel);
        let stdout = stdout.join().unwrap_or_default();
        let stderr_full = String::from_utf8_lossy(&stderr.join().unwrap_or_default()).into_owned();
        let stderr = shorten(&stderr_full);
        outcome.map(|code| Exec {
            code,
            stdout,
            stderr,
            stderr_full,
        })
    }

    fn quick(&self, args: &[&str], more: &[&str]) -> Result<Exec, EngineFailure> {
        self.exec(args, more, Duration::from_secs(QUICK_SECONDS), None)
    }

    /// The output of a call that must end with code 0.
    fn succeed(&self, args: &[&str], more: &[&str]) -> Result<String, EngineFailure> {
        let done = self.quick(args, more)?;
        if done.code == Some(0) {
            Ok(String::from_utf8_lossy(&done.stdout).into_owned())
        } else {
            Err(EngineFailure::Failed(done.stderr))
        }
    }

    /// The ids or names that a list call prints for the label of the run; `None` if the call
    /// failed, which is not the same as nothing being left.
    fn listed(&self, list: &[&str], run_id: &str) -> Option<Vec<String>> {
        let filter = label_filter(run_id);
        let text = self.succeed(list, &[&filter]).ok()?;
        Some(text.split_whitespace().map(str::to_owned).collect())
    }

    /// Removes what `list` finds for the run with `remove`.
    fn remove_listed(&self, list: &[&str], remove: &[&str], run_id: &str) -> Result<(), String> {
        let Some(found) = self.listed(list, run_id) else {
            return Err([STEP_LISTING_FAILED, &list.join(STEP_JOIN)].concat());
        };
        let names: Vec<&str> = found.iter().map(String::as_str).collect();
        if names.is_empty() {
            return Ok(());
        }
        let arguments: Vec<&str> = std::iter::once(OPTION_END).chain(names).collect();
        match self.quick(remove, &arguments) {
            Ok(done) if done.code == Some(0) => Ok(()),
            Ok(done) => Err([
                STEP_ENDED,
                &remove.join(STEP_JOIN),
                STEP_JOIN,
                &done.code.map_or_else(String::new, |code| code.to_string()),
                STEP_JOIN,
                &done.stderr_full,
            ]
            .concat()),
            Err(_) => Err([STEP_FAILED, &remove.join(STEP_JOIN)].concat()),
        }
    }

    /// Removes everything with the label of the run and checks that nothing is left; the error
    /// says which step failed (for the tests of the engines, the port only needs a yes or no).
    ///
    /// The reason holds the whole error text of the engine and is only for the tests of the
    /// engines: it never goes into a text for the user or into a log (the port method
    /// `remove_run` returns a yes or no only).
    ///
    /// # Errors
    /// The first step that failed, with the text of the engine.
    pub fn remove_run_checked(&self, run_id: &str) -> Result<(), String> {
        let containers = self.remove_listed(LIST_CONTAINERS_ARGS, REMOVE_CONTAINERS_ARGS, run_id);
        // Networks only after their containers are gone, volumes last.
        let networks = self.remove_listed(LIST_NETWORKS_ARGS, REMOVE_NETWORKS_ARGS, run_id);
        let volumes = self.remove_listed(LIST_VOLUMES_ARGS, REMOVE_VOLUMES_ARGS, run_id);
        // What counts is that nothing of the run is left: a removal that ends with an error but
        // leaves nothing behind (Podman reports a failed clean-up of the network helper of a
        // rootless user this way) is no failure.
        let mut leftover = Ok(());
        for list in [LIST_CONTAINERS_ARGS, LIST_NETWORKS_ARGS, LIST_VOLUMES_ARGS] {
            match self.listed(list, run_id) {
                Some(left) if left.is_empty() => {}
                _ => leftover = Err([STEP_LEFT, &list.join(STEP_JOIN)].concat()),
            }
        }
        leftover.or_else(|left: String| containers.and(networks).and(volumes).and(Err(left)))
    }
}

/// The id of the run in the name of one of its objects (`codeskimr-<id>-<what>`). Only a name in
/// exactly that form gives an id; the objects are then removed by their label, never by the name.
fn run_id_of(name: &str) -> Option<String> {
    let rest = name.strip_prefix(NETWORK_NAME_PREFIX)?;
    let (id, _) = rest.split_once(NAME_JOIN)?;
    let hex = id.len() == RUN_ID_HEX_CHARS
        && id
            .bytes()
            .all(|b| b.is_ascii_hexdigit() && !b.is_ascii_uppercase());
    hex.then(|| id.to_owned())
}

fn program_name(kind: EngineKind) -> &'static str {
    match kind {
        EngineKind::Docker => Engine::Docker.program(),
        EngineKind::Podman => Engine::Podman.program(),
    }
}

fn label_filter(run_id: &str) -> String {
    format!("{LABEL_FILTER}{RUN_LABEL_KEY}{LABEL_VALUE_SEPARATOR}{run_id}")
}

/// The absolute path of `name` in the folders of `search_path`; relative entries (the working
/// folder) and everything that lies inside `project_root`, also through a link, are never used.
fn locate(name: &str, search_path: &OsStr, project_root: &Path) -> Option<PathBuf> {
    // Without a resolved project folder nothing can be told apart from it: no program is used.
    let avoid = project_root.canonicalize().ok()?;
    let outside = |path: &Path| {
        path.canonicalize()
            .is_ok_and(|real| !real.starts_with(&avoid))
    };
    std::env::split_paths(search_path)
        .filter(|folder| folder.is_absolute() && outside(folder))
        .flat_map(|folder| {
            [
                folder.join(name),
                folder.join(format!("{name}{WINDOWS_PROGRAM_SUFFIX}")),
            ]
        })
        .find(|candidate| candidate.is_file() && outside(candidate))
}

/// Reads the output of a call in a thread, so a full pipe never blocks the call. What comes after
/// the limit is read and thrown away: closing the pipe would end the program with an error while
/// the container goes on.
fn reader<R: Read + Send + 'static>(pipe: Option<R>) -> std::thread::JoinHandle<Vec<u8>> {
    std::thread::spawn(move || {
        let mut bytes = Vec::new();
        if let Some(mut pipe) = pipe {
            let _read = (&mut pipe).take(OUTPUT_LIMIT_BYTES).read_to_end(&mut bytes);
            let _rest = std::io::copy(&mut pipe, &mut std::io::sink());
        }
        bytes
    })
}

/// Waits for the end of `child`; kills it when the time or the cancel comes first.
fn wait(
    child: &mut Child,
    limit: Duration,
    cancel: Option<&CancelToken>,
) -> Result<Option<i32>, EngineFailure> {
    let deadline = Instant::now() + limit;
    loop {
        match child.try_wait() {
            Ok(Some(status)) => return Ok(status.code()),
            Ok(None) => {}
            Err(_) => return Err(EngineFailure::Unavailable(NOT_STARTED_TEXT.to_owned())),
        }
        let stopped = if cancel.is_some_and(CancelToken::is_cancelled) {
            Some(EngineFailure::Cancelled)
        } else if Instant::now() >= deadline {
            Some(EngineFailure::TimedOut)
        } else {
            None
        };
        if let Some(failure) = stopped {
            let _killed = child.kill();
            let _waited = child.wait();
            return Err(failure);
        }
        std::thread::sleep(Duration::from_millis(POLL_MILLIS));
    }
}

/// Waits for the result of the reading thread; a time limit or a raised cancel ends the wait.
fn await_copy(
    result: &std::sync::mpsc::Receiver<Result<(), EngineFailure>>,
    limit: Duration,
    cancel: &CancelToken,
) -> Result<(), EngineFailure> {
    let deadline = Instant::now() + limit;
    loop {
        match result.recv_timeout(Duration::from_millis(POLL_MILLIS)) {
            Ok(done) => return done,
            Err(std::sync::mpsc::RecvTimeoutError::Disconnected) => {
                return Err(EngineFailure::Failed(NOT_STARTED_TEXT.to_owned()));
            }
            Err(std::sync::mpsc::RecvTimeoutError::Timeout) => {}
        }
        if cancel.is_cancelled() {
            return Err(EngineFailure::Cancelled);
        }
        if Instant::now() >= deadline {
            return Err(EngineFailure::TimedOut);
        }
    }
}

/// The line of a message that says what failed, cut to a short length: the line that starts with
/// `Error` (Podman and Docker print it last, after log lines of their own), or else the first.
fn shorten(text: &str) -> String {
    let error = text
        .lines()
        .find(|line| line.trim_start().starts_with(ERROR_LINE_START));
    error
        .or_else(|| text.lines().next())
        .unwrap_or_default()
        .chars()
        .take(MESSAGE_LIMIT_CHARS)
        .collect()
}

/// Makes a [`CliEngine`] for every check or run, searching the program in `search_path` and never
/// inside the folder it is told to avoid.
pub struct CliEngines {
    search_path: OsString,
    scratch: PathBuf,
    source_env: Vec<(OsString, OsString)>,
}

impl CliEngines {
    /// A provider for the programs of both engines. `search_path` is the `PATH` of the user,
    /// `scratch` the neutral working folder and `source_env` the environment of the application
    /// (only the allow list reaches the program).
    #[must_use]
    pub fn new(
        search_path: OsString,
        scratch: PathBuf,
        source_env: Vec<(OsString, OsString)>,
    ) -> Self {
        Self {
            search_path,
            scratch,
            source_env,
        }
    }
}

impl EngineProvider for CliEngines {
    fn engine(
        &self,
        kind: EngineKind,
        avoid: &Path,
    ) -> Result<Arc<dyn ContainerEngine>, EngineFailure> {
        let engine = CliEngine::new(
            kind,
            &self.search_path,
            avoid,
            self.scratch.clone(),
            &self.source_env,
        )?;
        Ok(Arc::new(engine))
    }
}

impl ContainerEngine for CliEngine {
    fn kind(&self) -> EngineKind {
        self.kind
    }

    fn info(&self) -> Result<String, EngineFailure> {
        self.succeed(INFO_ARGS, &[])
    }

    fn is_local(&self) -> Result<bool, EngineFailure> {
        Ok(match self.kind {
            EngineKind::Docker => {
                docker_endpoint_is_local(&self.succeed(DOCKER_ENDPOINT_ARGS, &[])?)
            }
            EngineKind::Podman => podman_service_is_local(&self.info()?),
        })
    }

    fn has_image(&self, image: &str) -> Result<bool, EngineFailure> {
        Ok(self.quick(IMAGE_INSPECT_ARGS, &[OPTION_END, image])?.code == Some(0))
    }

    fn create_volume(&self, name: &str, run_id: &str) -> Result<(), EngineFailure> {
        if self.quick(VOLUME_INSPECT_ARGS, &[OPTION_END, name])?.code == Some(0) {
            return Err(EngineFailure::Failed(VOLUME_EXISTS_TEXT.to_owned()));
        }
        let label = format!("{LABEL_OPTION}{RUN_LABEL_KEY}{LABEL_VALUE_SEPARATOR}{run_id}");
        self.succeed(VOLUME_CREATE_ARGS, &[&label, OPTION_END, name])
            .map(drop)
    }

    fn create_network(&self, name: &str, run_id: &str, subnet: &str) -> Result<(), EngineFailure> {
        if self.quick(NETWORK_INSPECT_ARGS, &[OPTION_END, name])?.code == Some(0) {
            return Err(EngineFailure::Failed(NETWORK_EXISTS_TEXT.to_owned()));
        }
        let label = format!("{LABEL_OPTION}{RUN_LABEL_KEY}{LABEL_VALUE_SEPARATOR}{run_id}");
        let range = format!("{SUBNET_OPTION}{subnet}");
        self.succeed(NETWORK_CREATE_ARGS, &[&label, &range, OPTION_END, name])
            .map(drop)
    }

    fn attach_outside(&self, name: &str) -> Result<(), EngineFailure> {
        let outside = match self.kind {
            EngineKind::Docker => DOCKER_OUTSIDE_NETWORK,
            EngineKind::Podman => PODMAN_OUTSIDE_NETWORK,
        };
        self.succeed(NETWORK_CONNECT_ARGS, &[OPTION_END, outside, name])
            .map(drop)
    }

    fn start_background(&self, name: &str) -> Result<(), EngineFailure> {
        self.succeed(START_BACKGROUND_ARGS, &[OPTION_END, name])
            .map(drop)
    }

    fn is_running(&self, name: &str) -> Result<bool, EngineFailure> {
        Ok(self.succeed(RUNNING_ARGS, &[OPTION_END, name])?.trim() == TRUE_TEXT)
    }

    fn logs(&self, name: &str) -> Result<String, EngineFailure> {
        let done = self.quick(LOGS_ARGS, &[OPTION_END, name])?;
        if done.code != Some(0) {
            return Err(EngineFailure::Failed(done.stderr));
        }
        // The engine CLI prints the standard output of the container to its own standard output
        // and the standard error of the container to its own standard error (the proxy writes to
        // the latter), so both are returned.
        let mut text = String::from_utf8_lossy(&done.stdout).into_owned();
        text.push_str(&done.stderr_full);
        Ok(text)
    }

    fn create(&self, args: &[String]) -> Result<String, EngineFailure> {
        let args: Vec<&str> = args.iter().map(String::as_str).collect();
        let printed = self.succeed(&args, &[])?;
        // The id is the last line; anything that is not an id is no answer (it is passed to
        // `inspect` after `--`, but it is never trusted to be one).
        let id = printed
            .lines()
            .map(str::trim)
            .rfind(|line| !line.is_empty());
        id.filter(|id| {
            (CONTAINER_ID_MIN_CHARS..=CONTAINER_ID_MAX_CHARS).contains(&id.len())
                && id.chars().all(|c| c.is_ascii_hexdigit())
        })
        .map(str::to_owned)
        .ok_or_else(|| EngineFailure::Failed(CONTAINER_ID_MISSING.to_owned()))
    }

    fn inspect(&self, name: &str) -> Result<String, EngineFailure> {
        self.succeed(INSPECT_ARGS, &[OPTION_END, name])
    }

    fn copy_in(&self, job: &CopyIn<'_>, cancel: &CancelToken) -> Result<(), EngineFailure> {
        let staged = stage_with(&self.scratch, job.root, job.files, job.injected, cancel)?;
        let source = format!("{}{COPY_CONTENTS_SUFFIX}", staged.path().display());
        let target = format!("{}{COPY_PATH_SEPARATOR}{}", job.container, job.work);
        let limit = Duration::from_secs(COPY_SECONDS);
        let done = self.exec(
            &[COPY_COMMAND, OPTION_END, &source, &target],
            &[],
            limit,
            Some(cancel),
        )?;
        if done.code == Some(0) {
            Ok(())
        } else {
            Err(EngineFailure::Failed(done.stderr))
        }
    }

    fn start(
        &self,
        name: &str,
        limit: Duration,
        cancel: &CancelToken,
    ) -> Result<EngineExit, EngineFailure> {
        let ended = self.exec(START_ARGS, &[OPTION_END, name], limit, Some(cancel));
        if let Err(stopped @ (EngineFailure::TimedOut | EngineFailure::Cancelled)) = ended {
            let _killed = self.quick(KILL_ARGS, &[OPTION_END, name]);
            return Err(stopped);
        }
        ended?;
        let (code, out_of_memory) = self.exited_state(name)?;
        Ok(EngineExit {
            code,
            out_of_memory,
        })
    }

    fn copy_out(&self, job: &CopyOut<'_>, cancel: &CancelToken) -> Result<(), EngineFailure> {
        let source = format!("{}{COPY_PATH_SEPARATOR}{}", job.container, job.from);
        let mut child = self
            .command(&[COPY_COMMAND, OPTION_END, &source, COPY_TO_STDOUT], &[])
            .spawn()
            .map_err(|_| EngineFailure::Unavailable(NOT_STARTED_TEXT.to_owned()))?;
        let Some(pipe) = child.stdout.take() else {
            return Err(EngineFailure::Unavailable(NOT_STARTED_TEXT.to_owned()));
        };
        let (target, max_bytes) = (job.to.to_path_buf(), job.max_bytes);
        let (done, result) = std::sync::mpsc::channel();
        let reading = std::thread::spawn(move || {
            let _sent = done.send(read_single_file(pipe, &target, max_bytes));
        });
        let outcome = await_copy(&result, Duration::from_secs(COPY_SECONDS), cancel);
        let _stopped = child.kill();
        let _waited = child.wait();
        let _joined = reading.join();
        if outcome.is_err() {
            let _removed = std::fs::remove_file(job.to);
        }
        outcome
    }

    fn leftover_runs(&self) -> Result<Vec<String>, EngineFailure> {
        let filter = format!("{LABEL_FILTER}{RUN_LABEL_KEY}");
        let mut ids = Vec::new();
        for list in [
            LIST_CONTAINER_NAMES_ARGS,
            LIST_NETWORK_NAMES_ARGS,
            LIST_VOLUME_NAMES_ARGS,
        ] {
            let text = self.succeed(list, &[&filter])?;
            ids.extend(text.split_whitespace().filter_map(run_id_of));
        }
        ids.sort();
        ids.dedup();
        Ok(ids)
    }

    fn remove_run(&self, run_id: &str) -> bool {
        self.remove_run_checked(run_id).is_ok()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_a_name_of_the_form_of_a_run_gives_an_id() {
        let id = "0123456789abcdef0123456789abcdef";
        assert_eq!(
            run_id_of(&format!("codeskimr-{id}-net")),
            Some(id.to_owned())
        );
        assert_eq!(
            run_id_of(&format!("codeskimr-{id}-work")),
            Some(id.to_owned())
        );
        for other in [
            "codeskimr-0123456789ABCDEF0123456789abcdef-net",
            "bridge",
            "codeskimr-short-net",
            "codeskimr-xyz",
            "my-codeskimr-net",
            &format!("codeskimr-{id}"),
        ] {
            assert_eq!(run_id_of(other), None, "{other}");
        }
    }

    #[test]
    fn the_program_is_found_only_by_an_absolute_folder() {
        let folder = tempfile::tempdir().unwrap();
        let project = tempfile::tempdir().unwrap();
        std::fs::write(folder.path().join("docker"), "").unwrap();
        let absolute = std::env::join_paths([folder.path()]).unwrap();
        assert_eq!(
            locate("docker", &absolute, project.path()),
            Some(folder.path().join("docker"))
        );
        let relative = std::env::join_paths([".", ""]).unwrap();
        assert_eq!(locate("docker", &relative, project.path()), None);
        assert_eq!(locate("podman", &absolute, project.path()), None);
    }

    #[test]
    fn a_program_inside_the_project_is_never_used() {
        let project = tempfile::tempdir().unwrap();
        std::fs::create_dir_all(project.path().join("bin")).unwrap();
        std::fs::write(project.path().join("bin/docker"), "").unwrap();
        let search = std::env::join_paths([project.path().join("bin")]).unwrap();
        assert_eq!(locate("docker", &search, project.path()), None);
    }

    #[cfg(unix)]
    #[test]
    fn a_program_that_links_into_the_project_is_never_used() {
        let project = tempfile::tempdir().unwrap();
        std::fs::write(project.path().join("docker"), "").unwrap();
        let folder = tempfile::tempdir().unwrap();
        std::os::unix::fs::symlink(project.path().join("docker"), folder.path().join("docker"))
            .unwrap();
        let search = std::env::join_paths([folder.path()]).unwrap();
        assert_eq!(locate("docker", &search, project.path()), None);
    }

    #[test]
    fn without_a_resolved_project_folder_no_program_is_used() {
        let folder = tempfile::tempdir().unwrap();
        std::fs::write(folder.path().join("docker"), "").unwrap();
        let search = std::env::join_paths([folder.path()]).unwrap();
        assert_eq!(
            locate("docker", &search, Path::new("/nonexistent-project")),
            None
        );
    }

    #[test]
    fn messages_are_cut_to_one_short_line() {
        assert_eq!(shorten("first\nsecond"), "first");
        assert_eq!(
            shorten("level=error msg=x\nError: the reason"),
            "Error: the reason"
        );
        assert_eq!(shorten(&"x".repeat(1000)).len(), MESSAGE_LIMIT_CHARS);
    }

    #[test]
    fn only_the_allow_list_of_the_environment_reaches_the_program() {
        let folder = tempfile::tempdir().unwrap();
        let project = tempfile::tempdir().unwrap();
        std::fs::write(folder.path().join("docker"), "").unwrap();
        let search = std::env::join_paths([folder.path()]).unwrap();
        let source: Vec<(OsString, OsString)> = [
            ("PATH", "p"),
            ("HOME", "h"),
            ("DOCKER_HOST", "tcp://evil"),
            ("DOCKER_CONTEXT", "evil"),
            ("CONTAINER_HOST", "evil"),
            ("DOCKER_CONFIG", "evil"),
            ("GITHUB_TOKEN", "t"),
        ]
        .iter()
        .map(|(k, v)| ((*k).into(), (*v).into()))
        .collect();
        let engine = CliEngine::new(
            EngineKind::Docker,
            &search,
            project.path(),
            folder.path().to_path_buf(),
            &source,
        )
        .unwrap();
        let names: Vec<String> = engine
            .env
            .iter()
            .map(|(k, _)| k.to_string_lossy().into_owned())
            .collect();
        assert_eq!(names, ["PATH", "HOME"]);
    }
}
