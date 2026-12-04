//! Fixed values of the container building blocks.

/// The Docker program.
pub const DOCKER_PROGRAM: &str = "docker";
/// The Podman program.
pub const PODMAN_PROGRAM: &str = "podman";

/// Separates the name of an image from its digest.
pub const DIGEST_SEPARATOR: char = '@';
/// The only digest algorithm that an image may be named by.
pub const SHA256_PREFIX: &str = "sha256:";
/// Hexadecimal characters of a SHA-256 digest.
pub const DIGEST_HEX_LEN: usize = 64;
/// Characters besides lower case letters and digits that the name of an image may hold.
pub const IMAGE_NAME_PUNCTUATION: &str = "./-_";
/// A path segment that never belongs in the name of an image.
pub const PARENT_SEGMENT: &str = "..";

/// Arguments that every container gets, whatever it runs (ADR 0138, point 3). The engine pulls
/// nothing, the container owns no privilege and cannot gain one, and its root file system is
/// read only.
pub const HARDENING_ARGS: &[&str] = &[
    "--pull=never",
    "--cap-drop=all",
    "--security-opt=no-new-privileges",
    "--read-only",
];
/// The sub command that creates a container without starting it.
pub const CREATE_COMMAND: &str = "create";
/// The label that marks every object of a run, so the clean-up touches nothing else.
pub const RUN_LABEL_KEY: &str = "codeskimr.run";
/// The most characters of the id of a run in a name or label.
pub const RUN_ID_MAX_CHARS: usize = 64;
/// The network option that cuts the container off completely.
pub const NETWORK_NONE: &str = "none";
/// Options and their values, in the form `--name=value`.
pub const NAME_OPTION: &str = "--name=";
/// Option for a label.
pub const LABEL_OPTION: &str = "--label=";
/// Option for the network.
pub const NETWORK_OPTION: &str = "--network=";
/// Option for the memory limit; the value ends in `m` (megabytes).
pub const MEMORY_OPTION: &str = "--memory=";
/// Option for the memory plus swap limit: the same value, so there is no swap.
pub const MEMORY_SWAP_OPTION: &str = "--memory-swap=";
/// Unit of the memory limit.
pub const MEGABYTE_SUFFIX: &str = "m";
/// Option for the processor limit.
pub const CPUS_OPTION: &str = "--cpus=";
/// Option for the process limit.
pub const PIDS_OPTION: &str = "--pids-limit=";
/// Option for the user the container runs as.
pub const USER_OPTION: &str = "--user=";
/// Option for the working folder.
pub const WORKDIR_OPTION: &str = "--workdir=";
/// Option for an environment variable.
pub const ENV_OPTION: &str = "--env=";
/// Option for a writable memory file system (the root is read only).
pub const TMPFS_OPTION: &str = "--tmpfs=";
/// Separates a variable name from its value.
pub const ENV_SEPARATOR: char = '=';
/// What a writable memory file system gets as options: no programs, no devices, no set-uid.
pub const TMPFS_OPTIONS: &str = ":rw,noexec,nosuid,nodev";
/// Most characters of a name that is used in an argument (container, network, label value).
pub const NAME_MAX_CHARS: usize = 128;

/// A variable whose name contains one of these parts never reaches a container (the same rule
/// as for the native runner, compared without regard to case).
pub const SECRET_NAME_PARTS: &[&str] = &[
    "TOKEN",
    "SECRET",
    "PASSWORD",
    "PASSWD",
    "CREDENTIAL",
    "API_KEY",
    "APIKEY",
    "PRIVATE_KEY",
    "AUTH",
];
/// A variable that starts with this belongs to the application and never reaches a container.
pub const APPLICATION_ENV_PREFIX: &str = "CODESKIMR";

/// Port of the only connections the egress proxy makes (HTTPS).
pub const HTTPS_PORT: u16 = 443;
/// Separates host and port in the target of a `CONNECT` request.
pub const PORT_SEPARATOR: char = ':';
/// Longest host name (RFC 1035) in characters.
pub const HOST_MAX_CHARS: usize = 253;
/// Longest label of a host name in characters.
pub const HOST_LABEL_MAX_CHARS: usize = 63;
/// Separates the labels of a host name.
pub const HOST_LABEL_SEPARATOR: char = '.';
/// Characters that make a target a user info part, a path or a bracketed address.
pub const TARGET_FORBIDDEN_CHARS: &[char] = &['@', '/', '\\', '?', '#', '[', ']', '%'];

/// Bit masks and prefixes of the address ranges that the proxy never connects to.
pub mod ranges {
    /// `0.0.0.0/8`.
    pub const THIS_NETWORK_FIRST_OCTET: u8 = 0;
    /// Carrier-grade NAT `100.64.0.0/10`: first octet and the mask on the second.
    pub const CGNAT: (u8, u8, u8) = (100, 0b1100_0000, 0b0100_0000);
    /// First octet from which `240.0.0.0/4` (reserved) and broadcast begin.
    pub const RESERVED_FIRST_OCTET_FROM: u8 = 240;
    /// Documentation, benchmarking and protocol assignments: first two octets.
    pub const BENCHMARK: (u8, u8) = (198, 18);
    /// The second octet of `198.18.0.0/15` is 18 or 19.
    pub const BENCHMARK_SECOND_OCTET_LAST: u8 = 19;
    /// IPv6 unique local `fc00::/7`: mask and value of the first byte.
    pub const UNIQUE_LOCAL: (u8, u8) = (0b1111_1110, 0b1111_1100);
    /// IPv6 link-local `fe80::/10`: mask and value of the first two bytes.
    pub const LINK_LOCAL: (u16, u16) = (0xffc0, 0xfe80);
    /// NAT64 `64:ff9b::/96`: the first six 16-bit segments.
    pub const NAT64: [u16; 6] = [0x0064, 0xff9b, 0, 0, 0, 0];
    /// 6to4 `2002::/16`: the first segment.
    pub const SIX_TO_FOUR: u16 = 0x2002;
    /// Teredo `2001::/32`: the first two segments.
    pub const TEREDO: [u16; 2] = [0x2001, 0];
}

/// What `info` of Docker names for a rootless daemon in `SecurityOptions`.
pub const DOCKER_ROOTLESS_OPTION: &str = "name=rootless";
/// Separator of the parts inside one `SecurityOptions` entry.
pub const DOCKER_OPTION_SEPARATOR: char = ',';
/// What `info` of Docker says in `OperatingSystem` for Docker Desktop.
pub const DOCKER_DESKTOP_OS: &str = "Docker Desktop";
/// Key of the security options of `docker info`.
pub const DOCKER_SECURITY_KEY: &str = "SecurityOptions";
/// Key of the operating system of `docker info`.
pub const DOCKER_OS_KEY: &str = "OperatingSystem";
/// Key of the host section of `podman info`.
pub const PODMAN_HOST_KEY: &str = "host";
/// Key of the security section of `podman info`'s host.
pub const PODMAN_SECURITY_KEY: &str = "security";
/// Key of the rootless flag of `podman info`.
pub const PODMAN_ROOTLESS_KEY: &str = "rootless";
/// Key of the flag of `podman info`'s host that tells a daemon on another machine.
pub const PODMAN_REMOTE_KEY: &str = "serviceIsRemote";
/// The start of an endpoint of the daemon that is on this computer: a Unix socket or a named pipe.
pub const LOCAL_ENDPOINT_PREFIXES: &[&str] = &["unix://", "npipe://"];
/// The endpoint of the current context of Docker, which is where the engine CLI connects.
pub const DOCKER_ENDPOINT_ARGS: &[&str] = &[
    "context",
    "inspect",
    "--format",
    "{{.Endpoints.docker.Host}}",
];

/// Network names that mean sharing the network of the host or of another container, or the
/// default bridge, never an internal network of a run.
pub const RESERVED_NETWORKS: &[&str] = &[
    "host",
    "bridge",
    "default",
    "container",
    "slirp4netns",
    "pasta",
    "private",
    "ns",
];
/// Every internal network of a run is named from this prefix; any other name is refused.
pub const NETWORK_NAME_PREFIX: &str = "codeskimr-";
/// Text parts that would hand the engine itself to a container; no argument may hold one.
pub const ENGINE_SOCKET_PARTS: &[&str] = &[
    "docker.sock",
    "podman.sock",
    "containerd.sock",
    "docker_engine",
];
/// The character that makes a path absolute.
pub const PATH_ROOT: char = '/';
/// Characters that cannot be part of a path in an option value (`:` and `,` split the option).
pub const PATH_FORBIDDEN_CHARS: &[char] = &[':', ',', '='];
/// The part of an identifier name that is a valid separator besides letters and digits.
pub const NAME_PUNCTUATION: &str = "_.-";
/// Separates the user from the group in `--user`.
pub const USER_SEPARATOR: char = ':';
/// The digit that, alone in user and group, means root.
pub const ZERO_DIGIT: u8 = b'0';
/// The underscore in a variable name.
pub const UNDERSCORE: char = '_';
/// Characters that never belong in an argument value.
pub const FORBIDDEN_VALUE_CHARS: &[char] = &['\0', '\n', '\r'];
/// The prefix of a hexadecimal number in the form of an IPv4 address.
pub const HEX_PREFIX: &str = "0x";
/// The hyphen in a label of a host name.
pub const HYPHEN: char = '-';

/// Message of `args` error `BadName`.
pub const ARGS_ERROR_BAD_NAME: &str = "a name in the container specification is not allowed";
/// Message of `args` error `BadEnvironment`.
pub const ARGS_ERROR_BAD_ENVIRONMENT: &str =
    "an environment variable of the container is not allowed";
/// Message of `args` error `BadPath`.
pub const ARGS_ERROR_BAD_PATH: &str = "a path in the container specification is not allowed";
/// Message of `args` error `BadLimit`.
pub const ARGS_ERROR_BAD_LIMIT: &str = "a limit or the user of the container is not allowed";
/// Message of `args` error `BadValue`.
pub const ARGS_ERROR_BAD_VALUE: &str = "a value in the container specification is not allowed";
/// Message of `egress` error `Malformed`.
pub const EGRESS_ERROR_MALFORMED: &str = "the target is not a host and port";
/// Message of `egress` error `Port`.
pub const EGRESS_ERROR_PORT: &str = "only port 443 is allowed";
/// Message of `egress` error `IpLiteral`.
pub const EGRESS_ERROR_IP_LITERAL: &str = "the host is an IP address";
/// Message of `egress` error `BadHost`.
pub const EGRESS_ERROR_BAD_HOST: &str = "the host name is not valid";
/// Message of `egress` error `NotListed`.
pub const EGRESS_ERROR_NOT_LISTED: &str = "the host is not on the list";
/// Message of `image` error `NotPinned`.
pub const IMAGE_ERROR_NOT_PINNED: &str = "the image is not pinned by a digest";
/// Message of `image` error `BadDigest`.
pub const IMAGE_ERROR_BAD_DIGEST: &str = "the digest of the image is malformed";
/// Message of `image` error `BadName`.
pub const IMAGE_ERROR_BAD_NAME: &str = "the name of the image is malformed";
/// Message of `info` error `NotJson`.
pub const INFO_ERROR_NOT_JSON: &str = "the output of info is not JSON";
/// Message of `info` error `Unknown`.
pub const INFO_ERROR_UNKNOWN: &str = "the output of info does not tell the kind of the daemon";

/// Option that mounts a named volume.
pub const VOLUME_OPTION: &str = "--volume=";
/// Separates the volume from its folder in the container.
pub const VOLUME_SEPARATOR: char = ':';

/// The work folder of a run in the container; a named volume of the run is mounted on it.
pub const WORK_DIR: &str = "/work";
/// The copy of the project in the container.
pub const PROJECT_DIR: &str = "/work/project";
/// The file the indexer writes its index to in the container.
pub const CONTAINER_INDEX_FILE: &str = "/work/output/index.scip";
/// The name of the index file on the host.
pub const HOST_INDEX_FILE: &str = "index.scip";
/// The writable memory file system for temporary files.
pub const TEMP_DIR: &str = "/tmp";
/// The user of the indexer in the container: a fixed number, never root.
pub const CONTAINER_USER: &str = "10001:10001";
/// Processors a run may use until the configuration names a limit.
pub const CONTAINER_CPUS: u32 = 4;
/// Processes a run may start until the configuration names a limit.
pub const CONTAINER_PIDS: u32 = 2048;
/// Bytes in a megabyte.
pub const BYTES_PER_MB: u64 = 1_048_576;
/// Separates the parts of a run name.
pub const NAME_JOIN: char = '-';
/// Ending of the name of the container of a run.
pub const CONTAINER_SUFFIX: &str = "indexer";
/// Ending of the name of the volume of a run.
pub const VOLUME_SUFFIX: &str = "work";
/// Start of the name of the temporary folder of the index on the host.
pub const OUTPUT_DIR_PREFIX: &str = "codeskimr-container-";
/// Folder separator inside the container.
pub const CONTAINER_SEPARATOR: char = '/';
/// What the check says about a daemon that runs as root without the release of the owner.
pub const ROOT_DAEMON_TEXT: &str = "the daemon runs as root and is not released";
/// What a run says when the owner chose no engine for the project.
pub const NO_ENGINE_TEXT: &str = "no container engine is chosen for this project";
/// What the check says about a daemon that is not on this computer.
pub const REMOTE_DAEMON_TEXT: &str = "the daemon is not on this computer";
/// What the check says about an image that does not fit the rules.
pub const BAD_IMAGE_TEXT: &str = "the image is not pinned by a digest";

/// Log field that names the run.
pub const LOG_RUN: &str = "run";
/// Log field that carries a code.
pub const LOG_CODE: &str = "code";
/// What the log says when the clean-up of a run left something behind.
pub const LEFTOVER_CODE: &str = "container-run-leftover";

/// Folders that never get into the container: version control, tools of agents, keys.
pub const EXCLUDED_FOLDERS: &[&str] = &[
    ".git",
    ".hg",
    ".svn",
    ".claude",
    ".codeskimr",
    ".ssh",
    ".gnupg",
    ".aws",
    ".docker",
    ".kube",
    ".m2",
];
/// File names that start with one of these never get into the container (secrets).
pub const EXCLUDED_NAME_STARTS: &[&str] = &[
    ".env",
    "id_rsa",
    "id_ed25519",
    "id_ecdsa",
    ".npmrc",
    ".netrc",
    ".pypirc",
    ".git-credentials",
];
/// File names that never get into the container (secrets of build tools).
pub const EXCLUDED_NAMES: &[&str] = &["gradle.properties", "credentials.json"];
/// File names that end with one of these never get into the container (keys, certificates).
pub const EXCLUDED_NAME_ENDS: &[&str] = &[
    ".pem",
    ".key",
    ".p12",
    ".pfx",
    ".keystore",
    ".jks",
    ".tfvars",
];
/// Most bytes of the project that are copied into the container.
pub const COPY_LIMIT_BYTES: u64 = 4_294_967_296;
/// Most files of the project that are copied into the container.
pub const COPY_LIMIT_FILES: usize = 500_000;
/// Separator of the relative paths that the scan uses.
pub const RELATIVE_SEPARATOR: &str = "/";
/// Bytes of the random part of a run id (128 bit).
pub const RUN_ID_RANDOM_BYTES: usize = 16;

/// `info` with the whole answer as JSON.
pub const INFO_ARGS: &[&str] = &["info", "--format", "{{json .}}"];
/// Subcommands and options of the engine CLI.
pub const IMAGE_INSPECT_ARGS: &[&str] = &["image", "inspect", "--format", "{{.Id}}"];
/// `volume inspect`, to see whether a volume exists.
pub const VOLUME_INSPECT_ARGS: &[&str] = &["volume", "inspect", "--format", "{{.Name}}"];
/// `volume create` with the run label.
pub const VOLUME_CREATE_ARGS: &[&str] = &["volume", "create"];
/// Start the container and wait for its end.
pub const START_ARGS: &[&str] = &["start", "--attach"];
/// Kill a container.
pub const KILL_ARGS: &[&str] = &["kill"];
/// The state of a container: exit code and whether the memory limit killed it.
pub const STATE_ARGS: &[&str] = &[
    "inspect",
    "--format",
    "{{.State.ExitCode}} {{.State.OOMKilled}} {{.State.Status}}",
];
/// Containers of a run, by label, ids only.
pub const LIST_CONTAINERS_ARGS: &[&str] = &["ps", "--all", "--quiet", "--filter"];
/// Volumes of a run, by label, names only.
pub const LIST_VOLUMES_ARGS: &[&str] = &["volume", "ls", "--quiet", "--filter"];
/// Remove containers, also running ones.
pub const REMOVE_CONTAINERS_ARGS: &[&str] = &["rm", "--force", "--volumes"];
/// Remove volumes.
pub const REMOVE_VOLUMES_ARGS: &[&str] = &["volume", "rm", "--force"];
/// The copy command.
pub const COPY_COMMAND: &str = "cp";
/// Copy the contents of a folder, not the folder itself.
pub const COPY_CONTENTS_SUFFIX: &str = "/.";
/// Copy to the standard output as a tar stream.
pub const COPY_TO_STDOUT: &str = "-";
/// Separates the container from the path in `cp`.
pub const COPY_PATH_SEPARATOR: char = ':';
/// Label filter prefix.
pub const LABEL_FILTER: &str = "label=";
/// Separates label key and value.
pub const LABEL_VALUE_SEPARATOR: char = '=';
/// Prints `true` in the state output when the memory limit killed the container.
pub const OOM_TRUE: &str = "true";
/// Seconds a quick call (info, inspect, list, remove) may take.
pub const QUICK_SECONDS: u64 = 60;
/// Seconds a copy may take.
pub const COPY_SECONDS: u64 = 1800;
/// Milliseconds between two looks at a running call.
pub const POLL_MILLIS: u64 = 25;
/// Most bytes read from the output of a call that is not a copy.
pub const OUTPUT_LIMIT_BYTES: u64 = 4_194_304;
/// Most characters of an engine message that go into an error.
pub const MESSAGE_LIMIT_CHARS: usize = 160;
/// Start of the name of the folder that stages the copy in on the host.
pub const STAGING_PREFIX: &str = "codeskimr-stage-";
/// Mode bits of a staged folder (writable for every user).
pub const STAGED_DIR_MODE: u32 = 0o777;
/// Variables of the user that the engine program needs; nothing else is passed on.
pub const ENGINE_ENV_ALLOW: &[&str] = &[
    "PATH",
    "HOME",
    "USERPROFILE",
    "APPDATA",
    "LOCALAPPDATA",
    "SYSTEMROOT",
    "TEMP",
    "TMP",
    "XDG_RUNTIME_DIR",
    "XDG_CONFIG_HOME",
    "XDG_DATA_HOME",
];
/// Suffix of a program on Windows.
pub const WINDOWS_PROGRAM_SUFFIX: &str = ".exe";
/// Size of a tar block.
pub const TAR_BLOCK: usize = 512;
/// Where the size field of a tar header starts and ends.
pub const TAR_SIZE_FIELD: (usize, usize) = (124, 136);
/// Where the type flag of a tar header is.
pub const TAR_TYPE_OFFSET: usize = 156;
/// Type flags of a regular file in a tar header.
pub const TAR_REGULAR_FLAGS: &[u8] = &[b'0', 0];
/// Base of the numbers of a tar header.
pub const TAR_RADIX: u32 = 8;
/// What the engine says in an error when a program cannot start.
pub const NOT_STARTED_TEXT: &str = "the engine program did not start";
/// What the error says when the engine program is not found.
pub const NOT_FOUND_TEXT: &str = "the engine program is not on the search path";
/// What the error says when a volume exists already.
pub const VOLUME_EXISTS_TEXT: &str = "the volume exists already";
/// What the error says when a copy source is not allowed.
pub const BAD_FILE_TEXT: &str = "a file of the project cannot be copied";
/// What the error says when the copy-out stream is not a regular file.
pub const BAD_STREAM_TEXT: &str = "the copy from the container is not one regular file";
/// What the error says when a call gave no usable state.
pub const NO_STATE_TEXT: &str = "the engine gave no state of the container";

/// Bits that make a file writable for every user (added to the mode of a staged file).
pub const WRITABLE_BITS: u32 = 0o666;
/// What the error says when the folder for staging cannot be made.
pub const STAGING_FAILED_TEXT: &str = "the files cannot be staged for the copy";

/// The state of a container that has ended; only then are the exit code and the kill flag final.
pub const EXITED_STATUS: &str = "exited";
/// Mode bits that may be set on a staged file: no setuid, setgid or sticky bit.
pub const MODE_MASK: u32 = 0o777;

/// Mode bits of the staging folder itself: only the owner may enter it.
pub const PRIVATE_DIR_MODE: u32 = 0o700;

/// The characters that pad a numeric field of a tar header.
pub const TAR_FIELD_PADDING: &[char] = &['\0', ' '];
