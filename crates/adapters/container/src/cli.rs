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
use std::time::{Duration, Instant};

use codeskimr_application::cancel::CancelToken;
use codeskimr_application::ports::{ContainerEngine, EngineExit, EngineFailure, EngineKind};

use crate::consts::{
    COPY_COMMAND, COPY_CONTENTS_SUFFIX, COPY_PATH_SEPARATOR, COPY_SECONDS, COPY_TO_STDOUT,
    ENGINE_ENV_ALLOW, IMAGE_INSPECT_ARGS, INFO_ARGS, KILL_ARGS, LABEL_FILTER,
    LABEL_VALUE_SEPARATOR, LIST_CONTAINERS_ARGS, LIST_VOLUMES_ARGS, MESSAGE_LIMIT_CHARS,
    NO_STATE_TEXT, NOT_FOUND_TEXT, NOT_STARTED_TEXT, OOM_TRUE, OUTPUT_LIMIT_BYTES, POLL_MILLIS,
    QUICK_SECONDS, REMOVE_CONTAINERS_ARGS, REMOVE_VOLUMES_ARGS, RUN_LABEL_KEY, START_ARGS,
    STATE_ARGS, VOLUME_CREATE_ARGS, VOLUME_EXISTS_TEXT, VOLUME_INSPECT_ARGS,
    WINDOWS_PROGRAM_SUFFIX,
};
use crate::engine::Engine;
use crate::staging::stage;
use crate::tar::read_single_file;

/// The result of one call of the program.
struct Exec {
    code: Option<i32>,
    stdout: Vec<u8>,
    stderr: String,
}

/// Docker or Podman, run as a program.
pub struct CliEngine {
    kind: EngineKind,
    program: PathBuf,
    scratch: PathBuf,
    env: Vec<(OsString, OsString)>,
}

impl CliEngine {
    /// The engine `kind`, found by its absolute path in `search_path`. `scratch` is the neutral
    /// working folder of the program and the place where files are staged for a copy. `source_env`
    /// is the environment of the application; only the allow list is taken from it.
    ///
    /// # Errors
    /// [`EngineFailure::Unavailable`] if the program is not found.
    pub fn new(
        kind: EngineKind,
        search_path: &OsStr,
        scratch: PathBuf,
        source_env: &[(OsString, OsString)],
    ) -> Result<Self, EngineFailure> {
        let program = locate(program_name(kind), search_path)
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
        let stderr = shorten(&String::from_utf8_lossy(&stderr.join().unwrap_or_default()));
        outcome.map(|code| Exec {
            code,
            stdout,
            stderr,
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

    /// Removes what `list` finds for the run with `remove`; `true` if the call succeeded.
    fn remove_listed(&self, list: &[&str], remove: &[&str], run_id: &str) -> bool {
        let Some(found) = self.listed(list, run_id) else {
            return false;
        };
        let names: Vec<&str> = found.iter().map(String::as_str).collect();
        names.is_empty()
            || self
                .quick(remove, &names)
                .is_ok_and(|done| done.code == Some(0))
    }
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
/// folder) are never searched.
fn locate(name: &str, search_path: &OsStr) -> Option<PathBuf> {
    std::env::split_paths(search_path)
        .filter(|folder| folder.is_absolute())
        .flat_map(|folder| {
            [
                folder.join(name),
                folder.join(format!("{name}{WINDOWS_PROGRAM_SUFFIX}")),
            ]
        })
        .find(|candidate| candidate.is_file())
}

/// Reads the output of a call in a thread, so a full pipe never blocks the call.
fn reader<R: Read + Send + 'static>(pipe: Option<R>) -> std::thread::JoinHandle<Vec<u8>> {
    std::thread::spawn(move || {
        let mut bytes = Vec::new();
        if let Some(pipe) = pipe {
            let _read = pipe.take(OUTPUT_LIMIT_BYTES).read_to_end(&mut bytes);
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

/// The first line of a message, cut to a short length.
fn shorten(text: &str) -> String {
    text.lines()
        .next()
        .unwrap_or_default()
        .chars()
        .take(MESSAGE_LIMIT_CHARS)
        .collect()
}

impl ContainerEngine for CliEngine {
    fn kind(&self) -> EngineKind {
        self.kind
    }

    fn info(&self) -> Result<String, EngineFailure> {
        self.succeed(INFO_ARGS, &[])
    }

    fn has_image(&self, image: &str) -> Result<bool, EngineFailure> {
        Ok(self.quick(IMAGE_INSPECT_ARGS, &[image])?.code == Some(0))
    }

    fn create_volume(&self, name: &str, run_id: &str) -> Result<(), EngineFailure> {
        if self.quick(VOLUME_INSPECT_ARGS, &[name])?.code == Some(0) {
            return Err(EngineFailure::Failed(VOLUME_EXISTS_TEXT.to_owned()));
        }
        let label = format!("{RUN_LABEL_KEY}{LABEL_VALUE_SEPARATOR}{run_id}");
        self.succeed(VOLUME_CREATE_ARGS, &["--label", &label, name])
            .map(drop)
    }

    fn create(&self, args: &[String]) -> Result<(), EngineFailure> {
        let args: Vec<&str> = args.iter().map(String::as_str).collect();
        self.succeed(&args, &[]).map(drop)
    }

    fn copy_in(
        &self,
        name: &str,
        root: &Path,
        files: &[codeskimr_domain::RelativePath],
        work: &str,
    ) -> Result<(), EngineFailure> {
        let staged = stage(&self.scratch, root, files)?;
        let source = format!("{}{COPY_CONTENTS_SUFFIX}", staged.path().display());
        let target = format!("{name}{COPY_PATH_SEPARATOR}{work}");
        let limit = Duration::from_secs(COPY_SECONDS);
        let done = self.exec(&[COPY_COMMAND, &source, &target], &[], limit, None)?;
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
        let ended = self.exec(START_ARGS, &[name], limit, Some(cancel));
        if let Err(stopped @ (EngineFailure::TimedOut | EngineFailure::Cancelled)) = ended {
            let _killed = self.quick(KILL_ARGS, &[name]);
            return Err(stopped);
        }
        ended?;
        let state = self.succeed(STATE_ARGS, &[name])?;
        let mut parts = state.split_whitespace();
        let code = parts.next().and_then(|text| text.parse::<i32>().ok());
        let killed = parts
            .next()
            .ok_or_else(|| EngineFailure::Failed(NO_STATE_TEXT.to_owned()))?;
        Ok(EngineExit {
            code,
            out_of_memory: killed == OOM_TRUE,
        })
    }

    fn copy_out(
        &self,
        name: &str,
        from: &str,
        to: &Path,
        max_bytes: u64,
    ) -> Result<(), EngineFailure> {
        let source = format!("{name}{COPY_PATH_SEPARATOR}{from}");
        let mut child = self
            .command(&[COPY_COMMAND, &source, COPY_TO_STDOUT], &[])
            .spawn()
            .map_err(|_| EngineFailure::Unavailable(NOT_STARTED_TEXT.to_owned()))?;
        let stdout = child.stdout.take();
        let result = stdout.map_or(Ok(()), |pipe| read_single_file(pipe, to, max_bytes));
        let _stopped = child.kill();
        let _waited = child.wait();
        result
    }

    fn remove_run(&self, run_id: &str) -> bool {
        let containers = self.remove_listed(LIST_CONTAINERS_ARGS, REMOVE_CONTAINERS_ARGS, run_id);
        let volumes = self.remove_listed(LIST_VOLUMES_ARGS, REMOVE_VOLUMES_ARGS, run_id);
        let none_left = [LIST_CONTAINERS_ARGS, LIST_VOLUMES_ARGS]
            .iter()
            .all(|list| {
                self.listed(list, run_id)
                    .is_some_and(|left| left.is_empty())
            });
        containers && volumes && none_left
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_program_is_found_only_by_an_absolute_folder() {
        let folder = tempfile::tempdir().unwrap();
        std::fs::write(folder.path().join("docker"), "").unwrap();
        let absolute = std::env::join_paths([folder.path()]).unwrap();
        assert_eq!(
            locate("docker", &absolute),
            Some(folder.path().join("docker"))
        );
        let relative = std::env::join_paths([".", ""]).unwrap();
        assert_eq!(locate("docker", &relative), None);
        assert_eq!(locate("podman", &absolute), None);
    }

    #[test]
    fn messages_are_cut_to_one_short_line() {
        assert_eq!(shorten("first\nsecond"), "first");
        assert_eq!(shorten(&"x".repeat(1000)).len(), MESSAGE_LIMIT_CHARS);
    }

    #[test]
    fn only_the_allow_list_of_the_environment_reaches_the_program() {
        let folder = tempfile::tempdir().unwrap();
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
