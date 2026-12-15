//! The fixed argument list of a container (ADR 0138, point 3).
//!
//! The list is built from a few typed fields, never from free text, so a run cannot name an
//! engine socket, a privileged container, the network of the host, a published port or a mount of
//! the host. The files of the project get into the container by copy (`create`, `cp`, `start`),
//! so the argument list holds no mount at all.

use crate::consts::{
    ARGS_ERROR_BAD_ENVIRONMENT, ARGS_ERROR_BAD_LIMIT, ARGS_ERROR_BAD_NAME, ARGS_ERROR_BAD_PATH,
    ARGS_ERROR_BAD_VALUE, CPUS_OPTION, CREATE_COMMAND, DNS_OPTION, ENGINE_SOCKET_PARTS, ENV_OPTION,
    ENV_SEPARATOR, FORBIDDEN_VALUE_CHARS, HARDENING_ARGS, IP_OPTION, LABEL_OPTION, MEGABYTE_SUFFIX,
    MEMORY_OPTION, MEMORY_SWAP_OPTION, NAME_MAX_CHARS, NAME_OPTION, NAME_PUNCTUATION,
    NETWORK_NAME_PREFIX, NETWORK_NONE, NETWORK_OPTION, OPTION_END, PATH_FORBIDDEN_CHARS, PATH_ROOT,
    PIDS_OPTION, RESERVED_NETWORKS, RUN_ID_MAX_CHARS, RUN_LABEL_KEY, SECRET_NAME_PARTS,
    TMPFS_OPTION, TMPFS_OPTIONS, UNDERSCORE, USER_OPTION, USER_SEPARATOR, VOLUME_OPTION,
    VOLUME_SEPARATOR, WORKDIR_OPTION, ZERO_DIGIT,
};
use crate::image::ImageRef;
use codeskimr_shared::APPLICATION_ENV_PREFIX;

/// Why a container specification is refused. The container is not created in any of these cases.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum ArgsError {
    /// A name (container, run, network) is empty, too long or holds a character that is not
    /// allowed, or it names a network that must never be used.
    #[error("{}", ARGS_ERROR_BAD_NAME)]
    BadName,
    /// The name of an environment variable is not allowed or says it holds a secret.
    #[error("{}", ARGS_ERROR_BAD_ENVIRONMENT)]
    BadEnvironment,
    /// A path is not absolute or holds a character that splits an option.
    #[error("{}", ARGS_ERROR_BAD_PATH)]
    BadPath,
    /// A limit is zero, or the user is not `uid:gid` in numbers.
    #[error("{}", ARGS_ERROR_BAD_LIMIT)]
    BadLimit,
    /// A value holds a line break, a NUL character or the name of an engine socket.
    #[error("{}", ARGS_ERROR_BAD_VALUE)]
    BadValue,
}

/// The network of the container.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Network {
    /// No network at all.
    None,
    /// An internal network that `CodeSkimr` created for the run (never the network of the host).
    Internal(String),
}

/// What a container is created from. Every field is checked by [`create_args`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ContainerSpec {
    /// The id of the run; it is the value of the label that the clean-up looks for.
    pub run_id: String,
    /// The name of the container.
    pub name: String,
    /// The image, named by its digest.
    pub image: ImageRef,
    /// The network.
    pub network: Network,
    /// Most memory in megabytes (swap is switched off with the same value).
    pub memory_mb: u32,
    /// Most processors, as a whole number.
    pub cpus: u32,
    /// Most processes.
    pub pids: u32,
    /// A fixed address in the internal network (the proxy has one, so it can listen on it).
    pub ip: Option<std::net::Ipv4Addr>,
    /// The DNS server of the container; the indexer gets an address without a route.
    pub dns: Option<std::net::Ipv4Addr>,
    /// The user and group as `uid:gid`, not root.
    pub user: String,
    /// The working folder in the container, an absolute path.
    pub workdir: String,
    /// Environment variables, from the allow list of the language pack.
    pub env: Vec<(String, String)>,
    /// Folders that are a writable memory file system (the root is read only).
    pub tmpfs: Vec<String>,
    /// A named volume of the run and the folder it is mounted on (the work folder: the project
    /// copy and the index), as (name, path). The name starts with `codeskimr-`.
    pub volume: Option<(String, String)>,
    /// The program and its arguments.
    pub command: Vec<String>,
}

/// The arguments of `create` for `spec`, in this order: the command, the fixed hardening, the
/// identity, the limits, the environment, the image and the command of the container.
///
/// # Errors
/// [`ArgsError`] when a field of `spec` is not allowed.
pub fn create_args(spec: &ContainerSpec) -> Result<Vec<String>, ArgsError> {
    validate(spec)?;
    let mut args = vec![CREATE_COMMAND.to_owned()];
    args.extend(HARDENING_ARGS.iter().map(|arg| (*arg).to_owned()));
    args.extend(identity_args(spec));
    args.extend(limit_args(spec));
    args.extend(environment_args(spec));
    args.extend(volume_args(spec));
    args.push(OPTION_END.to_owned());
    args.push(spec.image.as_str().to_owned());
    args.extend(spec.command.iter().cloned());
    Ok(args)
}

fn identity_args(spec: &ContainerSpec) -> Vec<String> {
    let network = match &spec.network {
        Network::None => NETWORK_NONE,
        Network::Internal(name) => name,
    };
    let mut args = vec![
        format!("{NAME_OPTION}{}", spec.name),
        format!(
            "{LABEL_OPTION}{RUN_LABEL_KEY}{ENV_SEPARATOR}{}",
            spec.run_id
        ),
        format!("{NETWORK_OPTION}{network}"),
        format!("{USER_OPTION}{}", spec.user),
    ];
    args.extend(spec.ip.map(|ip| format!("{IP_OPTION}{ip}")));
    args.extend(spec.dns.map(|dns| format!("{DNS_OPTION}{dns}")));
    args
}

fn volume_args(spec: &ContainerSpec) -> Option<String> {
    spec.volume
        .as_ref()
        .map(|(name, path)| format!("{VOLUME_OPTION}{name}{VOLUME_SEPARATOR}{path}"))
}

fn limit_args(spec: &ContainerSpec) -> Vec<String> {
    let memory = format!("{}{MEGABYTE_SUFFIX}", spec.memory_mb);
    vec![
        format!("{MEMORY_OPTION}{memory}"),
        format!("{MEMORY_SWAP_OPTION}{memory}"),
        format!("{CPUS_OPTION}{}", spec.cpus),
        format!("{PIDS_OPTION}{}", spec.pids),
    ]
}

fn environment_args(spec: &ContainerSpec) -> Vec<String> {
    let mut args = vec![format!("{WORKDIR_OPTION}{}", spec.workdir)];
    args.extend(
        spec.tmpfs
            .iter()
            .map(|path| format!("{TMPFS_OPTION}{path}{TMPFS_OPTIONS}")),
    );
    args.extend(
        spec.env
            .iter()
            .map(|(name, value)| format!("{ENV_OPTION}{name}{ENV_SEPARATOR}{value}")),
    );
    args
}

fn validate(spec: &ContainerSpec) -> Result<(), ArgsError> {
    valid_identifier(&spec.name, NAME_MAX_CHARS)?;
    valid_identifier(&spec.run_id, RUN_ID_MAX_CHARS)?;
    if let Network::Internal(name) = &spec.network {
        valid_identifier(name, NAME_MAX_CHARS)?;
        let reserved = RESERVED_NETWORKS.contains(&name.to_ascii_lowercase().as_str());
        if reserved || !name.starts_with(NETWORK_NAME_PREFIX) {
            return Err(ArgsError::BadName);
        }
    }
    if let Some((name, path)) = &spec.volume {
        valid_identifier(name, NAME_MAX_CHARS)?;
        if !name.starts_with(NETWORK_NAME_PREFIX) {
            return Err(ArgsError::BadName);
        }
        valid_path(path)?;
    }
    if matches!(spec.network, Network::None) && (spec.ip.is_some() || spec.dns.is_some()) {
        return Err(ArgsError::BadName);
    }
    valid_limits(spec)?;
    valid_path(&spec.workdir)?;
    spec.tmpfs.iter().try_for_each(|path| valid_path(path))?;
    spec.env
        .iter()
        .try_for_each(|(name, value)| valid_variable(name, value))?;
    spec.command.iter().try_for_each(|arg| valid_value(arg))
}

fn valid_identifier(text: &str, longest: usize) -> Result<(), ArgsError> {
    let starts_well = text
        .chars()
        .next()
        .is_some_and(|c| c.is_ascii_alphanumeric());
    let all_ok = text
        .chars()
        .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || NAME_PUNCTUATION.contains(c));
    if starts_well && all_ok && text.len() <= longest {
        Ok(())
    } else {
        Err(ArgsError::BadName)
    }
}

fn valid_limits(spec: &ContainerSpec) -> Result<(), ArgsError> {
    let not_root = spec
        .user
        .split_once(USER_SEPARATOR)
        .is_some_and(|(uid, gid)| non_zero_id(uid) && non_zero_id(gid));
    if not_root && spec.memory_mb > 0 && spec.cpus > 0 && spec.pids > 0 {
        Ok(())
    } else {
        Err(ArgsError::BadLimit)
    }
}

/// A user or group id: only digits, and as a number never zero.
fn non_zero_id(text: &str) -> bool {
    !text.is_empty()
        && text.bytes().all(|b| b.is_ascii_digit())
        && text.bytes().any(|b| b != ZERO_DIGIT)
}

fn valid_path(path: &str) -> Result<(), ArgsError> {
    let clean = path.starts_with(PATH_ROOT)
        && !path.contains(PATH_FORBIDDEN_CHARS)
        && !path.chars().any(char::is_control);
    if clean {
        valid_value(path)
    } else {
        Err(ArgsError::BadPath)
    }
}

fn valid_variable(name: &str, value: &str) -> Result<(), ArgsError> {
    let upper = name.to_ascii_uppercase();
    let shaped = name
        .chars()
        .next()
        .is_some_and(|c| c.is_ascii_alphabetic() || c == UNDERSCORE)
        && name
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || c == UNDERSCORE);
    let secret = SECRET_NAME_PARTS.iter().any(|part| upper.contains(part))
        || upper.starts_with(APPLICATION_ENV_PREFIX);
    if shaped && !secret {
        valid_value(value)
    } else {
        Err(ArgsError::BadEnvironment)
    }
}

fn valid_value(value: &str) -> Result<(), ArgsError> {
    let lower = value.to_ascii_lowercase();
    let breaks = value.chars().any(|c| FORBIDDEN_VALUE_CHARS.contains(&c));
    if breaks || ENGINE_SOCKET_PARTS.iter().any(|part| lower.contains(part)) {
        Err(ArgsError::BadValue)
    } else {
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const HEX: &str = "ad989c1152c1e7ff0d307f1bbed4ecda03604ca3e60a044297eac10a66c1c51b";

    fn spec() -> ContainerSpec {
        ContainerSpec {
            run_id: "r42".to_owned(),
            name: "codeskimr-r42-indexer".to_owned(),
            image: ImageRef::parse(&format!("ghcr.io/scip-code/scip-java@sha256:{HEX}")).unwrap(),
            network: Network::Internal("codeskimr-r42-net".to_owned()),
            memory_mb: 4096,
            cpus: 4,
            pids: 2048,
            ip: None,
            dns: None,
            user: "10001:10001".to_owned(),
            workdir: "/sources".to_owned(),
            env: vec![("JVM_VERSION".to_owned(), "17".to_owned())],
            tmpfs: vec!["/tmp".to_owned()],
            volume: Some(("codeskimr-r42-work".to_owned(), "/work".to_owned())),
            command: vec!["scip-java".to_owned(), "index".to_owned()],
        }
    }

    #[test]
    fn an_address_and_a_dns_server_need_an_internal_network_and_come_as_options() {
        let mut inner = spec();
        inner.ip = Some("10.200.1.2".parse().unwrap());
        inner.dns = Some("192.0.2.1".parse().unwrap());
        let args = create_args(&inner).unwrap();
        assert!(args.contains(&"--ip=10.200.1.2".to_owned()));
        assert!(args.contains(&"--dns=192.0.2.1".to_owned()));
        inner.network = Network::None;
        assert_eq!(create_args(&inner), Err(ArgsError::BadName));
    }

    #[test]
    fn the_hardening_comes_first_and_the_image_precedes_the_command() {
        let args = create_args(&spec()).unwrap();
        assert_eq!(args[0], "create");
        for fixed in HARDENING_ARGS {
            assert!(args.iter().any(|arg| arg == fixed), "{fixed}");
        }
        assert!(args.contains(&"--pull=never".to_owned()));
        assert!(args.contains(&"--label=codeskimr.run=r42".to_owned()));
        assert!(args.contains(&"--memory=4096m".to_owned()));
        assert!(args.contains(&"--memory-swap=4096m".to_owned()));
        let image = args
            .iter()
            .position(|arg| arg.contains("@sha256:"))
            .unwrap();
        assert_eq!(&args[image + 1..], ["scip-java", "index"]);
        // The options end before the image, so a name can never be read as an option.
        assert_eq!(args[image - 1], "--");
    }

    /// The options that must never stand before the image: each hands something of the host over.
    const BANNED_OPTIONS: [&str; 18] = [
        "--privileged",
        "--net",
        "--pid",
        "--ipc",
        "--uts",
        "--userns",
        "--cap-add",
        "--publish",
        "-p",
        "--publish-all",
        "-P",
        "-v",
        "--volumes-from",
        "--mount",
        "--device",
        "--add-host",
        "--cgroupns",
        "--security-opt-unconfined",
    ];

    #[test]
    fn nothing_that_hands_over_the_host_is_ever_in_the_list() {
        let args = create_args(&spec()).unwrap();
        let image = args
            .iter()
            .position(|arg| arg.contains("@sha256:"))
            .unwrap();
        for arg in &args[..image] {
            let option = arg.split('=').next().unwrap();
            assert!(!BANNED_OPTIONS.contains(&option), "{arg}");
            if option == "--volume" {
                assert!(arg.starts_with("--volume=codeskimr-"), "{arg}");
            }
            if option == "--security-opt" {
                assert_eq!(arg, "--security-opt=no-new-privileges");
            }
        }
        let text = args.join("\n");
        for banned in [".sock", "unconfined", "apparmor", "network=host"] {
            assert!(!text.contains(banned), "{banned}");
        }
    }

    #[test]
    fn a_network_that_shares_the_host_is_refused() {
        for name in [
            "host",
            "Host",
            "bridge",
            "container",
            "pasta",
            "private",
            "ns",
            "podman",
            "other-net",
        ] {
            let mut spec = spec();
            spec.network = Network::Internal(name.to_owned());
            assert_eq!(create_args(&spec), Err(ArgsError::BadName), "{name}");
        }
        let mut none = spec();
        none.network = Network::None;
        assert!(
            create_args(&none)
                .unwrap()
                .contains(&"--network=none".to_owned())
        );
    }

    #[test]
    fn the_volume_is_named_and_mounted_by_a_fixed_form() {
        let args = create_args(&spec()).unwrap();
        assert!(args.contains(&"--volume=codeskimr-r42-work:/work".to_owned()));
        for (name, path) in [
            ("host", "/work"),
            ("codeskimr-x", "work"),
            ("codeskimr-x", "/a:b"),
            ("codeskimr-x", "/a,b"),
        ] {
            let mut bad = spec();
            bad.volume = Some((name.to_owned(), path.to_owned()));
            assert!(create_args(&bad).is_err(), "{name} {path}");
        }
    }

    #[test]
    fn names_that_could_be_an_option_or_a_path_are_refused() {
        for name in ["", "-x", "a b", "a/b", "A", "a=b", "a,b"] {
            let mut spec = spec();
            spec.name = name.to_owned();
            assert_eq!(create_args(&spec), Err(ArgsError::BadName), "{name}");
        }
    }

    #[test]
    fn root_and_zero_limits_are_refused() {
        for user in [
            "0:0",
            "00:0",
            "0:1000",
            "1000:0",
            "00:5",
            "5:00",
            "root",
            "1000",
            "1000:",
            ":1000",
            "1000:1000:1",
        ] {
            let mut spec = spec();
            spec.user = user.to_owned();
            assert_eq!(create_args(&spec), Err(ArgsError::BadLimit), "{user}");
        }
        let mut no_memory = spec();
        no_memory.memory_mb = 0;
        let mut no_cpus = spec();
        no_cpus.cpus = 0;
        let mut no_pids = spec();
        no_pids.pids = 0;
        for spec in [no_memory, no_cpus, no_pids] {
            assert_eq!(create_args(&spec), Err(ArgsError::BadLimit));
        }
    }

    #[test]
    fn a_secret_variable_or_an_engine_socket_is_refused() {
        for name in [
            "GITHUB_TOKEN",
            "my_password",
            "AwsSecret",
            "CODESKIMR_X",
            "1X",
            "A-B",
            "",
        ] {
            let mut spec = spec();
            spec.env.push((name.to_owned(), "x".to_owned()));
            assert_eq!(create_args(&spec), Err(ArgsError::BadEnvironment), "{name}");
        }
        let mut spec = spec();
        spec.command.push("/var/run/docker.sock".to_owned());
        assert_eq!(create_args(&spec), Err(ArgsError::BadValue));
        let mut spec = self::spec();
        spec.env.push(("X".to_owned(), "a\nb".to_owned()));
        assert_eq!(create_args(&spec), Err(ArgsError::BadValue));
    }

    #[test]
    fn paths_must_be_absolute_and_not_split_an_option() {
        for path in ["sources", "/a:b", "/a,b", "/a=b", ""] {
            let mut spec = spec();
            spec.workdir = path.to_owned();
            assert_eq!(create_args(&spec), Err(ArgsError::BadPath), "{path}");
        }
    }
}
