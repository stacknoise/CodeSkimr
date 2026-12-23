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
/// Fixed limit (ADR 0221): names of the engine are short.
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
/// Fixed limit (ADR 0221): names of the engine are short.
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
/// Fixed limit (ADR 0221): bounds the copy into the container.
pub const COPY_LIMIT_BYTES: u64 = 4_294_967_296;
/// Most files of the project that are copied into the container.
/// Fixed limit (ADR 0221): bounds the copy into the container.
pub const COPY_LIMIT_FILES: usize = 500_000;
/// Separator of the relative paths that the scan uses.
pub const RELATIVE_SEPARATOR: &str = "/";
/// Bytes of the random part of a run id (128 bit; 96 of them are used).
pub const RUN_ID_RANDOM_BYTES: usize = 16;
/// Keeps the low 96 bits of the random number: the first 32 bits of an id name the data folder.
pub const RUN_ID_RANDOM_MASK: u128 = (1 << 96) - 1;
/// Start value of the 32-bit FNV-1a hash that names a data folder.
pub const OWNER_HASH_START: u32 = 0x811c_9dc5;
/// Prime of the 32-bit FNV-1a hash.
pub const OWNER_HASH_PRIME: u32 = 0x0100_0193;

/// Ends the options of an engine call: what follows is a name, never an option, also when a
/// name starts with a dash (ADR 0138, review of #1375).
pub const OPTION_END: &str = "--";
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
/// How often the state of an ended container is read before it counts as missing.
pub const STATE_ATTEMPTS: u32 = 20;
/// Pause between two reads of the state, in milliseconds.
pub const STATE_RETRY_MILLIS: u64 = 250;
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
/// Fixed time (ADR 0221): a quick engine call must not hang.
pub const QUICK_SECONDS: u64 = 60;
/// Seconds a copy may take.
/// Fixed time (ADR 0221): a copy that takes longer is given up.
pub const COPY_SECONDS: u64 = 1800;
/// Milliseconds between two looks at a running call.
/// Fixed time (ADR 0221): how often a run looks at the engine.
pub const POLL_MILLIS: u64 = 25;
/// Most bytes read from the output of a call that is not a copy.
/// Fixed limit (ADR 0221): bounds the output of an engine call.
pub const OUTPUT_LIMIT_BYTES: u64 = 4_194_304;
/// Most characters of an engine message that go into an error.
/// Fixed limit (ADR 0221): keeps an error message short.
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

// ---- The egress proxy and the internal network of a run (ADR 0138, amendment of 2026-12-04) ----

/// The image of the egress proxy, pinned by digest (`codeskimr_egress`, published from this
/// repository by the workflow `egress-image`). The digest is the one of the run of that workflow
/// on 2026-12-07 (commit 3f6c5b327e35, with a provenance attestation, `gh attestation verify`).
pub const EGRESS_PROXY_IMAGE: &str = "ghcr.io/stacknoise/codeskimr-egress@sha256:c523c4d84b4652f33ba13970a0b2331eb9de5221be06e0bbb643e1367a6038fd";
/// Option of the proxy: the hosts it lets through.
pub const EGRESS_ALLOW_OPTION: &str = "--allow";
/// Separates the hosts in the value of `--allow`.
pub const EGRESS_HOST_SEPARATOR: &str = ",";
/// The port the proxy listens on in the internal network.
pub const EGRESS_PORT: u16 = 3128;
/// Ending of the name of the proxy container of a run.
pub const PROXY_SUFFIX: &str = "egress";
/// Ending of the name of the internal network of a run.
pub const NETWORK_SUFFIX: &str = "net";
/// Memory of the proxy container in megabytes.
pub const PROXY_MEMORY_MB: u32 = 128;
/// Processors of the proxy container.
pub const PROXY_CPUS: u32 = 1;
/// Processes of the proxy container (one connection takes two threads, 64 connections).
pub const PROXY_PIDS: u32 = 256;
/// The user of the proxy container, not root.
pub const PROXY_USER: &str = "10002:10002";
/// The folder of the proxy that is a memory file system.
pub const PROXY_WORKDIR: &str = "/tmp";
/// The address that the indexer container gets as its DNS server: a documentation range
/// (RFC 5737) without a route, so no name outside the network can be looked up through it. The
/// proxy is named by its address and looks up the names itself.
pub const NO_ROUTE_DNS: std::net::Ipv4Addr = std::net::Ipv4Addr::new(192, 0, 2, 1);
/// Most tries to find a free address range for the network of a run.
pub const SUBNET_TRIES: usize = 4;
/// First octet of the address range of the network of a run.
pub const SUBNET_FIRST_OCTET: u8 = 10;
/// The second octet is at least this, to stay clear of ranges that tools use often.
pub const SUBNET_SECOND_OCTET_MIN: u8 = 128;
/// Prefix length of the address range: 14 addresses, enough for the two containers.
pub const SUBNET_PREFIX: u8 = 28;
/// The host number of the proxy in its range (the engine keeps number 1 for the gateway).
pub const PROXY_HOST_NUMBER: u8 = 2;
/// How long to wait between two looks whether the proxy listens, in milliseconds.
/// Fixed time (ADR 0221): pause while the proxy starts.
pub const PROXY_POLL_MILLIS: u64 = 100;
/// How many looks at most (together about 10 seconds).
/// Fixed limit (ADR 0221): bounds the wait for the proxy.
pub const PROXY_POLL_TRIES: u32 = 100;
/// What a run says when the proxy does not run after its start.
pub const PROXY_DOWN_TEXT: &str = "the egress proxy did not start";
/// The network the engine uses for containers that need a way out, as `docker network connect`
/// and `podman network connect` name it.
pub const DOCKER_OUTSIDE_NETWORK: &str = "bridge";
/// The same for Podman.
pub const PODMAN_OUTSIDE_NETWORK: &str = "podman";
/// Create an internal network with the run label.
pub const NETWORK_CREATE_ARGS: &[&str] = &["network", "create", "--internal"];
/// Option for the address range of a network.
pub const SUBNET_OPTION: &str = "--subnet=";
/// Inspect a network, to see whether it exists.
pub const NETWORK_INSPECT_ARGS: &[&str] = &["network", "inspect", "--format", "{{.Name}}"];
/// Networks of a run, by label, names only.
pub const LIST_NETWORKS_ARGS: &[&str] = &["network", "ls", "--quiet", "--filter"];
/// Remove networks.
pub const REMOVE_NETWORKS_ARGS: &[&str] = &["network", "rm", "--force"];
/// Attach a container to a network.
pub const NETWORK_CONNECT_ARGS: &[&str] = &["network", "connect"];
/// Start a container and return at once.
pub const START_BACKGROUND_ARGS: &[&str] = &["start"];
/// Whether a container runs.
pub const RUNNING_ARGS: &[&str] = &["inspect", "--format", "{{.State.Running}}"];
/// The output of a container.
pub const LOGS_ARGS: &[&str] = &["logs", "--tail", "200"];
/// What `inspect` prints for a running container.
pub const TRUE_TEXT: &str = "true";
/// Log field that carries the refused targets.
pub const LOG_REFUSED_TARGETS: &str = "refused";
/// What the log says about the targets the proxy refused during a run.
pub const REFUSED_CODE: &str = "container-egress-refused";
/// Why creating a network fails when one of that name exists.
pub const NETWORK_EXISTS_TEXT: &str = "a network of that name exists";
/// Option for a fixed address in the network.
pub const IP_OPTION: &str = "--ip=";
/// Option for the DNS server of a container.
pub const DNS_OPTION: &str = "--dns=";
/// The variables that name the proxy for tools that read the environment.
pub const PROXY_ENV_NAMES: &[&str] = &["HTTPS_PROXY", "https_proxy"];
/// The start of the address of the proxy in those variables (the proxy takes `CONNECT` only).
pub const PROXY_URL_SCHEME: &str = "http://";
/// Separates an address from its port.
pub const HOST_PORT_SEPARATOR: char = ':';
/// What a run says when no address range for the internal network could be taken.
pub const NO_SUBNET_TEXT: &str = "no free address range for the internal network";
/// Random bytes that choose the address range of a network (second and third octet).
pub const SUBNET_RANDOM_BYTES: usize = 2;
/// Separates an address from its prefix length.
pub const SUBNET_SEPARATOR: char = '/';
/// The engines start the line that says what failed with this word.
pub const ERROR_LINE_START: &str = "Error";
/// Texts of the reason that a removal of a run did not succeed (for the tests of the engines).
pub const STEP_LISTING_FAILED: &str = "listing failed: ";
/// A removal call ended with an error: the call, the exit code and the message follow.
pub const STEP_ENDED: &str = "removal ended with an error: ";
/// A removal call could not be run.
pub const STEP_FAILED: &str = "removal could not be run: ";
/// Something with the label of the run is still listed after the removal.
pub const STEP_LEFT: &str = "left after the removal: ";
/// Separates the parts of such a reason.
pub const STEP_JOIN: &str = " ";

/// Keys and values of `inspect` that the check of a created container reads (see `verify`).
pub const VERIFY_HOST_CONFIG: &str = "HostConfig";
/// The `Config` section of `inspect`.
pub const VERIFY_CONFIG: &str = "Config";
/// The user of the container.
pub const VERIFY_USER: &str = "User";
/// Whether the root file system is read only.
pub const VERIFY_READONLY_ROOT: &str = "ReadonlyRootfs";
/// Whether the container is privileged.
pub const VERIFY_PRIVILEGED: &str = "Privileged";
/// The security options.
pub const VERIFY_SECURITY_OPT: &str = "SecurityOpt";
/// The start of the option that stops the gain of privileges.
pub const VERIFY_NO_NEW_PRIVILEGES: &str = "no-new-privileges";
/// A word of a security option that switches a protection off.
pub const VERIFY_UNCONFINED: &str = "unconfined";
/// Capabilities that were taken away.
pub const VERIFY_CAP_DROP: &str = "CapDrop";
/// Capabilities that were added.
pub const VERIFY_CAP_ADD: &str = "CapAdd";
/// The entry of `CapDrop` for all capabilities.
pub const VERIFY_CAP_DROP_ALL: &str = "all";
/// The capabilities that Podman lists in `CapDrop` for `--cap-drop=all` instead of the word `all`:
/// its default set. A list that holds all of them leaves the container with none.
pub const VERIFY_PODMAN_DEFAULT_CAPS: &[&str] = &[
    "CAP_CHOWN",
    "CAP_DAC_OVERRIDE",
    "CAP_FOWNER",
    "CAP_FSETID",
    "CAP_KILL",
    "CAP_NET_BIND_SERVICE",
    "CAP_SETFCAP",
    "CAP_SETGID",
    "CAP_SETPCAP",
    "CAP_SETUID",
    "CAP_SYS_CHROOT",
];
/// The network of the container.
pub const VERIFY_NETWORK_MODE: &str = "NetworkMode";
/// The network mode that gives the container the network of the host.
pub const VERIFY_NETWORK_HOST: &str = "host";
/// The network mode of no network.
pub const VERIFY_NETWORK_NONE: &str = "none";
/// The start of a mode that joins another container (`container:<id>`).
pub const VERIFY_NETWORK_JOINED: &str = "container:";
/// The start of a namespace mode that is the one of the host.
pub const VERIFY_HOST_NAMESPACE: &str = "host";
/// The network section of `inspect`, and its list of networks.
pub const VERIFY_NETWORK_SETTINGS: &str = "NetworkSettings";
/// The networks the container is in, by name.
pub const VERIFY_NETWORKS: &str = "Networks";
/// The mounts of the container.
pub const VERIFY_BINDS: &str = "Binds";
/// Separates source and target of a mount.
pub const VERIFY_BIND_SEPARATOR: char = ':';
/// The devices that were passed in.
pub const VERIFY_DEVICES: &str = "Devices";
/// The namespace modes of the container.
pub const VERIFY_NAMESPACE_KEYS: &[&str] = &["PidMode", "IpcMode", "UsernsMode", "UTSMode"];
/// What the failures of the check say.
pub const VERIFY_NOT_JSON: &str = "the engine did not describe the container as JSON";
/// A field is missing or not of the expected type.
pub const VERIFY_MISSING: &str = "the engine did not say how the container is set up";
/// The root file system is not read only.
pub const VERIFY_BAD_ROOT: &str = "the root file system of the container is not read only";
/// The container is privileged or can gain privileges.
pub const VERIFY_BAD_PRIVILEGE: &str = "the container is privileged or can gain privileges";
/// Capabilities are left or were added.
pub const VERIFY_BAD_CAPABILITIES: &str = "the container has capabilities";
/// The user is not the one that was asked for.
pub const VERIFY_BAD_USER: &str = "the container does not run as the user that was asked for";
/// The network is not the one that was asked for.
pub const VERIFY_BAD_NETWORK: &str = "the container has another network than asked for";
/// A mount other than the volume of the run.
pub const VERIFY_BAD_BIND: &str = "the container mounts more than the volume of the run";
/// A device is passed in.
pub const VERIFY_BAD_DEVICE: &str = "the container has a device of the host";
/// A namespace of the host is shared.
pub const VERIFY_BAD_NAMESPACE: &str = "the container shares a namespace with the host";
/// The memory limit in bytes, and the swap limit.
pub const VERIFY_MEMORY: &str = "Memory";
/// The swap limit in bytes (memory plus swap).
pub const VERIFY_MEMORY_SWAP: &str = "MemorySwap";
/// The CPU limit in billionths of a CPU.
pub const VERIFY_NANO_CPUS: &str = "NanoCpus";
/// The limit of processes.
pub const VERIFY_PIDS_LIMIT: &str = "PidsLimit";
/// The memory file systems, by folder.
pub const VERIFY_TMPFS: &str = "Tmpfs";
/// The name servers.
pub const VERIFY_DNS: &str = "Dns";
/// Bytes in a megabyte, as the engines count them.
pub const VERIFY_BYTES_PER_MEGABYTE: u64 = 1024 * 1024;
/// Billionths in one CPU.
pub const VERIFY_NANO_PER_CPU: u64 = 1_000_000_000;
/// Separates a security option from its value (`label=disable`, `seccomp=unconfined`).
pub const VERIFY_OPTION_SEPARATOR: char = '=';
/// The entries of `SecurityOpt` that only add confinement; every other entry takes some away or
/// is not known, and is refused.
pub const VERIFY_ALLOWED_SECURITY_OPTIONS: &[&str] = &["no-new-privileges"];
/// The shortest and the longest container id an engine prints (hexadecimal characters).
pub const CONTAINER_ID_MIN_CHARS: usize = 12;
/// The longest container id.
/// Fixed limit (ADR 0221): an id of the engine is short.
pub const CONTAINER_ID_MAX_CHARS: usize = 64;
/// `create` printed no container id.
pub const CONTAINER_ID_MISSING: &str = "the engine did not print the id of the created container";
/// A limit is not what was asked for.
pub const VERIFY_BAD_LIMIT: &str = "the container has other limits than asked for";
/// A memory file system is not what was asked for.
pub const VERIFY_BAD_TMPFS: &str = "the container has other memory file systems than asked for";
/// A name server is not what was asked for.
pub const VERIFY_BAD_DNS: &str = "the container has another name server than asked for";
/// Reads everything about a container as JSON. `--type container` keeps an id or name from
/// matching an image, a network or a volume.
pub const INSPECT_ARGS: &[&str] = &["inspect", "--type", "container", "--format", "{{json .}}"];

/// Containers with the run label, any value, by name.
pub const LIST_CONTAINER_NAMES_ARGS: &[&str] =
    &["ps", "--all", "--format", "{{.Names}}", "--filter"];
/// Networks with the run label, any value, by name.
pub const LIST_NETWORK_NAMES_ARGS: &[&str] =
    &["network", "ls", "--format", "{{.Name}}", "--filter"];
/// Volumes with the run label, any value, by name.
pub const LIST_VOLUME_NAMES_ARGS: &[&str] = &["volume", "ls", "--format", "{{.Name}}", "--filter"];
/// Characters of the id of a run: 128 bits in hexadecimal.
pub const RUN_ID_HEX_CHARS: usize = 32;
/// The folder (in the data folder) with the lock files of the runs that are alive.
pub const RUN_LOCK_DIR: &str = "container-runs";
/// The ending of the lock file of a run.
pub const RUN_LOCK_SUFFIX: &str = ".lock";
/// What a run says when its lock file cannot be taken.
pub const RUN_LOCK_TEXT: &str = "the lock of the run could not be taken";
/// What the log says about a leftover of an earlier process that was removed.
pub const SWEPT_CODE: &str = "container-run-swept";

// ---- The check of a compilation database (ADR 0186, point 3) ----

/// Compilers that a command may start, by the name of the program without its folder and without
/// a prefix such as `x86_64-linux-gnu-` or a version suffix such as `-18`. The indexer reads the
/// command only to learn the flags; a wrapper or any other program is refused.
pub const COMPILER_NAMES: &[&str] = &["cc", "c++", "gcc", "g++", "clang", "clang++"];
/// Separates the parts of a compiler name (`x86_64-linux-gnu-gcc-13`).
pub const COMPILER_NAME_JOINER: char = '-';
/// Folders outside the project that a path may point into: headers and libraries of the image.
pub const SYSTEM_ROOTS: &[&str] = &["/usr", "/lib", "/opt"];
/// The separator of path segments.
pub const PATH_SEPARATOR: char = '/';
/// The segment that stays where it is.
pub const CURRENT_SEGMENT: &str = ".";
/// The first character of every flag.
pub const FLAG_START: char = '-';
/// The first character of a response file argument, whose content the compiler would read.
pub const RESPONSE_FILE_START: char = '@';

/// Field of an entry: the folder the command runs in.
pub const FIELD_DIRECTORY: &str = "directory";
/// Field of an entry: the source file.
pub const FIELD_FILE: &str = "file";
/// Field of an entry: the command as one text.
pub const FIELD_COMMAND: &str = "command";
/// Field of an entry: the command as a list of arguments.
pub const FIELD_ARGUMENTS: &str = "arguments";

/// Flags that stand alone.
pub const FLAGS_EXACT: &[&str] = &[
    "-c",
    "-pipe",
    "-pthread",
    "-pedantic",
    "-pedantic-errors",
    "-ansi",
    "-w",
    "-nostdinc",
    "-nostdinc++",
    "-MD",
    "-MMD",
    "-MP",
    "-g",
    "-ggdb",
    "-gsplit-dwarf",
    "-m32",
    "-m64",
    "-mthumb",
    "-marm",
    "-fPIC",
    "-fpic",
    "-fPIE",
    "-fpie",
    "-fexceptions",
    "-fno-exceptions",
    "-frtti",
    "-fno-rtti",
    "-fvisibility-inlines-hidden",
    "-fno-omit-frame-pointer",
    "-fomit-frame-pointer",
    "-ffunction-sections",
    "-fdata-sections",
    "-fno-strict-aliasing",
    "-fstrict-aliasing",
    "-fsigned-char",
    "-funsigned-char",
    "-fcommon",
    "-fno-common",
    "-fno-semantic-interposition",
    "-fno-plt",
    "-fno-builtin",
    "-fcolor-diagnostics",
    "-fno-color-diagnostics",
    "-fno-delete-null-pointer-checks",
    "-fno-stack-protector",
];
/// Flags that carry their value in the same argument (`-DNAME=1`, `-std=c++17`). A flag that
/// takes a path is not in this list: see [`PATH_PREFIXES`].
pub const FLAG_PREFIXES: &[&str] = &[
    "-D",
    "-U",
    "-O",
    "-W",
    "-std=",
    "-stdlib=",
    "--target=",
    "-march=",
    "-mtune=",
    "-mcpu=",
    "-mabi=",
    "-mfpmath=",
    "-msse",
    "-mavx",
    "-mfma",
    "-mno-",
    "-gdwarf",
    "-g0",
    "-g1",
    "-g2",
    "-g3",
    "-fvisibility=",
    "-fstack-protector",
    "-fdiagnostics-",
    "-ftemplate-depth=",
    "-ffile-prefix-map=",
    "-fdebug-prefix-map=",
    "-fmacro-prefix-map=",
];
/// Starts of `-W` flags that hand their text to the linker, the assembler or the preprocessor.
pub const FORBIDDEN_W_PREFIXES: &[&str] = &["-Wl,", "-Wa,", "-Wp,"];
/// Flags whose value is a path; the path follows in the same argument or in the next one.
pub const PATH_PREFIXES: &[&str] = &[
    "-I",
    "-isystem",
    "-iquote",
    "-idirafter",
    "-include",
    "-isysroot",
];
/// A flag of [`PATH_PREFIXES`] with `=`: the path follows the sign.
pub const SYSROOT_EQUALS: &str = "--sysroot=";
/// Flags whose value is a file that the compiler writes; it must lie in the project.
pub const OUTPUT_PREFIXES: &[&str] = &["-o", "-MF", "-MT", "-MQ"];
/// The flag whose value is the language of the next file.
pub const LANGUAGE_FLAG: &str = "-x";
/// Languages that `-x` may name.
pub const LANGUAGES: &[&str] = &["c", "c++", "c-header", "c++-header", "none"];
/// Flags of [`FLAG_PREFIXES`] that are written with a separate value (`-D NAME`).
pub const SEPARATE_VALUE_FLAGS: &[&str] = &["-D", "-U"];
/// The quote that makes everything inside plain text.
pub const SINGLE_QUOTE: char = '\'';
/// The quote inside which only `"` and the backslash can be protected.
pub const DOUBLE_QUOTE: char = '"';
/// The character that protects the next one.
pub const BACKSLASH: char = '\\';
/// What the reader of a compilation database expects, for its error messages.
pub const STRICT_EXPECTING: &str = "a JSON value";
/// An object that names a key twice: the indexer's reader and ours could read different values.
pub const DUPLICATE_KEY: &str = "duplicate key";
/// Field of an entry: the file the compiler writes.
pub const FIELD_OUTPUT: &str = "output";
/// Characters besides ASCII letters and digits that a compiler name may hold.
pub const COMPILER_NAME_PUNCTUATION: &str = "_.+-";
/// Where the compilation database of a project is looked for, relative to the project folder; the
/// first plain file wins.
pub const COMPILE_DB_PLACES: &[&str] = &["compile_commands.json", "build/compile_commands.json"];
/// The largest compilation database that is read, in bytes.
pub const COMPILE_DB_LIMIT_BYTES: u64 = 64 * 1024 * 1024;
