//! The container engine behind the container backend of level 2 (ADR 0138; adapter:
//! `codeskimr_container`).
//!
//! The port knows no flags. Whoever implements it starts Podman or Docker as a program and keeps
//! every engine specific option to itself. The arguments of `create` are made by the container
//! crate from a typed specification and are only handed through here.

use std::path::Path;
use std::time::Duration;

use codeskimr_domain::RelativePath;

use crate::cancel::CancelToken;

pub use crate::consts::{RUN_OUTPUT_FOLDER, RUN_PROJECT_FOLDER};

/// What `copy_in` puts into a container.
#[derive(Debug, Clone, Copy)]
pub struct CopyIn<'a> {
    /// The name of the container.
    pub container: &'a str,
    /// The project folder on the host.
    pub root: &'a Path,
    /// The files to copy, relative to `root`.
    pub files: &'a [RelativePath],
    /// The work folder in the container.
    pub work: &'a str,
    /// Files that the runner made itself: they are written into the project folder of the
    /// container from these bytes, whatever the project holds under that path.
    pub injected: &'a [Injected<'a>],
}

/// A file that the runner puts into the copy of the project from its own bytes.
#[derive(Debug, Clone, Copy)]
pub struct Injected<'a> {
    /// Where it lies, relative to the project folder.
    pub path: &'a RelativePath,
    /// What it holds.
    pub bytes: &'a [u8],
}

/// What `copy_out` takes out of a container.
#[derive(Debug, Clone, Copy)]
pub struct CopyOut<'a> {
    /// The name of the container.
    pub container: &'a str,
    /// The file in the container.
    pub from: &'a str,
    /// The file on the host; it must not exist.
    pub to: &'a Path,
    /// The largest size in bytes.
    pub max_bytes: u64,
}

/// Which engine answers.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EngineKind {
    /// Docker Engine or Docker Desktop.
    Docker,
    /// Podman, also with a `podman machine`.
    Podman,
}

/// Why a call to the engine gave no answer.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum EngineFailure {
    /// The program is missing, does not start or the daemon is gone; the text is short and
    /// without the output of the project.
    Unavailable(String),
    /// The time limit of the call ran out; the container is stopped.
    TimedOut,
    /// The caller cancelled; the container is stopped.
    Cancelled,
    /// The file to copy out is larger than the limit; nothing of it is left on the host.
    TooLarge,
    /// The engine refused the call or it ended with an error; the text is short.
    Failed(String),
}

/// How a started container ended.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EngineExit {
    /// The exit code, absent if a signal ended it.
    pub code: Option<i32>,
    /// The engine says the memory limit killed it.
    pub out_of_memory: bool,
}

/// Runs one container at a time per call. All methods are blocking.
pub trait ContainerEngine: Send + Sync {
    /// Which engine this is.
    fn kind(&self) -> EngineKind;

    /// The output of `info` as JSON text.
    ///
    /// # Errors
    /// [`EngineFailure`] if the engine does not answer.
    fn info(&self) -> Result<String, EngineFailure>;

    /// Whether the daemon runs on this computer, that is, the engine reaches it through a Unix
    /// socket or a named pipe. A remote daemon (a TCP or SSH endpoint) would receive a copy of the
    /// project on another machine, so a run must not start there. No answer means not local.
    ///
    /// # Errors
    /// [`EngineFailure`] if the engine does not answer.
    fn is_local(&self) -> Result<bool, EngineFailure>;

    /// Whether `image` (named by its digest) is present locally. Never pulls.
    ///
    /// # Errors
    /// [`EngineFailure`] if the engine does not answer.
    fn has_image(&self, image: &str) -> Result<bool, EngineFailure>;

    /// Creates the volume `name` for the run `run_id` (it carries the run label).
    ///
    /// # Errors
    /// [`EngineFailure::Failed`] if a volume of that name already exists: `volume create` of the
    /// engines would take the old one over silently, with the remains of another project in it.
    /// Also if the volume cannot be created.
    fn create_volume(&self, name: &str, run_id: &str) -> Result<(), EngineFailure>;

    /// Creates the internal network `name` for the run `run_id` (it carries the run label), with
    /// the address range `subnet` (CIDR). The network has no route out: neither to the internet
    /// nor to the host (`--internal`).
    ///
    /// # Errors
    /// [`EngineFailure::Failed`] if a network of that name exists, the range is taken or the
    /// network cannot be created.
    fn create_network(&self, name: &str, run_id: &str, subnet: &str) -> Result<(), EngineFailure>;

    /// Attaches the created container `name` to the normal network of the engine as well, so it
    /// has a way out. Only the egress proxy gets one.
    ///
    /// # Errors
    /// [`EngineFailure`] if the container cannot be attached.
    fn attach_outside(&self, name: &str) -> Result<(), EngineFailure>;

    /// Starts the container `name` and returns at once, without waiting for its end.
    ///
    /// # Errors
    /// [`EngineFailure`] if it cannot be started.
    fn start_background(&self, name: &str) -> Result<(), EngineFailure>;

    /// Whether the container `name` is running now.
    ///
    /// # Errors
    /// [`EngineFailure`] if the engine does not answer.
    fn is_running(&self, name: &str) -> Result<bool, EngineFailure>;

    /// What the container `name` wrote to its standard output and error, cut to a short size.
    ///
    /// # Errors
    /// [`EngineFailure`] if the engine does not answer.
    fn logs(&self, name: &str) -> Result<String, EngineFailure>;

    /// Creates a container from the arguments of `create` (made by the container crate) and
    /// returns its id, which names it exactly (a name could in theory be taken by another).
    ///
    /// # Errors
    /// [`EngineFailure`] if it cannot be created or the engine does not print an id.
    fn create(&self, args: &[String]) -> Result<String, EngineFailure>;

    /// What the engine reports about the created container `name` (its id from
    /// [`ContainerEngine::create`], or its name), as JSON (`inspect`). The caller checks that the
    /// hardening it asked for is really there before the container starts.
    ///
    /// # Errors
    /// [`EngineFailure`] if the engine does not answer.
    fn inspect(&self, name: &str) -> Result<String, EngineFailure>;

    /// Puts the run folder into the container `name`: the `files` (relative to `root`) below
    /// `<work>/project` with the same relative paths, and an empty folder `<work>/output` for the
    /// index. Only regular files: no link, no device, nothing that is not in the list. The caller
    /// has left out `.git`, secrets and what the scan excludes. The indexer runs as a user that
    /// is not root and has to write into both folders (build folders, the index), so the adapter
    /// makes the copied folders and files writable for every user. The call ends when `cancel`
    /// is raised or after a time limit of its own.
    ///
    /// # Errors
    /// [`EngineFailure::Cancelled`] or [`EngineFailure::TimedOut`] (nothing of the copy is left
    /// on the host), otherwise [`EngineFailure`] if the copy fails.
    fn copy_in(&self, job: &CopyIn<'_>, cancel: &CancelToken) -> Result<(), EngineFailure>;

    /// Starts the container and waits until it ends, at most `limit`.
    ///
    /// # Errors
    /// [`EngineFailure::TimedOut`] or [`EngineFailure::Cancelled`] (the container is killed), or
    /// another failure if it cannot be started or watched.
    fn start(
        &self,
        name: &str,
        limit: Duration,
        cancel: &CancelToken,
    ) -> Result<EngineExit, EngineFailure>;

    /// Copies the file `from` of the container `name` to the file `to` of the host, which the
    /// adapter creates anew and never reaches through a link. It stops reading at `max_bytes`,
    /// when `cancel` is raised, and after a time limit of its own.
    ///
    /// # Errors
    /// [`EngineFailure::TooLarge`] if the file is larger than `max_bytes` (nothing is left at
    /// `to`), [`EngineFailure::Cancelled`] or [`EngineFailure::TimedOut`], otherwise
    /// [`EngineFailure`] if the file does not exist or the copy fails.
    fn copy_out(&self, job: &CopyOut<'_>, cancel: &CancelToken) -> Result<(), EngineFailure>;

    /// The ids of all runs that have a container, network or volume with the label `codeskimr.run`
    /// (whoever made it): leftovers of a crash, and runs of other processes that are still
    /// alive. The caller must tell the two apart before it removes anything.
    ///
    /// # Errors
    /// [`EngineFailure`] if the engine does not answer.
    fn leftover_runs(&self) -> Result<Vec<String>, EngineFailure>;

    /// Kills and removes every container, network and volume with the label of the run `run_id`; best
    /// effort. `true` if nothing of the run is left.
    fn remove_run(&self, run_id: &str) -> bool;
}
