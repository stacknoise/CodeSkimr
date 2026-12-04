//! What an engine says about itself, read from `info` (ADR 0138, point 4). The result is read,
//! never assumed: a missing or unknown field is no answer, and no answer means no container run.

use serde_json::Value;

use crate::consts::LOCAL_ENDPOINT_PREFIXES;
use crate::consts::{
    DOCKER_DESKTOP_OS, DOCKER_OPTION_SEPARATOR, DOCKER_OS_KEY, DOCKER_ROOTLESS_OPTION,
    DOCKER_SECURITY_KEY, INFO_ERROR_NOT_JSON, INFO_ERROR_UNKNOWN, PODMAN_HOST_KEY,
    PODMAN_REMOTE_KEY, PODMAN_ROOTLESS_KEY, PODMAN_SECURITY_KEY,
};
use crate::engine::Engine;

/// The kind of daemon behind a container engine.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Daemon {
    /// Rootless Docker or rootless Podman: an escape ends as the user, not as root.
    Rootless,
    /// Docker Desktop: the daemon runs in a virtual machine, away from the files of the user.
    DesktopVm,
    /// A daemon that runs as root. It runs a container only with the explicit release of the
    /// owner (ADR 0138, point 4).
    Root,
}

impl Daemon {
    /// Whether a run may start: rootless and the virtual machine do, the root daemon only with
    /// the release of the owner.
    #[must_use]
    pub const fn may_run(self, root_released: bool) -> bool {
        match self {
            Self::Rootless | Self::DesktopVm => true,
            Self::Root => root_released,
        }
    }
}

/// Why the output of `info` gives no answer.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum InfoError {
    /// The output is not JSON.
    #[error("{}", INFO_ERROR_NOT_JSON)]
    NotJson,
    /// The field that tells the kind of daemon is missing or not of the expected type.
    #[error("{}", INFO_ERROR_UNKNOWN)]
    Unknown,
}

/// Reads the kind of the daemon from the JSON that `docker info --format '{{json .}}'` or
/// `podman info --format json` printed.
///
/// # Errors
/// [`InfoError`] when the text is not JSON or does not tell the kind of the daemon.
pub fn classify_info(engine: Engine, json: &str) -> Result<Daemon, InfoError> {
    let info: Value = serde_json::from_str(json).map_err(|_| InfoError::NotJson)?;
    match engine {
        Engine::Docker => classify_docker(&info),
        Engine::Podman => classify_podman(&info),
    }
}

fn classify_docker(info: &Value) -> Result<Daemon, InfoError> {
    let options = info
        .get(DOCKER_SECURITY_KEY)
        .and_then(Value::as_array)
        .ok_or(InfoError::Unknown)?;
    let rootless = options.iter().filter_map(Value::as_str).any(|option| {
        option
            .split(DOCKER_OPTION_SEPARATOR)
            .any(|part| part == DOCKER_ROOTLESS_OPTION)
    });
    let desktop = info
        .get(DOCKER_OS_KEY)
        .and_then(Value::as_str)
        .is_some_and(|os| os == DOCKER_DESKTOP_OS);
    Ok(if rootless {
        Daemon::Rootless
    } else if desktop {
        Daemon::DesktopVm
    } else {
        Daemon::Root
    })
}

fn classify_podman(info: &Value) -> Result<Daemon, InfoError> {
    let rootless = info
        .get(PODMAN_HOST_KEY)
        .and_then(|host| host.get(PODMAN_SECURITY_KEY))
        .and_then(|security| security.get(PODMAN_ROOTLESS_KEY))
        .and_then(Value::as_bool)
        .ok_or(InfoError::Unknown)?;
    Ok(if rootless {
        Daemon::Rootless
    } else {
        Daemon::Root
    })
}

/// Whether the endpoint that Docker connects to is on this computer: a Unix socket or a named
/// pipe. Anything else, also an empty answer, is not.
#[must_use]
pub fn docker_endpoint_is_local(endpoint: &str) -> bool {
    let endpoint = endpoint.trim();
    LOCAL_ENDPOINT_PREFIXES
        .iter()
        .any(|prefix| endpoint.starts_with(prefix))
}

/// Whether `podman info` says that the daemon is on this computer. A missing or odd field is no
/// answer and counts as not local.
#[must_use]
pub fn podman_service_is_local(json: &str) -> bool {
    serde_json::from_str::<Value>(json)
        .ok()
        .and_then(|info| info.get(PODMAN_HOST_KEY)?.get(PODMAN_REMOTE_KEY)?.as_bool())
        .is_some_and(|remote| !remote)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn docker_desktop_is_the_virtual_machine() {
        let json = r#"{"SecurityOptions":["name=seccomp,profile=builtin"],"OperatingSystem":"Docker Desktop"}"#;
        assert_eq!(classify_info(Engine::Docker, json), Ok(Daemon::DesktopVm));
    }

    #[test]
    fn rootless_docker_is_rootless_and_a_plain_daemon_is_root() {
        let rootless =
            r#"{"SecurityOptions":["name=seccomp","name=rootless"],"OperatingSystem":"Ubuntu"}"#;
        let root = r#"{"SecurityOptions":["name=seccomp"],"OperatingSystem":"Ubuntu"}"#;
        assert_eq!(
            classify_info(Engine::Docker, rootless),
            Ok(Daemon::Rootless)
        );
        assert_eq!(classify_info(Engine::Docker, root), Ok(Daemon::Root));
        let profile = r#"{"SecurityOptions":["name=seccomp,profile=/etc/docker/rootless-seccomp.json"],"OperatingSystem":"Ubuntu"}"#;
        assert_eq!(classify_info(Engine::Docker, profile), Ok(Daemon::Root));
    }

    #[test]
    fn podman_tells_rootless_in_its_host_section() {
        let rootless = r#"{"host":{"security":{"rootless":true}}}"#;
        let root = r#"{"host":{"security":{"rootless":false}}}"#;
        assert_eq!(
            classify_info(Engine::Podman, rootless),
            Ok(Daemon::Rootless)
        );
        assert_eq!(classify_info(Engine::Podman, root), Ok(Daemon::Root));
    }

    #[test]
    fn only_a_socket_or_a_pipe_is_local() {
        assert!(docker_endpoint_is_local("unix:///var/run/docker.sock\n"));
        assert!(docker_endpoint_is_local("npipe:////./pipe/docker_engine"));
        assert!(!docker_endpoint_is_local("ssh://user@host"));
        assert!(!docker_endpoint_is_local("tcp://10.0.0.1:2375"));
        assert!(!docker_endpoint_is_local(""));
    }

    #[test]
    fn podman_is_local_only_when_it_says_so() {
        assert!(podman_service_is_local(
            r#"{"host":{"serviceIsRemote":false}}"#
        ));
        assert!(!podman_service_is_local(
            r#"{"host":{"serviceIsRemote":true}}"#
        ));
        assert!(!podman_service_is_local(r#"{"host":{}}"#));
        assert!(!podman_service_is_local("not json"));
    }

    #[test]
    fn no_answer_is_never_a_safe_daemon() {
        assert_eq!(
            classify_info(Engine::Docker, "not json"),
            Err(InfoError::NotJson)
        );
        assert_eq!(classify_info(Engine::Docker, "{}"), Err(InfoError::Unknown));
        assert_eq!(
            classify_info(Engine::Podman, r#"{"host":{}}"#),
            Err(InfoError::Unknown)
        );
        assert_eq!(
            classify_info(
                Engine::Podman,
                r#"{"host":{"security":{"rootless":"yes"}}}"#
            ),
            Err(InfoError::Unknown)
        );
    }

    #[test]
    fn a_root_daemon_runs_only_with_the_release() {
        assert!(Daemon::Rootless.may_run(false));
        assert!(Daemon::DesktopVm.may_run(false));
        assert!(!Daemon::Root.may_run(false));
        assert!(Daemon::Root.may_run(true));
    }
}
