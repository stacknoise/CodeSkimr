//! Fixed values of the indexer adapter.

use std::time::Duration;

/// Environment variables every indexer gets (compared without regard to case, because Windows
/// does not distinguish). Everything else of the application's environment is dropped; the
/// language pack adds what its indexer needs (`env_allow`).
///
/// `OS` (always `Windows_NT` there) is on the list because the batch launchers of Coursier (such as
/// `scip-java.bat`) test it: without it they take the Windows 9x branch, whose `shift` loop also
/// shifts `%0`, so the jar path is built from the first argument instead of the script.
pub const BASE_ENV_ALLOW: &[&str] = &[
    "OS",
    "PATH",
    "PATHEXT",
    "SYSTEMROOT",
    "SYSTEMDRIVE",
    "WINDIR",
    "COMSPEC",
    "PROGRAMFILES",
    "PROGRAMFILES(X86)",
    "PROGRAMDATA",
    "LANG",
    "LC_ALL",
    "LC_CTYPE",
];
/// Variables that name the home of the user. The indexer gets an empty folder instead, so a tool
/// that looks for `~/.ssh`, `~/.aws`, `~/.npmrc` or `~/.git-credentials` finds nothing; what a tool
/// needs from the real home is named by the pack (`home_dirs`).
pub const HOME_ENV: &[&str] = &["HOME", "USERPROFILE"];
/// Variables that name a folder of settings below the home on Windows, with the folder below the
/// empty home they point to.
pub const HOME_SETTINGS_ENV: &[(&str, &[&str])] = &[
    ("APPDATA", &["AppData", "Roaming"]),
    ("LOCALAPPDATA", &["AppData", "Local"]),
];
/// A variable whose name contains one of these parts never reaches an indexer, even if a language
/// pack lists it: the name says it holds a secret.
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
/// Variables that name the temporary folder; they point into the output folder of the run.
pub const TEMP_ENV: &[&str] = &["TMPDIR", "TEMP", "TMP"];
/// Variables every indexer gets with a fixed value. On Windows the first one stops tools that the
/// indexer starts from taking a program of the working folder (the project) before the `PATH`.
pub const FIXED_ENV: &[(&str, &str)] = &[("NoDefaultCurrentDirectoryInExePath", "1")];
/// Most characters of the version output that an error or the tool check keeps.
pub const VERSION_EXCERPT_CHARS: usize = 200;
/// What a line of a failed version command contains when it names the error (lower case).
pub const ERROR_WORD: &str = "error";
/// Name of the `PATH` variable.
pub const PATH_ENV: &str = "PATH";

/// Prefix of the temporary output folder inside the data directory.
pub const OUTPUT_DIR_PREFIX: &str = "level2-";
/// Name of the empty home folder of the indexer, inside the output folder.
pub const HOME_DIR_NAME: &str = "home";
/// Name of the folder where the indexer may write besides its index (cache, logs).
pub const SCRATCH_DIR_NAME: &str = "scratch";

/// Endings a program may have, tried in order when it is looked up in `PATH`.
pub const EXECUTABLE_SUFFIXES: &[&str] = if cfg!(windows) {
    &[".exe", ".cmd", ".bat"]
} else {
    &[""]
};

/// How long a loop waits before it looks at the child again.
/// Fixed time (ADR 0221): how often a run looks at the child.
pub const POLL_INTERVAL: Duration = Duration::from_millis(20);
/// How often memory and output folder are measured; both cost more than a look at the child.
/// Fixed time (ADR 0221): measuring costs more than a look at the child.
pub const MEASURE_INTERVAL: Duration = Duration::from_millis(250);
/// How long the version probe of a tool may take.
/// Fixed time (ADR 0221): a version probe must not hang.
pub const PROBE_TIMEOUT: Duration = Duration::from_secs(20);
/// Memory a version probe may use, in bytes (1 GiB).
/// Fixed limit (ADR 0221): a version probe is a small job.
pub const PROBE_MAX_MEMORY: u64 = 1024 * 1024 * 1024;
/// Output a version probe may write, in bytes.
/// Fixed limit (ADR 0221): a version probe is a small job.
pub const PROBE_MAX_OUTPUT: u64 = 64 * 1024;
/// How long to wait for the readers of the console after the child ended.
/// Fixed time (ADR 0221): time for the console readers after the child ended.
pub const DRAIN_GRACE: Duration = Duration::from_millis(500);
/// Size of one read from a console pipe.
/// Fixed limit (ADR 0221): internal read size, no user effect.
pub const READ_CHUNK: usize = 8 * 1024;
/// Most bytes of each console stream that are kept (the end of it).
/// Fixed limit (ADR 0221): keeps the end of the console only.
pub const CAPTURE_BYTES: usize = 32 * 1024;
/// How far from a cut at the start of a captured stream the first line end is looked for, and how
/// far a word is skipped that the cut fell into: no one-line secret is longer than this.
/// Fixed limit (ADR 0221): keeps no fragment of a secret at the cut.
pub const PARTIAL_MARGIN: usize = 1024;
/// How far into a cut stream the end of a private key is looked for: a key whose first lines were
/// cut off is dropped to its end line (an RSA key of 4096 bits has about 3.3 KiB).
/// Fixed limit (ADR 0221): keeps no fragment of a secret at the cut.
pub const KEY_MARGIN: usize = 8 * 1024;
/// The line end as one byte.
pub const LINE_END_BYTE: u8 = b'\n';
/// The bytes besides letters and digits that a token (a key, a password, a hash) is made of.
pub const TOKEN_PUNCT: &[u8] = b"+/=-_";
/// The line that opens a block of a private key in text.
pub const PEM_BEGIN: &[u8] = b"-----BEGIN ";
/// The line that closes a block of a private key in text.
pub const PEM_END: &[u8] = b"-----END ";
/// Most bytes of the console that go into a log line or an error (its beginning and its end).
/// Fixed limit (ADR 0221): keeps log lines and errors short.
pub const EXCERPT_BYTES: usize = 2 * 1024;
/// Deepest folder level that is measured in the output folder.
/// Fixed limit (ADR 0221): bounds the measure of the output folder.
pub const MAX_SCAN_DEPTH: usize = 32;
/// The mark between the beginning and the end of a shortened console text.
pub const EXCERPT_GAP: &str = " [...] ";
/// Into how many parts a shortened console text is divided: its beginning and its end.
pub const EXCERPT_PARTS: usize = 2;
/// Name of the log field that carries the redacted excerpt.
pub const LOG_EXCERPT: &str = "excerpt";
/// Name of the log field that carries the id of the project.
pub const LOG_PROJECT: &str = "project";
/// Name of the log field that carries the indexer name.
pub const LOG_INDEXER: &str = "indexer";
/// Name of the log field that carries the error code.
pub const LOG_CODE: &str = "code";
/// Log field: the name of a file (without a folder).
pub const LOG_FILE: &str = "file";
/// The largest file the runner removes as a scratch file of an indexer: what an indexer writes
/// for its own use is a few lines, a larger file is the work of a person.
/// Fixed limit (ADR 0221): a larger file is the work of a person.
pub const SCRATCH_FILE_MAX_BYTES: u64 = 65_536;
/// Log event: a file that the indexer left in the project folder was removed.
pub const SCRATCH_REMOVED_EVENT: &str = "scratch_file_removed";
/// Joins the console streams of a version probe.
pub const WORD_SEPARATOR: &str = " ";

/// Name of the note in a run folder that says which application instance owns it.
pub const OWNER_NOTE_NAME: &str = "owner";
/// Name of the note in a run folder that says which process the run started.
pub const INDEXER_NOTE_NAME: &str = "indexer";
/// Separates the process id from its start time in a note.
pub const NOTE_SEPARATOR: char = ' ';
/// How long a run folder without a note is left alone: it may just have been created.
/// Fixed time (ADR 0221): a new run folder may have no note yet.
pub const ORPHAN_GRACE: Duration = Duration::from_secs(60);
/// Reason of an error: the list of running processes cannot be read.
pub const NO_PROCESS_LIST: &str = "no process list";
/// Reason of an error: a process to note does not exist.
pub const NO_SUCH_PROCESS: &str = "no such process";
/// How many seconds the start time of a process may differ from the one in a note: the start
/// time is computed from the boot time of the system, which can shift a little.
/// Fixed time (ADR 0221): the start time of a process can shift a little.
pub const START_TOLERANCE_SECONDS: u64 = 2;
/// Characters that cannot be part of the name of an environment variable.
pub const FORBIDDEN_ENV_NAME_CHARS: [char; 2] = ['=', '\0'];
/// How long the end of a run waits for the leader to be gone after the group was killed.
/// Fixed time (ADR 0221): a leader that stays is given up.
pub const KILL_WAIT: Duration = Duration::from_secs(10);
/// How often the end of a run asks whether the leader is gone.
/// Fixed time (ADR 0221): how often the end of a run asks for the leader.
pub const KILL_POLL: Duration = Duration::from_millis(10);
/// Value of the log field `code` when a stopped indexer was still running after the kill.
pub const SURVIVED_CODE: &str = "indexer-survived-kill";
/// Placeholder in a `memory_env` value of a pack: the heap share of the memory limit, in megabytes.
pub const PLACEHOLDER_HEAP_MB: &str = "{heap_mb}";
/// The share of the memory limit, in percent, that a managed heap may use; the rest is for the
/// runtime itself and its other processes.
pub const HEAP_SHARE_PERCENT: u64 = 75;
/// Bytes in a megabyte.
pub const BYTES_PER_MB: u64 = 1024 * 1024;
/// Divisor that turns a share in percent into a fraction.
pub const PERCENT: u64 = 100;

/// Name of the program that tells where npm packages are installed globally.
pub const NPM_PROGRAM: &str = "npm";
/// Arguments that make it print the folder of the global packages.
pub const NPM_ROOT_ARGS: &[&str] = &["root", "-g"];
/// The variable through which Node.js finds a package that is installed globally.
pub const NODE_PATH_ENV: &str = "NODE_PATH";
/// File of an npm package that names its version.
pub const PACKAGE_JSON: &str = "package.json";
/// The key of the version in it.
pub const PACKAGE_VERSION_KEY: &str = "version";
/// Largest `package.json` that is read, in bytes.
/// Fixed limit (ADR 0221): a hostile repository must not use unbounded memory.
pub const MAX_PACKAGE_JSON_BYTES: u64 = 1_048_576;
/// Folder of the run that holds the files the indexer reads: the script and the list of files.
pub const INPUT_DIR_NAME: &str = "input";
/// Name of the copy of the embedded script.
pub const SCRIPT_FILE_NAME: &str = "indexer-script.cjs";
/// Name of the list of files.
pub const FILES_FILE_NAME: &str = "files.txt";
/// The name of the configuration file that the runner writes for the files no other run covered
/// (ADR 0298); the name is the one the indexer expects (`tsconfig.json`).
pub const CONFIG_FILE_NAME: &str = "tsconfig.json";
/// The place in the configuration text of the pack for the list of the files, as a JSON array.
pub const PLACEHOLDER_FILES_JSON: &str = "{files_json}";
/// Separator of the lines of the list of files.
pub const LINE_END: &str = "\n";
/// The scripts that are part of the program, by the name a pack gives them (ADR 0180).
pub const SCRIPTS: &[(&str, &str)] = &[
    (
        "abaplint-scip",
        include_str!("../../../../tools/abaplint-scip/abaplint-scip.cjs"),
    ),
    (
        "scip-php-run",
        include_str!("../../../../tools/scip-php-run/run.php"),
    ),
    (
        "rust-target-windows",
        include_str!("../../../../tools/rust-target/windows.json"),
    ),
    (
        "rust-target-linux",
        include_str!("../../../../tools/rust-target/linux.json"),
    ),
];

/// The separator of a project-relative path, which is `/` on every system.
pub const PATH_SEPARATOR: char = '/';

/// The start of an argument that grants a right of the permission model of Node.js.
pub const PERMISSION_GRANT_PREFIX: &str = "--allow-";
/// What separates the name of a grant from its value (`--allow-fs-read=<path>`).
pub const PERMISSION_GRANT_ASSIGN: char = '=';
/// Characters that Node.js reads in a granted path as the end of the path (`,`) or as a pattern
/// (`*`); a path that holds one cannot be granted exactly.
pub const PERMISSION_LIST_MARKS: &[char] = &[',', '*'];
/// What an error says when a granted path holds one of them.
pub const PERMISSION_PATH_REFUSED: &str = "a permission grant is not in the form --allow-name=value or its path holds a comma or an asterisk";

/// The prefix that `canonicalize` puts before a path on Windows.
pub const VERBATIM_PREFIX: &str = r"\\?\";

/// The character after the drive letter of a Windows path.
pub const DRIVE_COLON: char = ':';
/// The separator of a Windows path.
pub const WINDOWS_SEPARATOR: char = '\\';

/// Joins the name of a program and its version in the name of a jar (`scip-java-0.14.2.jar`).
pub const JAR_NAME_JOINER: &str = "-";
/// The ending of the name of a jar.
pub const JAR_SUFFIX: &str = ".jar";
/// The separator of the parts of an entry name in a zip file.
pub const ZIP_PATH_SEPARATOR: char = '/';
/// The start of the end record of a zip file (`PK\x05\x06`).
pub const ZIP_END_SIGNATURE: [u8; 4] = [0x50, 0x4b, 0x05, 0x06];
/// The start of an entry of the central directory of a zip file (`PK\x01\x02`).
pub const ZIP_ENTRY_SIGNATURE: [u8; 4] = [0x50, 0x4b, 0x01, 0x02];
/// Bytes of the signature of a zip record.
pub const ZIP_SIGNATURE_LEN: usize = 4;
/// Bytes of the end record of a zip file without its comment.
pub const ZIP_END_RECORD_LEN: usize = 22;
/// Where the size of the central directory stands in the end record.
pub const ZIP_END_SIZE_AT: usize = 12;
/// Bytes of the fixed part of an entry of the central directory.
pub const ZIP_ENTRY_HEAD_LEN: usize = 46;
/// Where the length of the name stands in an entry.
pub const ZIP_NAME_LEN_AT: usize = 28;
/// Where the length of the extra field stands in an entry.
pub const ZIP_EXTRA_LEN_AT: usize = 30;
/// Where the length of the comment stands in an entry.
pub const ZIP_COMMENT_LEN_AT: usize = 32;
/// How far from the end of a file the end record of a zip file is searched: the record, plus a
/// comment of at most 65535 bytes.
/// Fixed limit (ADR 0221): bounds what a version probe reads.
pub const ZIP_END_SEARCH_BYTES: u64 = 66_000;
/// The largest central directory that is read, in bytes.
/// Fixed limit (ADR 0221): a hostile file must not use unbounded memory.
pub const ZIP_MAX_DIRECTORY_BYTES: u64 = 4_194_304;
/// The file extension that means no extension: the launcher next to `tool.bat` is called `tool`.
pub const NO_EXTENSION: &str = "";
