//! What the engine reports about a created container, checked against what the argument list
//! asked for (ADR 0138, review of #1375): the hardening is read back, never assumed. A field that
//! is missing or of an unexpected type is no answer, and no answer means the container is not
//! started.

use codeskimr_application::ports::ContainerEngine;
use serde_json::Value;

use crate::args::{ContainerSpec, Network};
use crate::error::{ContainerRunError, Failure, failure_text};

use crate::consts::{
    VERIFY_ALLOWED_SECURITY_OPTIONS, VERIFY_BAD_BIND, VERIFY_BAD_CAPABILITIES, VERIFY_BAD_DEVICE,
    VERIFY_BAD_DNS, VERIFY_BAD_LIMIT, VERIFY_BAD_NAMESPACE, VERIFY_BAD_NETWORK,
    VERIFY_BAD_PRIVILEGE, VERIFY_BAD_ROOT, VERIFY_BAD_TMPFS, VERIFY_BAD_USER,
    VERIFY_BIND_SEPARATOR, VERIFY_BINDS, VERIFY_BYTES_PER_MEGABYTE, VERIFY_CAP_ADD,
    VERIFY_CAP_DROP, VERIFY_CAP_DROP_ALL, VERIFY_CONFIG, VERIFY_DEVICES, VERIFY_DNS,
    VERIFY_HOST_CONFIG, VERIFY_HOST_NAMESPACE, VERIFY_MEMORY, VERIFY_MEMORY_SWAP, VERIFY_MISSING,
    VERIFY_NAMESPACE_KEYS, VERIFY_NANO_CPUS, VERIFY_NANO_PER_CPU, VERIFY_NETWORK_HOST,
    VERIFY_NETWORK_JOINED, VERIFY_NETWORK_MODE, VERIFY_NETWORK_NONE, VERIFY_NETWORK_SETTINGS,
    VERIFY_NETWORKS, VERIFY_NO_NEW_PRIVILEGES, VERIFY_NOT_JSON, VERIFY_OPTION_SEPARATOR,
    VERIFY_PIDS_LIMIT, VERIFY_PODMAN_DEFAULT_CAPS, VERIFY_PRIVILEGED, VERIFY_READONLY_ROOT,
    VERIFY_SECURITY_OPT, VERIFY_TMPFS, VERIFY_UNCONFINED, VERIFY_USER,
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
    /// The limits that were asked for: memory (also the swap) in megabytes, CPUs, processes.
    pub limits: (u32, u32, u32),
    /// The name server that was asked for, if any.
    pub dns: Option<std::net::Ipv4Addr>,
    /// The folders that were asked to be memory file systems.
    pub tmpfs: &'a [String],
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
    check_limits(host, expected.limits)?;
    check_tmpfs_and_dns(host, expected)?;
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
    // Every entry that is not known to add confinement is refused: `unconfined` anywhere in it,
    // and `label=disable` or `apparmor=...` style entries that switch a protection off (#1547).
    let only_known = options.iter().all(|option| {
        let name = option
            .split(VERIFY_OPTION_SEPARATOR)
            .next()
            .unwrap_or(option);
        VERIFY_ALLOWED_SECURITY_OPTIONS.contains(&name) && !option.contains(VERIFY_UNCONFINED)
    });
    if no_new && only_known {
        Ok(())
    } else {
        Err(Mismatch(VERIFY_BAD_PRIVILEGE))
    }
}

/// Memory, swap, CPUs and processes are the limits that were asked for. They keep a run from
/// using up the machine; no answer is no confirmation.
fn check_limits(host: &Value, (memory_mb, cpus, pids): (u32, u32, u32)) -> Result<(), Mismatch> {
    let number = |key: &str| host.get(key).and_then(Value::as_i64);
    let bytes =
        i64::from(memory_mb).checked_mul(i64::try_from(VERIFY_BYTES_PER_MEGABYTE).unwrap_or(0));
    let nano = i64::from(cpus).checked_mul(i64::try_from(VERIFY_NANO_PER_CPU).unwrap_or(0));
    let right = bytes.is_some()
        && number(VERIFY_MEMORY) == bytes
        && number(VERIFY_MEMORY_SWAP) == bytes
        && number(VERIFY_NANO_CPUS) == nano
        && number(VERIFY_PIDS_LIMIT) == Some(i64::from(pids));
    if right {
        Ok(())
    } else {
        Err(Mismatch(VERIFY_BAD_LIMIT))
    }
}

/// The memory file systems and the name server, where the engine says them: an engine that
/// leaves a field out is no finding (a missing memory file system only leaves a folder read
/// only), but a value that differs from the one asked for is.
fn check_tmpfs_and_dns(host: &Value, expected: &Expected<'_>) -> Result<(), Mismatch> {
    if let Some(Value::Object(found)) = host.get(VERIFY_TMPFS) {
        let same = found.len() == expected.tmpfs.len()
            && expected.tmpfs.iter().all(|path| found.contains_key(path));
        if !same {
            return Err(Mismatch(VERIFY_BAD_TMPFS));
        }
    }
    let servers = strings(host.get(VERIFY_DNS))?;
    let wanted = expected.dns.map(|ip| ip.to_string());
    let same = match (&wanted, servers.as_slice()) {
        (_, []) => true,
        (Some(ip), [one]) => one == ip,
        _ => false,
    };
    if same {
        Ok(())
    } else {
        Err(Mismatch(VERIFY_BAD_DNS))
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

/// Reads the created container `id` back and checks that the engine made it as the
/// argument list asked (user, read-only root, capabilities, network, mounts). Nothing starts on a
/// difference.
///
/// # Errors
/// [`ContainerRunError`] if the engine does not answer or the container is not as asked.
pub(crate) fn confirm(
    engine: &dyn ContainerEngine,
    spec: &ContainerSpec,
    id: &str,
) -> Result<(), ContainerRunError> {
    // By the id that `create` printed, not by the name (issue #1547).
    let json = engine
        .inspect(id)
        .map_err(|failure| ContainerRunError::Failed(Failure::Engine(failure_text(&failure))))?;
    let expected = Expected {
        network: match &spec.network {
            Network::None => None,
            Network::Internal(name) => Some(name.as_str()),
        },
        volume: spec.volume.as_ref().map(|(name, _)| name.as_str()),
        user: &spec.user,
        limits: (spec.memory_mb, spec.cpus, spec.pids),
        dns: spec.dns,
        tmpfs: &spec.tmpfs,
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
        "UsernsMode":"","UTSMode":"","Memory":4294967296,"MemorySwap":4294967296,
        "NanoCpus":4000000000,"PidsLimit":2048,"Tmpfs":{"/tmp":"rw,noexec"},
        "Dns":["192.0.2.1"]}}]"#;

    static TMPFS: std::sync::LazyLock<Vec<String>> =
        std::sync::LazyLock::new(|| vec!["/tmp".to_owned()]);

    fn expected(none: bool) -> Expected<'static> {
        Expected {
            network: if none { None } else { Some("codeskimr-r-net") },
            volume: Some("codeskimr-r-work"),
            user: "10001:10001",
            limits: (4096, 4, 2048),
            dns: Some(std::net::Ipv4Addr::new(192, 0, 2, 1)),
            tmpfs: TMPFS.as_slice(),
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

    #[test]
    fn other_limits_are_found() {
        assert_found("\"Memory\":4294967296", "\"Memory\":0", VERIFY_BAD_LIMIT);
        assert_found(
            "\"MemorySwap\":4294967296",
            "\"MemorySwap\":-1",
            VERIFY_BAD_LIMIT,
        );
        assert_found(
            "\"NanoCpus\":4000000000",
            "\"NanoCpus\":0",
            VERIFY_BAD_LIMIT,
        );
        assert_found("\"PidsLimit\":2048", "\"PidsLimit\":-1", VERIFY_BAD_LIMIT);
        let none = changed("\"PidsLimit\":2048,", "");
        assert_eq!(
            check_container(&none, &expected(false)),
            Err(Mismatch(VERIFY_BAD_LIMIT))
        );
    }

    #[test]
    fn another_memory_file_system_or_name_server_is_found() {
        assert_found(
            "\"/tmp\":\"rw,noexec\"",
            "\"/etc\":\"rw\"",
            VERIFY_BAD_TMPFS,
        );
        assert_found("\"192.0.2.1\"", "\"8.8.8.8\"", VERIFY_BAD_DNS);
        assert_found(
            "[\"192.0.2.1\"]",
            "[\"192.0.2.1\",\"8.8.8.8\"]",
            VERIFY_BAD_DNS,
        );
    }

    #[test]
    fn a_field_an_engine_leaves_out_is_no_finding_for_the_file_systems_and_the_name_server() {
        // Documented on purpose: a missing memory file system only leaves a folder read only, and
        // an engine that does not list its name servers has none that differs.
        let json = changed("\"Tmpfs\":{\"/tmp\":\"rw,noexec\"},", "")
            .replace(",\n        \"Dns\":[\"192.0.2.1\"]", "");
        assert_eq!(check_container(&json, &expected(false)), Ok(()));
    }

    #[test]
    fn missing_namespace_fields_are_fine_on_purpose() {
        // Podman leaves some of the namespace fields out; only a value that shares the host is
        // a finding (#1547). This test pins that, so it does not change unnoticed.
        let json = changed(
            "\"PidMode\":\"\",\"IpcMode\":\"private\",\n        \"UsernsMode\":\"\",\"UTSMode\":\"\",",
            "",
        );
        assert_eq!(check_container(&json, &expected(false)), Ok(()));
    }

    #[test]
    fn entries_of_the_security_options_that_take_confinement_away_are_found() {
        for entry in [
            "label=disable",
            "apparmor=unconfined",
            "seccomp=unconfined",
            "systempaths=unconfined",
            "label=type:spc_t",
        ] {
            let json = changed(
                "[\"no-new-privileges\"]",
                &format!("[\"no-new-privileges\",\"{entry}\"]"),
            );
            assert_eq!(
                check_container(&json, &expected(false)),
                Err(Mismatch(VERIFY_BAD_PRIVILEGE)),
                "{entry}"
            );
        }
    }
}
