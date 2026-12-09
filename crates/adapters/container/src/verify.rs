//! What the engine reports about a created container, checked against what the argument list
//! asked for (ADR 0138, review of #1375): the hardening is read back, never assumed. A field that
//! is missing or of an unexpected type is no answer, and no answer means the container is not
//! started.

use codeskimr_application::ports::ContainerEngine;
use serde_json::Value;

use crate::args::{ContainerSpec, Network};
use crate::error::{ContainerRunError, Failure, failure_text};

use crate::consts::{
    VERIFY_BAD_BIND, VERIFY_BAD_CAPABILITIES, VERIFY_BAD_DEVICE, VERIFY_BAD_NAMESPACE,
    VERIFY_BAD_NETWORK, VERIFY_BAD_PRIVILEGE, VERIFY_BAD_ROOT, VERIFY_BAD_USER,
    VERIFY_BIND_SEPARATOR, VERIFY_BINDS, VERIFY_CAP_ADD, VERIFY_CAP_DROP, VERIFY_CAP_DROP_ALL,
    VERIFY_CONFIG, VERIFY_DEVICES, VERIFY_HOST_CONFIG, VERIFY_HOST_NAMESPACE, VERIFY_MISSING,
    VERIFY_NAMESPACE_KEYS, VERIFY_NETWORK_HOST, VERIFY_NETWORK_JOINED, VERIFY_NETWORK_MODE,
    VERIFY_NETWORK_NONE, VERIFY_NETWORK_SETTINGS, VERIFY_NETWORKS, VERIFY_NO_NEW_PRIVILEGES,
    VERIFY_NOT_JSON, VERIFY_PODMAN_DEFAULT_CAPS, VERIFY_PRIVILEGED, VERIFY_READONLY_ROOT,
    VERIFY_SECURITY_OPT, VERIFY_UNCONFINED, VERIFY_USER,
};

/// What the argument list asked for and the engine has to confirm.
#[derive(Debug, Clone, Copy)]
pub struct Expected<'a> {
    /// The one network the container is in, by name; `None` means no network at all.
    pub network: Option<&'a str>,
    /// The one named volume that may be mounted, if any.
    pub volume: Option<&'a str>,
    /// The user as `uid:gid`.
    pub user: &'a str,
}

/// The first thing that the engine reports differently from what was asked for.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
#[error("{0}")]
pub struct Mismatch(pub &'static str);

/// Checks the JSON of `inspect` of a created container.
///
/// # Errors
/// [`Mismatch`] naming the first setting that is not as asked, or that the answer does not tell.
pub fn check_container(json: &str, expected: &Expected<'_>) -> Result<(), Mismatch> {
    let parsed: Value = serde_json::from_str(json).map_err(|_| Mismatch(VERIFY_NOT_JSON))?;
    // Docker prints one object, Podman a list with one object.
    let all = match parsed.as_array() {
        Some(list) => list.first().ok_or(Mismatch(VERIFY_MISSING))?,
        None => &parsed,
    };
    let host = all
        .get(VERIFY_HOST_CONFIG)
        .ok_or(Mismatch(VERIFY_MISSING))?;
    let config = all.get(VERIFY_CONFIG).ok_or(Mismatch(VERIFY_MISSING))?;
    check_flags(host)?;
    check_capabilities(host)?;
    check_user(config, expected.user)?;
    check_network(host, all, expected.network)?;
    check_mounts(host, expected.volume)?;
    check_namespaces(host)
}

fn strings(value: Option<&Value>) -> Result<Vec<&str>, Mismatch> {
    match value {
        None | Some(Value::Null) => Ok(Vec::new()),
        Some(Value::Array(list)) => list
            .iter()
            .map(|item| item.as_str().ok_or(Mismatch(VERIFY_MISSING)))
            .collect(),
        Some(_) => Err(Mismatch(VERIFY_MISSING)),
    }
}

fn check_flags(host: &Value) -> Result<(), Mismatch> {
    let read_only = host.get(VERIFY_READONLY_ROOT).and_then(Value::as_bool);
    if read_only != Some(true) {
        return Err(Mismatch(VERIFY_BAD_ROOT));
    }
    // A missing flag is the default (not privileged); only a flag that is set is a finding.
    if host.get(VERIFY_PRIVILEGED).and_then(Value::as_bool) == Some(true) {
        return Err(Mismatch(VERIFY_BAD_PRIVILEGE));
    }
    let options = strings(host.get(VERIFY_SECURITY_OPT))?;
    let no_new = options
        .iter()
        .any(|option| option.starts_with(VERIFY_NO_NEW_PRIVILEGES));
    let unconfined = options
        .iter()
        .any(|option| option.contains(VERIFY_UNCONFINED));
    if no_new && !unconfined {
        Ok(())
    } else {
        Err(Mismatch(VERIFY_BAD_PRIVILEGE))
    }
}

fn check_capabilities(host: &Value) -> Result<(), Mismatch> {
    let dropped = strings(host.get(VERIFY_CAP_DROP))?;
    // Docker says `ALL`; Podman lists the capabilities of its default set one by one.
    let all_dropped = dropped
        .iter()
        .any(|cap| cap.eq_ignore_ascii_case(VERIFY_CAP_DROP_ALL))
        || VERIFY_PODMAN_DEFAULT_CAPS
            .iter()
            .all(|cap| dropped.iter().any(|found| found.eq_ignore_ascii_case(cap)));
    if all_dropped && strings(host.get(VERIFY_CAP_ADD))?.is_empty() {
        Ok(())
    } else {
        Err(Mismatch(VERIFY_BAD_CAPABILITIES))
    }
}

fn check_user(config: &Value, user: &str) -> Result<(), Mismatch> {
    match config.get(VERIFY_USER).and_then(Value::as_str) {
        Some(found) if found == user => Ok(()),
        _ => Err(Mismatch(VERIFY_BAD_USER)),
    }
}

fn check_network(host: &Value, all: &Value, wanted: Option<&str>) -> Result<(), Mismatch> {
    let mode = host
        .get(VERIFY_NETWORK_MODE)
        .and_then(Value::as_str)
        .ok_or(Mismatch(VERIFY_BAD_NETWORK))?;
    let ok = match wanted {
        None => mode == VERIFY_NETWORK_NONE,
        // The mode is the name of the network (Docker); where an engine says another mode for a
        // network of its own (Podman), the one network that the container is in has to be it.
        Some(name) => {
            mode != VERIFY_NETWORK_HOST
                && !mode.starts_with(VERIFY_NETWORK_JOINED)
                && (mode == name || only_network(all) == Some(name))
        }
    };
    if ok {
        Ok(())
    } else {
        Err(Mismatch(VERIFY_BAD_NETWORK))
    }
}

/// The name of the network that the container is in, if it is in exactly one.
fn only_network(all: &Value) -> Option<&str> {
    let networks = all
        .get(VERIFY_NETWORK_SETTINGS)?
        .get(VERIFY_NETWORKS)?
        .as_object()?;
    let mut names = networks.keys();
    match (names.next(), names.next()) {
        (Some(name), None) => Some(name.as_str()),
        _ => None,
    }
}

/// Only the named volume of the run may be mounted, and no device is passed in.
fn check_mounts(host: &Value, volume: Option<&str>) -> Result<(), Mismatch> {
    let no_device = match host.get(VERIFY_DEVICES) {
        None | Some(Value::Null) => true,
        Some(Value::Array(list)) => list.is_empty(),
        Some(_) => false,
    };
    if !no_device {
        return Err(Mismatch(VERIFY_BAD_DEVICE));
    }
    let binds = strings(host.get(VERIFY_BINDS))?;
    let only_the_volume = binds.iter().all(|bind| {
        let source = bind.split(VERIFY_BIND_SEPARATOR).next();
        volume.is_some() && source == volume
    });
    if only_the_volume {
        Ok(())
    } else {
        Err(Mismatch(VERIFY_BAD_BIND))
    }
}

/// No namespace of the host: process, IPC, user and UTS stay private (the cgroup namespace is left to the daemon default).
fn check_namespaces(host: &Value) -> Result<(), Mismatch> {
    for key in VERIFY_NAMESPACE_KEYS {
        let shared = host.get(*key).and_then(Value::as_str).is_some_and(|mode| {
            mode.starts_with(VERIFY_HOST_NAMESPACE) || mode.starts_with(VERIFY_NETWORK_JOINED)
        });
        if shared {
            return Err(Mismatch(VERIFY_BAD_NAMESPACE));
        }
    }
    Ok(())
}

/// Reads the created container `spec.name` back and checks that the engine made it as the
/// argument list asked (user, read-only root, capabilities, network, mounts). Nothing starts on a
/// difference.
///
/// # Errors
/// [`ContainerRunError`] if the engine does not answer or the container is not as asked.
pub(crate) fn confirm(
    engine: &dyn ContainerEngine,
    spec: &ContainerSpec,
) -> Result<(), ContainerRunError> {
    let json = engine
        .inspect(&spec.name)
        .map_err(|failure| ContainerRunError::Failed(Failure::Engine(failure_text(&failure))))?;
    let expected = Expected {
        network: match &spec.network {
            Network::None => None,
            Network::Internal(name) => Some(name.as_str()),
        },
        volume: spec.volume.as_ref().map(|(name, _)| name.as_str()),
        user: &spec.user,
    };
    check_container(&json, &expected)
        .map_err(|mismatch| ContainerRunError::Failed(Failure::Engine(mismatch.to_string())))
}

#[cfg(test)]
mod tests {
    use super::*;

    const GOOD: &str = r#"[{"Config":{"User":"10001:10001"},"HostConfig":{
        "ReadonlyRootfs":true,"Privileged":false,"CapDrop":["ALL"],"CapAdd":null,
        "SecurityOpt":["no-new-privileges"],"NetworkMode":"codeskimr-r-net",
        "Binds":["codeskimr-r-work:/work:rw"],"Devices":[],"PidMode":"","IpcMode":"private",
        "UsernsMode":"","UTSMode":""}}]"#;

    fn expected(none: bool) -> Expected<'static> {
        Expected {
            network: if none { None } else { Some("codeskimr-r-net") },
            volume: Some("codeskimr-r-work"),
            user: "10001:10001",
        }
    }

    fn changed(from: &str, to: &str) -> String {
        assert!(GOOD.contains(from), "{from}");
        GOOD.replacen(from, to, 1)
    }

    #[test]
    fn a_container_as_asked_passes() {
        assert_eq!(check_container(GOOD, &expected(false)), Ok(()));
        let none = changed("codeskimr-r-net", "none");
        assert_eq!(check_container(&none, &expected(true)), Ok(()));
    }

    fn assert_found(from: &str, to: &str, finding: &'static str) {
        let json = changed(from, to);
        assert_eq!(
            check_container(&json, &expected(false)),
            Err(Mismatch(finding)),
            "{to}"
        );
    }

    #[test]
    fn a_weaker_root_privilege_or_user_is_found() {
        assert_found(
            "\"ReadonlyRootfs\":true",
            "\"ReadonlyRootfs\":false",
            VERIFY_BAD_ROOT,
        );
        assert_found(
            "\"Privileged\":false",
            "\"Privileged\":true",
            VERIFY_BAD_PRIVILEGE,
        );
        assert_found("[\"no-new-privileges\"]", "[]", VERIFY_BAD_PRIVILEGE);
        assert_found(
            "\"CapDrop\":[\"ALL\"]",
            "\"CapDrop\":[]",
            VERIFY_BAD_CAPABILITIES,
        );
        assert_found(
            "\"CapAdd\":null",
            "\"CapAdd\":[\"NET_ADMIN\"]",
            VERIFY_BAD_CAPABILITIES,
        );
        assert_found("10001:10001", "0:0", VERIFY_BAD_USER);
    }

    #[test]
    fn a_network_mount_device_or_namespace_of_the_host_is_found() {
        assert_found("codeskimr-r-net", "host", VERIFY_BAD_NETWORK);
        assert_found("codeskimr-r-net", "container:abc", VERIFY_BAD_NETWORK);
        assert_found("codeskimr-r-work:/work:rw", "/etc:/work", VERIFY_BAD_BIND);
        assert_found("\"Devices\":[]", "\"Devices\":[{}]", VERIFY_BAD_DEVICE);
        assert_found(
            "\"PidMode\":\"\"",
            "\"PidMode\":\"host\"",
            VERIFY_BAD_NAMESPACE,
        );
    }

    #[test]
    fn another_network_than_the_one_asked_for_is_found() {
        assert_found("codeskimr-r-net\"", "bridge\"", VERIFY_BAD_NETWORK);
        // A mode that is not the name passes only when the one network of the container is it.
        let podman = changed(
            "\"NetworkMode\":\"codeskimr-r-net\"",
            "\"NetworkMode\":\"bridge\"",
        );
        assert_eq!(
            check_container(&podman, &expected(false)),
            Err(Mismatch(VERIFY_BAD_NETWORK))
        );
    }

    #[test]
    fn a_mode_that_is_not_the_name_passes_when_the_one_network_is_the_run_network() {
        let json = changed(
            "\"NetworkMode\":\"codeskimr-r-net\"",
            "\"NetworkMode\":\"bridge\"",
        )
        .replacen(
            "}}]",
            "},\"NetworkSettings\":{\"Networks\":{\"codeskimr-r-net\":{}}}}]",
            1,
        );
        assert_eq!(check_container(&json, &expected(false)), Ok(()));
        let two = json.replace(
            "{\"codeskimr-r-net\":{}}",
            "{\"codeskimr-r-net\":{},\"podman\":{}}",
        );
        assert_eq!(
            check_container(&two, &expected(false)),
            Err(Mismatch(VERIFY_BAD_NETWORK))
        );
    }

    #[test]
    fn podman_lists_the_capabilities_it_dropped_one_by_one() {
        let listed = VERIFY_PODMAN_DEFAULT_CAPS
            .iter()
            .map(|cap| format!("\"{cap}\""))
            .collect::<Vec<_>>()
            .join(",");
        let json = changed("\"CapDrop\":[\"ALL\"]", &format!("\"CapDrop\":[{listed}]"));
        assert_eq!(check_container(&json, &expected(false)), Ok(()));
        // One of them missing is a container that keeps a capability.
        let short = json.replace("\"CAP_KILL\",", "");
        assert_eq!(
            check_container(&short, &expected(false)),
            Err(Mismatch(VERIFY_BAD_CAPABILITIES))
        );
    }

    #[test]
    fn a_network_that_was_asked_to_be_none_must_be_none() {
        assert_eq!(
            check_container(GOOD, &expected(true)),
            Err(Mismatch(VERIFY_BAD_NETWORK))
        );
    }

    #[test]
    fn no_answer_is_never_a_confirmation() {
        assert_eq!(
            check_container("not json", &expected(false)),
            Err(Mismatch(VERIFY_NOT_JSON))
        );
        assert_eq!(
            check_container("{}", &expected(false)),
            Err(Mismatch(VERIFY_MISSING))
        );
        let no_flag = changed("\"ReadonlyRootfs\":true,", "");
        assert_eq!(
            check_container(&no_flag, &expected(false)),
            Err(Mismatch(VERIFY_BAD_ROOT))
        );
    }

    #[test]
    fn a_mount_without_a_volume_of_the_run_is_found() {
        let without = Expected {
            volume: None,
            ..expected(false)
        };
        assert_eq!(
            check_container(GOOD, &without),
            Err(Mismatch(VERIFY_BAD_BIND))
        );
    }
}
