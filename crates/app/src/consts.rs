//! Fixed values of the composition root: environment variables, folder and file names.

use std::time::Duration;

/// Environment variable that sets the data folder.
pub const ENV_DATA_DIR: &str = "CODESKIMR_DATA_DIR";
/// Environment variable that sets the language pack folder.
pub const ENV_LANGUAGES_DIR: &str = "CODESKIMR_LANGUAGES_DIR";
/// Environment variable that sets the user configuration file.
pub const ENV_CONFIG: &str = "CODESKIMR_CONFIG";
/// Environment variables that name the language of the texts, strongest first.
pub const ENV_LANGUAGE_TAGS: [&str; 4] = ["CODESKIMR_LANG", "LC_ALL", "LC_MESSAGES", "LANG"];

/// Home folder of the user on Unix.
pub const ENV_HOME: &str = "HOME";
/// Roaming application data on Windows.
pub const ENV_APPDATA: &str = "APPDATA";
/// Local application data on Windows.
pub const ENV_LOCAL_APPDATA: &str = "LOCALAPPDATA";
/// Base folder of user configuration on Linux.
pub const ENV_XDG_CONFIG_HOME: &str = "XDG_CONFIG_HOME";
/// Base folder of user data on Linux.
pub const ENV_XDG_DATA_HOME: &str = "XDG_DATA_HOME";

/// Folder of `CodeSkimr` inside the base folders above.
pub const APP_DIR: &str = "codeskimr";
/// Path of the configuration base below the home folder on Linux.
pub const HOME_CONFIG_PARTS: [&str; 1] = [".config"];
/// Path of the data base below the home folder on Linux.
pub const HOME_DATA_PARTS: [&str; 2] = [".local", "share"];
/// Path of the application support base below the home folder on macOS.
pub const HOME_MACOS_PARTS: [&str; 2] = ["Library", "Application Support"];

/// The catalog database inside the data folder; the project files lie in the folder `projects` beside it (ADR 0095).
pub const DATABASE_FILE: &str = "catalog.db";
/// Empty file whose lock serialises the creation of the installation token.
/// How long the first start waits for the token lock of another program.
pub const TOKEN_LOCK_WAIT: Duration = Duration::from_secs(10);
/// How often it looks at the lock while it waits.
/// Fixed time (ADR 0221): internal timing of the wait for the token lock.
pub const TOKEN_LOCK_POLL: Duration = Duration::from_millis(50);
pub const TOKEN_LOCK_FILE: &str = "token.lock";
/// The folder inside the data folder that holds the scan locks of the projects.
pub const SCAN_LOCK_DIR: &str = "scan-locks";
/// The ending of a scan lock file, after the number of the project.
pub const SCAN_LOCK_SUFFIX: &str = ".lock";
/// The folder inside the data folder that holds the work folders of base scans (ADR 0305).
pub const BASE_WORK_DIR: &str = "base-work";
/// Separates the project number from the commit in the text that is hashed into the name of a
/// work folder.
pub const BASE_WORK_HASH_SEPARATOR: &str = ":";
/// The ending of the lock file beside a work folder of a base scan.
pub const BASE_WORK_LOCK_SUFFIX: &str = ".lock";
/// How long an empty lock file of a base scan that nobody holds is kept before it is removed: a
/// week. The age only keeps the cleanup rare; what makes it safe is the check of the file after
/// the lock was taken.
pub const BASE_WORK_LOCK_KEEP: Duration = Duration::from_secs(7 * 24 * 60 * 60);
/// How often a claim opens the lock file again when it was removed under it.
pub const BASE_WORK_LOCK_TRIES: u32 = 3;
/// The rights of the folder of the work folders of base scans: the user only.
#[cfg(unix)]
pub const BASE_DIR_MODE: u32 = 0o700;
/// The rights of the lock file of a work folder: the user only.
#[cfg(unix)]
pub const BASE_LOCK_MODE: u32 = 0o600;
/// The start of the name of the file that counts the base scans of a project.
pub const BASE_RATE_FILE_PREFIX: &str = "rate-";
/// The start of the name of the file that counts the scans of work states of a project (ADR 0315).
pub const WORK_RATE_FILE_PREFIX: &str = "work-rate-";
/// The start of the name of the file that counts the scans of work states of the whole machine
/// (`work.machine_scans_per_hour`, ADR 0315); it takes the place of a project id of 0.
pub const WORK_MACHINE_RATE_LEDGER: &str = "work-machine-rate-";
/// The end of the name of the file that counts the base scans of a project.
pub const BASE_RATE_FILE_SUFFIX: &str = ".txt";
/// Separates the start times in the file that counts the base scans of a project.
pub const BASE_RATE_LINE_END: &str = "\n";
/// The span, in seconds, in which `compare.base_scan_per_hour` counts base scans: one hour.
pub const BASE_RATE_WINDOW_SECONDS: u64 = 3_600;
/// Milliseconds in a second, for the time limit of a base scan.
pub const MILLIS_PER_SECOND: u64 = 1_000;
/// The folder of the Git clones inside the data folder.
pub const GIT_CACHE_DIR: &str = "git";
/// The folder inside the data folder that holds the project files of Git projects (ADR 0255),
/// one folder per project number.
pub const PROJECT_FILES_DIR: &str = "project-files";
/// The user configuration file inside the configuration folder.
pub const USER_CONFIG_FILE: &str = "config.toml";
/// The folder of the language packs next to the executable or the current folder.
pub const LANGUAGES_DIR: &str = "languages";
/// The folder inside the data folder that holds the language packs written from the program.
pub const PACKS_CACHE_DIR: &str = "languages";
/// The file that says a folder of embedded packs was written completely.
pub const PACKS_COMPLETE_MARKER: &str = ".complete";
/// Age from which an unfinished pack folder counts as left behind by a crashed start.
/// Fixed time (ADR 0221): internal timing of the cleanup after a crashed start.
pub const PACKS_STAGING_MAX_AGE: std::time::Duration = std::time::Duration::from_secs(24 * 60 * 60);
/// Age from which the pack folder of a program that was replaced is removed.
/// Fixed time (ADR 0221): internal timing of the cleanup of replaced packs.
pub const PACKS_REPLACED_MAX_AGE: std::time::Duration =
    std::time::Duration::from_secs(30 * 24 * 60 * 60);
/// Between the fingerprint and the process number in the name of a folder that is being written.
pub const PACKS_STAGING_SEPARATOR: &str = ".writing-";

/// Branch of a Git source when none is given.
pub const DEFAULT_BRANCH: &str = "main";
/// Beginnings that mark a source as a Git URL.
pub const GIT_URL_PREFIXES: [&str; 5] = ["https://", "http://", "ssh://", "git://", "git@"];
/// End of a Git URL that is not recognised by its beginning.
pub const GIT_URL_SUFFIX: &str = ".git";
/// Separates the scheme from the rest of a URL.
pub const SCHEME_SEPARATOR: &str = "://";
/// The address of a remote on the local disk; only the end-to-end tests accept it.
#[cfg(test)]
pub const LOCAL_REMOTE_PREFIX: &str = "file://";
/// Marks credentials in the authority part of a URL.
pub const USERINFO_MARKER: char = '@';
/// Scheme prefix of `http` and `https` URLs.
pub const HTTP_SCHEME: &str = "http";
/// Separates user name and password in the authority part of a URL.
pub const PASSWORD_SEPARATOR: char = ':';
/// Characters that end the authority part of a URL.
pub const AUTHORITY_END: [char; 3] = ['/', '?', '#'];
/// Stands for the scheme of an address that has none.
pub const NO_SCHEME: &str = "";
/// The name under which the console asks for the instructions of `query context`.
pub const QUERY_CLI_CLIENT: &str = "cli";
/// Where tokens hide in a URL: query and fragment.
pub const QUERY_MARKERS: [char; 2] = ['?', '#'];
/// Prefix of a Windows verbatim path.
pub const VERBATIM_PREFIX: &str = "\\\\?\\";
/// What follows the verbatim prefix of a UNC path.
pub const VERBATIM_UNC: &str = "UNC\\";
/// The start of a UNC path as users and the system opener know it (`\\server\share`).
#[cfg(any(windows, test))]
pub const UNC_PREFIX: &str = "\\\\";
/// Separates the parts of a URL path.
pub const URL_PATH_SEPARATOR: char = '/';
/// Separates host and path in an scp-style Git address.
pub const SCP_PATH_SEPARATOR: char = ':';

/// Most scans that run at the same time, over all projects. Each scan fills the cores and holds
/// the parsed files in memory, so more only slow down all of them (and let a caller exhaust the
/// machine); one more is refused with `PRJ-501`.
/// Default, tunable (ADR 0221): how many scans may run at once.
pub const MAX_PARALLEL_SCANS: usize = 4;
/// Longest Git address that is accepted, in characters.
/// Fixed limit (ADR 0221): bounds text that a request may carry.
pub const MAX_GIT_URL_CHARS: usize = 2048;
/// Longest branch name that is accepted, in characters.
/// Fixed limit (ADR 0221): bounds text that a request may carry.
pub const MAX_BRANCH_CHARS: usize = 255;
/// The longest display name of a project, in characters.
/// Fixed limit (ADR 0221): bounds text that a request may carry.
pub const MAX_PROJECT_NAME_CHARS: usize = 80;
/// Folder names that tell little on their own; a project in such a folder is named after the
/// folder above it as well (`webshop/src`).
pub const GENERIC_FOLDER_NAMES: &[&str] = &["src", "source", "sources", "lib", "www"];
/// File names that mark a folder as a suggestion for a sub project (ADR 0256): a name, or `*` and
/// the ending of a name. A folder with one of them is shown as a suggestion and never chosen by
/// itself.
pub const SUB_PROJECT_MARKERS: &[&str] = &[
    "*.sln",
    "*.csproj",
    "package.json",
    "tsconfig.json",
    "Cargo.toml",
    "go.mod",
    "pom.xml",
    "build.gradle",
    "build.gradle.kts",
    "pyproject.toml",
    "setup.py",
    "composer.json",
    "Gemfile",
    "Package.swift",
    "pubspec.yaml",
    "CMakeLists.txt",
];
/// Joins the parent folder name and a generic folder name in the default project name.
pub const NAME_PART_SEPARATOR: char = '/';
/// A Git address or branch name that starts with this could be read as an option by `git` or `ssh`.
pub const OPTION_MARKER: char = '-';
/// Characters that no branch name may hold (`git check-ref-format`), besides whitespace and
/// control characters.
pub const BRANCH_FORBIDDEN: [char; 6] = ['~', '^', ':', '?', '*', '['];
/// Text that no branch name holds: two dots, a backslash, `@{` and two slashes in a row.
pub const BRANCH_FORBIDDEN_PARTS: [&str; 4] = ["..", "\\", "@{", "//"];
/// Endings that no branch name has: `.lock`, a dot and a slash.
pub const BRANCH_FORBIDDEN_ENDS: [&str; 3] = [".lock", ".", "/"];
/// Separates the parts of a branch name; a name does not start with it.
pub const BRANCH_SEPARATOR: char = '/';
/// Marks a transport helper in a Git address (`ext::command`), which would run a program.
pub const TRANSPORT_HELPER_MARKER: &str = "::";

/// The value of `scan.header_language` that lets the project decide (ADR 0174).
pub const HEADER_LANGUAGE_AUTO: &str = "auto";
/// The extension whose language `scan.header_language` fixes (ADR 0174).
pub const HEADER_EXTENSION: &str = "h";

/// Bytes in a megabyte, for the size limit of a source.
pub const BYTES_PER_MB: u64 = 1_048_576;
/// How often a running scan checks its memory, in milliseconds (ADR 0087).
/// Fixed time (ADR 0221): internal timing of the memory guard of a scan.
pub const MEMORY_CHECK_INTERVAL_MS: u64 = 500;
/// The share of the installed memory that a scan may hold at most, in percent (ADR 0087).
pub const MEMORY_RAM_SHARE_PERCENT: u64 = 70;
/// The whole in percent: the divisor of a percentage.
pub const PERCENT_WHOLE: u64 = 100;
/// Bytes in a kilobyte, for the size of an export file.
pub const BYTES_PER_KILOBYTE: usize = 1_024;

/// Separates code and description when no message texts could be loaded.
pub const PLAIN_ERROR_SEPARATOR: &str = ": ";

/// Operating system name of macOS in `std::env::consts::OS`.
pub const OS_MACOS: &str = "macos";

/// Exit code: a command failed.
pub const EXIT_FAILURE: u8 = 1;
/// Exit code: the command line is invalid.
pub const EXIT_USAGE: u8 = 2;

/// Ends a printed line.
pub const LINE_BREAK: &str = "\n";

/// Environment variable that sets the log level (`error`, `warn`, `info`, `debug`, `trace`, `off`).
pub const ENV_LOG: &str = "CODESKIMR_LOG";
/// Log level when `CODESKIMR_LOG` is not set or not understood.
pub const DEFAULT_LOG_LEVEL: tracing_subscriber::filter::LevelFilter =
    tracing_subscriber::filter::LevelFilter::WARN;

/// Replaces every secret that is removed from a log line.
pub const REDACTED: &str = "[redacted]";
/// Header and field names whose value runs to the end of the line, case-insensitive.
pub const LINE_KEYS: [&str; 2] = ["authorization", "cookie"];
/// Field and parameter names whose value is one word, case-insensitive.
pub const VALUE_KEYS: [&str; 15] = [
    "passphrase",
    "password",
    "passwd",
    "secret",
    "token",
    "api_key",
    "api-key",
    "apikey",
    "private_key",
    "credential",
    "session_id",
    // Pre-signed URLs: `X-Amz-Signature`, `X-Amz-Credential`, Azure `?sig=`.
    "signature",
    "x-amz-credential",
    "?sig",
    "&sig",
];
/// Scheme word of a bearer token; its value follows after a blank, case-insensitive.
pub const BEARER_KEY: &str = "bearer";
/// Separates a key from its value.
pub const KEY_SEPARATORS: [char; 3] = [':', '=', '('];
/// Quote characters around a key or a value.
pub const QUOTES: [char; 2] = ['"', '\''];
/// Blanks between a key, its separator and its value.
pub const BLANKS: [char; 2] = [' ', '\t'];
/// Characters that end an unquoted one-word value. A secret may contain commas and brackets, so
/// only the ones that separate parameters or open a quote end it.
pub const VALUE_END: [char; 3] = ['&', '"', '\''];
/// Follows the separator in `"key" => "value"`.
pub const ARROW: char = '>';
/// Opens the content of a `Debug`-formatted wrapper such as `Some("x")` or `Token("x")`.
pub const CALL_OPEN: char = '(';
/// Closes a bracket in prose; ends its first word like a blank does.
pub const PROSE_CLOSE: char = ')';
/// Punctuation that may stick to a word in prose: `(auch, ...)`.
pub const PROSE_PUNCTUATION: [char; 4] = [',', ';', '.', ':'];
/// Beginning of a PEM block.
pub const PEM_BEGIN: &str = "-----BEGIN ";
/// What the header of a PEM block says if the block holds a private key.
pub const PEM_PRIVATE: &str = "PRIVATE KEY";
/// Beginning of the last line of a PEM block.
pub const PEM_END: &str = "-----END ";
/// Beginnings of well-known tokens: GitHub, GitLab, Slack, AWS, JWT, API keys, and the `csk_`
/// tokens of `CodeSkimr` itself (ADR 0019, S-01) and the `cske_` keys of paired editors (ADR 0261).
pub const TOKEN_PREFIXES: [&str; 24] = [
    "csk_",
    "cske_",
    "ASIA",
    "sk_live_",
    "sk_test_",
    "npm_",
    "xapp-",
    "xoxe-",
    "xoxs-",
    "xoxr-",
    "github_pat_",
    "ghp_",
    "gho_",
    "ghu_",
    "ghs_",
    "ghr_",
    "glpat-",
    "xoxa-",
    "xoxb-",
    "xoxp-",
    "AKIA",
    "eyJ",
    "sk-",
    "AIza",
];
/// A token has at least this many characters after its beginning; shorter runs are words.
pub const TOKEN_MIN_TAIL: usize = 16;
/// Characters besides letters and digits that occur inside tokens.
pub const TOKEN_EXTRA_CHARS: [char; 3] = ['_', '-', '.'];
/// Ends a line of log output.
pub const LINE_END: char = '\n';
/// Escapes a quote inside a `Debug`-formatted text.
pub const ESCAPE: char = '\\';
/// Backslashes that escape each other: an even run does not escape the character behind it.
pub const ESCAPE_PAIR: usize = 2;

/// Name under which the installation token lives in the credential store (blueprint 12.2).
pub const TOKEN_CREDENTIAL_ID: &str = "installation-token";
/// Whether `name` is the installation token under any spelling a keystore could fold together
/// (case, surrounding blanks): such a name must never be managed or lent to a remote.
#[must_use]
pub fn is_token_credential(name: &str) -> bool {
    name.trim().eq_ignore_ascii_case(TOKEN_CREDENTIAL_ID)
}
/// Ending of the name under which the refresh token of a credential is kept.
pub const REFRESH_SUFFIX: &str = ".refresh";
/// Number of fields in the user field of a refresh entry: provider, application id and host.
pub const REFRESH_LINK_FIELDS: usize = 3;
/// Separates provider, application id and host in the user field of a refresh entry.
pub const REFRESH_LINK_SEPARATOR: char = '\t';
/// Whether `name` is the refresh entry of another credential: it belongs to the program, a user
/// manages the credential and never the entry next to it.
#[must_use]
pub fn is_refresh_credential(name: &str) -> bool {
    name.trim().to_ascii_lowercase().ends_with(REFRESH_SUFFIX)
}
/// Whether `name` belongs to the program and is neither managed by a user nor lent to a remote:
/// the installation token and the refresh entry of a credential.
#[must_use]
pub fn is_reserved_credential(name: &str) -> bool {
    is_token_credential(name) || is_refresh_credential(name)
}
/// User name stored next to the installation token; the credential format needs one.
pub const TOKEN_CREDENTIAL_USER: &str = "local-owner";
/// Number of random bytes of an installation token: 256 bits (ADR 0019).
pub const TOKEN_RANDOM_BYTES: usize = 32;
/// Length of the hexadecimal text of the random bytes: two digits per byte.
pub const TOKEN_HEX_LEN: usize = 2 * TOKEN_RANDOM_BYTES;
/// Radix of the text form of the random bytes.
pub const HEX_RADIX: u32 = 16;
/// Bits in one hexadecimal digit.
pub const HEX_DIGIT_BITS: u32 = 4;
/// Mask of the low hexadecimal digit of a byte.
pub const HEX_LOW_MASK: u8 = 0x0f;
/// Scheme of the address the local server is reached at.
pub const URL_SCHEME: &str = "http://";

/// Folder of the launch files below the data folder (ADR 0028).
pub const LAUNCH_DIR: &str = "launch";
/// Environment variable of the private runtime folder of the user on Linux.
pub const ENV_XDG_RUNTIME_DIR: &str = "XDG_RUNTIME_DIR";
/// Beginning of the name of a launch file.
pub const LAUNCH_FILE_PREFIX: &str = "launch-";
/// End of the name of a launch file.
pub const LAUNCH_FILE_SUFFIX: &str = ".html";
/// Random bytes in the name of a launch file: 128 bits, so that the name cannot be guessed.
pub const LAUNCH_FILE_RANDOM_BYTES: usize = 16;
/// Mode of a launch file: the owner may read and write, nobody else.
#[cfg(unix)]
pub const LAUNCH_FILE_MODE: u32 = 0o600;
/// Mode of the folder of the launch files: the owner only.
#[cfg(unix)]
pub const LAUNCH_DIR_MODE: u32 = 0o700;
/// Mode bits that give a group or others any access.
#[cfg(unix)]
pub const OTHERS_MODE_MASK: u32 = 0o077;
/// The Windows tool that sets access rules.
#[cfg(windows)]
pub const ACL_TOOL: &str = "icacls.exe";
/// Windows file attribute of a reparse point: a junction or a link (`FILE_ATTRIBUTE_REPARSE_POINT`).
#[cfg(windows)]
pub const FILE_ATTRIBUTE_REPARSE_POINT: u32 = 0x400;
/// Opening flag that lets Windows open a folder as a handle (`FILE_FLAG_BACKUP_SEMANTICS`).
#[cfg(windows)]
pub const FILE_FLAG_BACKUP_SEMANTICS: u32 = 0x0200_0000;
/// Opening flag that opens a link itself and does not follow it (`FILE_FLAG_OPEN_REPARSE_POINT`).
#[cfg(windows)]
pub const FILE_FLAG_OPEN_REPARSE_POINT: u32 = 0x0020_0000;
/// Owners besides the user that are fine for the launch folder and the folders above it, as SID
/// strings: the group of the administrators, the system account and the service that installs
/// Windows itself, which owns a drive root (the Windows counterparts of root on Unix).
#[cfg(windows)]
pub const TRUSTED_OWNER_SIDS: &[&str] = &[
    "S-1-5-32-544",
    "S-1-5-18",
    "S-1-5-80-956008885-3418522649-1831038044-1853292631-2271478464",
];
/// Access right that is enough to read who owns a file or folder (`READ_CONTROL`).
#[cfg(windows)]
pub const READ_CONTROL: u32 = 0x0002_0000;
/// Log event: a folder above the launch folder belongs to an account that is not trusted.
#[cfg(windows)]
pub const LOG_LAUNCH_PARENT_REFUSED: &str = "launch_parent_refused";
/// Environment variable with the Windows folder, below which the tool is looked for.
#[cfg(windows)]
pub const ENV_SYSTEM_ROOT: &str = "SYSTEMROOT";
/// Folder of the system programs below the Windows folder.
#[cfg(windows)]
pub const SYSTEM_TOOLS_DIR: &str = "System32";
/// `icacls` option: drop the rules the folder inherits (from a drive root they may give others access).
#[cfg(any(windows, test))]
pub const ACL_NO_INHERIT: &str = "/inheritance:r";
/// `icacls` option: replace the rules for the named account.
#[cfg(any(windows, test))]
pub const ACL_GRANT: &str = "/grant:r";
/// `icacls` option: no message about every file that was changed.
#[cfg(any(windows, test))]
pub const ACL_QUIET: &str = "/q";
/// Rule for the account: full access to the folder and, by inheritance, to the files created in it.
#[cfg(any(windows, test))]
pub const ACL_FULL_RULE: &str = ":(OI)(CI)F";
/// Environment variable with the name of the user on Windows.
pub const ENV_USERNAME: &str = "USERNAME";
/// Environment variable with the name of the user on Linux and macOS.
pub const ENV_USER: &str = "USER";
/// Environment variable with the login name, where `USER` is not set.
pub const ENV_LOGNAME: &str = "LOGNAME";
/// The most characters of the name of the person that are kept (ADR 0153).
/// Fixed limit (ADR 0221): bounds text that is stored.
pub const PERSON_NAME_MAX_CHARS: usize = 64;
/// Invisible formatting characters that could reorder or hide text: the soft hyphen, the Arabic
/// letter mark, zero-width characters, the direction marks, overrides and isolates, the invisible
/// operators, the variation selectors, the filler characters, the byte order mark and the tag
/// characters. Rust has no property for this class, so the list is a choice, not complete.
pub const PERSON_NAME_FORMAT_RANGES: &[(char, char)] = &[
    ('\u{00AD}', '\u{00AD}'),
    ('\u{034F}', '\u{034F}'),
    ('\u{061C}', '\u{061C}'),
    ('\u{17B4}', '\u{17B5}'),
    ('\u{180E}', '\u{180E}'),
    ('\u{200B}', '\u{200F}'),
    ('\u{2028}', '\u{2029}'),
    ('\u{202A}', '\u{202E}'),
    ('\u{2060}', '\u{206F}'),
    ('\u{3164}', '\u{3164}'),
    ('\u{FE00}', '\u{FE0F}'),
    ('\u{FEFF}', '\u{FEFF}'),
    ('\u{FFA0}', '\u{FFA0}'),
    ('\u{FFF9}', '\u{FFFB}'),
    ('\u{E0000}', '\u{E007F}'),
];
/// Environment variable with the domain (or computer name) of the user on Windows.
#[cfg(any(windows, test))]
pub const ENV_USERDOMAIN: &str = "USERDOMAIN";
/// Separates domain and user in a Windows account name.
#[cfg(any(windows, test))]
pub const ACCOUNT_SEPARATOR: &str = "\\";
/// Mode bit that lets everybody write. The group bit is left out on purpose: on many systems every
/// user has a private group and creates folders with group write.
#[cfg(unix)]
pub const OTHERS_WRITE_MASK: u32 = 0o002;
/// Mode bit of a folder in which only the owner of an entry may remove or rename it (`/tmp`).
#[cfg(unix)]
pub const STICKY_MASK: u32 = 0o1000;
/// The user id of the system administrator, who may own the folders above the launch folder.
#[cfg(unix)]
pub const ROOT_UID: u32 = 0;
/// Launch files older than this many seconds beyond the lifetime of a code are removed.
/// Fixed time (ADR 0221): internal timing of the cleanup of launch files.
pub const LAUNCH_FILE_GRACE_SECONDS: u64 = 60;

/// Start of the launch page; the address follows.
pub const LAUNCH_PAGE_HEAD: &str = "<!doctype html>\n<meta charset=\"utf-8\">\n<meta name=\"referrer\" content=\"no-referrer\">\n<meta http-equiv=\"refresh\" content=\"0;url=";
/// End of the launch page.
pub const LAUNCH_PAGE_TAIL: &str = "\">\n";
/// Fragment parameter that carries the launch code (ADR 0028).
pub const LAUNCH_FRAGMENT: &str = "/#code=";
/// Characters of a launch code: 128 bits as hexadecimal digits.
pub const LAUNCH_CODE_CHARS: usize = 32;
/// Name of the field with the code in the answer.
pub const FIELD_CODE: &str = "code";
/// Name of the field that says whether a code is still waiting.
pub const FIELD_PENDING: &str = "pending";
/// Status of a successful answer.
pub const HTTP_OK: u16 = 200;
/// Status of an answer that refuses the token.
pub const HTTP_UNAUTHORIZED: u16 = 401;
/// Longest wait for a connection to the local server, in milliseconds.
/// Fixed limit (ADR 0221): a call to the local server must not hang.
pub const CONNECT_TIMEOUT_MS: u64 = 2_000;
/// Longest wait for an answer of the local server, in milliseconds.
/// Fixed limit (ADR 0221): a call to the local server must not hang.
pub const REPLY_TIMEOUT_MS: u64 = 5_000;
/// Pause between two looks at whether the launch code has been taken, in milliseconds.
/// Fixed time (ADR 0221): internal timing of the wait for the launch code.
pub const CODE_POLL_MS: u64 = 500;
/// Largest answer of the local server that is read, in bytes, as a buffer size.
/// Fixed limit (ADR 0221): bounds the answer of the local server that is read.
pub const MAX_REPLY_LEN: usize = 65_536;
/// Largest answer of the local server that is read, in bytes, as the reader counts them.
/// Fixed limit (ADR 0221): bounds the answer of the local server that is read.
pub const MAX_REPLY_BYTES: u64 = MAX_REPLY_LEN as u64;
/// Separates the head of an HTTP message from its body.
pub const HTTP_HEAD_END: &str = "\r\n\r\n";
/// Line break of an HTTP message.
pub const HTTP_LINE_BREAK: &str = "\r\n";
/// Position of the status code in the status line.
pub const HTTP_STATUS_FIELD: usize = 1;

/// Program that opens a file with its default application on Linux and other Unix systems.
pub const OPENER_UNIX: &str = "xdg-open";
/// Program that opens a file with its default application on macOS.
pub const OPENER_MACOS: &str = "open";
/// Program that opens a file with its default application on Windows.
pub const OPENER_WINDOWS: &str = "explorer";
/// Protocol version in the request line.
pub const HTTP_VERSION: &str = "HTTP/1.1";
/// Headers of every request to the local server: no body, and the connection ends after the answer.
pub const HTTP_FIXED_HEADERS: [&str; 2] = ["Content-Length: 0", "Connection: close"];
/// Method of a call that reads.
pub const METHOD_GET: &str = "GET";
/// Method of a call that changes something.
pub const METHOD_POST: &str = "POST";

/// Separates the parts of an HTTP request line.
pub const HTTP_REQUEST_SEPARATOR: &str = " ";
/// Start of the `Host` header line.
pub const HTTP_HOST_HEADER: &str = "Host: ";
/// Start of the `Authorization` header line.
pub const HTTP_BEARER_HEADER: &str = "Authorization: Bearer ";
/// Separates the host and the port of an address.
pub const PORT_SEPARATOR: &str = ":";

/// Ends a line of standard input.
pub const LINE_FEED: char = '\n';
/// Precedes the line feed in input from Windows.
pub const CARRIAGE_RETURN: char = '\r';

/// Longest secret that is read from standard input, in bytes.
/// Fixed limit (ADR 0221): bounds a secret that is read from standard input.
pub const MAX_SECRET_BYTES: u64 = 65_536;
/// Log event: the check of the tools of a project failed; the scan goes on.
pub const LOG_TOOL_CHECK_FAILED: &str = "tool_check_failed";
/// Log event: the settings saved in the app break a rule of the configuration and are left out.
pub const LOG_SAVED_SETTINGS_IGNORED: &str = "saved_settings_ignored";
/// Log event: the sweep of the project file folders found no project at all and left all alone.
pub const LOG_PROJECT_FILES_NOT_SWEPT: &str = "project_files_not_swept";
/// Log event: `scan.header_language` names a language that cannot own `.h`, so it is ignored.
pub const LOG_HEADER_LANGUAGE_IGNORED: &str = "header_language_ignored";

/// Largest file that is read for the version a project requires (`global.json`, `.nvmrc` and so
/// on), in bytes.
/// Fixed limit (ADR 0221): a file that is read whole must stay small.
pub const REQUIREMENT_MAX_BYTES: u64 = 65_536;

/// Windows process creation flag: the new process gets a console window of its own.
#[cfg(windows)]
pub const CREATE_NEW_CONSOLE: u32 = 0x0000_0010;
/// The program that macOS starts to run an `AppleScript`. An absolute path, never a lookup.
pub const OSASCRIPT_PROGRAM: &str = "/usr/bin/osascript";
/// The option of `osascript` that takes the text of the script.
pub const OSASCRIPT_SCRIPT_OPTION: &str = "-e";
/// Ends the options of `osascript`: what follows is handed to the script as its arguments, also
/// words that start with a dash.
pub const OSASCRIPT_END_OF_OPTIONS: &str = "--";
/// The constant script that opens Terminal with the command. It holds no value of its own: the
/// program, the words and the project id arrive as `argv` items, and each one is quoted for the
/// shell with `quoted form of` before the line is assembled (ADR 0071, decision 5).
pub const TERMINAL_SCRIPT: &str = "on run argv
set parts to {}
repeat with piece in argv
set end of parts to quoted form of (piece as text)
end repeat
set AppleScript's text item delimiters to \" \"
tell application \"Terminal\"
activate
do script (parts as text)
end tell
end run";
/// The words after the program in the command that a confirmation window runs; the flag marks the
/// window as one that the server opened, and the project id follows.
pub const CONFIRM_WINDOW_WORDS: [&str; 3] = ["level2", "confirm", "--from-ui"];
/// Variables that name a remote session: a window opened there would appear on a screen that
/// nobody sits in front of (ADR 0071, decision 6).
pub const REMOTE_SESSION_VARIABLES: [&str; 3] = ["SSH_CONNECTION", "SSH_CLIENT", "SSH_TTY"];
/// Variables of which at least one is set in a session with a screen, per system (ADR 0071,
/// decision 6): Linux has a display (X11 or Wayland), Windows names its session of the window
/// station (`Console` or `RDP-Tcp#n`; a service has none), macOS has the id of the login session
/// of the user. Without one the check cannot decide for "interactive", so the answer is `copy`.
#[cfg(target_os = "linux")]
pub const DESKTOP_SESSION_VARIABLES: [&str; 2] = ["DISPLAY", "WAYLAND_DISPLAY"];
/// See the Linux definition.
#[cfg(windows)]
pub const DESKTOP_SESSION_VARIABLES: [&str; 1] = ["SESSIONNAME"];
/// See the Linux definition.
#[cfg(not(any(target_os = "linux", windows)))]
pub const DESKTOP_SESSION_VARIABLES: [&str; 1] = ["SECURITYSESSIONID"];
/// The console of the process on Windows, for input. A window the server opened reads its
/// answer from here, because its standard streams may be the ones of a program without a console
/// (ADR 0071).
#[cfg(windows)]
pub const CONSOLE_INPUT: &str = "CONIN$";
/// The console of the process on Windows, for output.
#[cfg(windows)]
pub const CONSOLE_OUTPUT: &str = "CONOUT$";

/// Pause between two looks at whether the runs have ended.
/// Fixed time (ADR 0221): internal timing of the wait for runs.
pub const IDLE_POLL: Duration = Duration::from_millis(50);
/// The first turn of a wait in a queue, for the growing sleep between two looks.
pub const QUEUE_FIRST_TURN: u32 = 0;
/// What the sleep of a queued job is multiplied with on turn 0 (it doubles with each turn).
pub const QUEUE_SLEEP_UNIT: u32 = 1;
/// The longest sleep between two looks of a scan or run that waits in a queue (ADR 0223).
/// Fixed time (ADR 0221): internal timing of the scan queue (ADR 0223).
pub const QUEUE_POLL_MAX: Duration = Duration::from_millis(500);
/// How long the end of the server waits for the runs it cancelled (ADR 0072).
/// Fixed time (ADR 0221): internal timing of the stop, a user gains nothing from changing it.
pub const SHUTDOWN_GRACE: Duration = Duration::from_secs(5);
/// Name of the thread that deletes the dismissed alerts that are past their retention (ADR 0068).
pub const PURGE_THREAD_NAME: &str = "alert-purge";
/// How long the server waits between two purges of dismissed alerts: one day (ADR 0068).
/// Fixed time (ADR 0221): internal timing of the alert cleanup.
pub const PURGE_INTERVAL: Duration = Duration::from_secs(24 * 60 * 60);
/// Name of the thread that polls the remotes of the projects for the work of agents (ADR 0315).
pub const WORK_TIMER_THREAD_NAME: &str = "work-timer";
/// How often the timer of the work looks which source is due.
/// Fixed time (ADR 0221): internal timing, the interval of the polls is `work.poll_seconds`.
pub const WORK_TIMER_TICK: Duration = Duration::from_secs(5);
/// How often the scan of one tip of a work may fail before the tip is dropped (ADR 0315): a tree
/// that cannot be scanned must not use up the scans of the other works of the project.
pub const WORK_SCAN_ATTEMPTS: u32 = 3;
/// How many works the timer counts what stands out in per round and project: a count is one
/// comparison of two scans.
pub const WORK_NOTABLES_PER_ROUND: u32 = 1;
/// Seconds in a day, for the days an ended work keeps its states (`work.keep_days_after_merge`).
pub const WORK_SECONDS_PER_DAY: i64 = 86_400;
/// The span of the budget of work scans per hour (ADR 0315).
/// Fixed time (ADR 0221): the settings count scans per hour.
pub const WORK_SCAN_WINDOW: Duration = Duration::from_secs(60 * 60);
/// The names of the branches that are followed as work of an agent (ADR 0315).
pub const WORK_BRANCH_PATTERN: &str = "claude/*";
/// Name of the thread that runs level 2 after a scan from the browser (ADR 0072).
pub const LEVEL2_THREAD_NAME: &str = "level2-run";

/// Environment variable that marks the program started by the bare `codeskimr` for the tray: it
/// runs the server and the tray icon, the starting program only starts it and ends (ADR 0067).
pub const ENV_TRAY_CHILD: &str = "CODESKIMR_TRAY_CHILD";
/// Value of [`ENV_TRAY_CHILD`].
pub const TRAY_CHILD_ON: &str = "1";
/// The log of the tray program, inside the data folder. It starts empty with every start.
pub const TRAY_LOG_FILE: &str = "codeskimr.log";
/// Windows process creation flag: the new process gets no console window.
#[cfg(windows)]
pub const CREATE_NO_WINDOW: u32 = 0x0800_0000;
/// How often the tray looks whether the server has ended on its own.
#[cfg(any(windows, target_os = "macos"))]
pub const TRAY_SERVER_POLL: std::time::Duration = std::time::Duration::from_secs(1);
/// Width and height of the tray icon in pixels.
#[cfg(any(windows, target_os = "macos"))]
pub const TRAY_ICON_SIZE: u32 = 64;
/// The tray icon: the app logo as raw RGBA pixels, `TRAY_ICON_SIZE` square (made by `tools/logo/make_icons.py`).
#[cfg(any(windows, target_os = "macos"))]
pub const TRAY_ICON_RGBA: &[u8] = include_bytes!("../assets/tray-icon.rgba");
// A wrongly made icon file fails the build, not the start of the tray.
#[cfg(any(windows, target_os = "macos"))]
const _: () = assert!(TRAY_ICON_RGBA.len() == (TRAY_ICON_SIZE * TRAY_ICON_SIZE * 4) as usize);

/// Separates the lines of the output of `annotations` and `alerts`.
pub const CLI_LINE_BREAK: &str = "\n";
/// An empty line between two blocks of the output of the console.
pub const CLI_BLANK_LINE: &str = "\n\n";
/// The control characters that stay in the text output of `annotations` and `alerts`.
pub const CLI_KEPT_CONTROLS: [char; 2] = ['\t', '\n'];
/// Separates the parts of the summary of an annotation or of the detail of an alert.
pub const CLI_LIST_SEPARATOR: &str = ", ";

/// Separates the kind and the name of a scope in the output of `instructions`.
pub const CLI_SCOPE_SEPARATOR: &str = " ";

/// Names of the Fluent arguments of the messages of `instructions`.
pub mod instruction_arg {
    /// `{ $id }`: id of an instruction or a proposal.
    pub const ID: &str = "id";
    /// `{ $status }`: `approved` or `proposed`.
    pub const STATUS: &str = "status";
    /// `{ $origin }`: who wrote the text.
    pub const ORIGIN: &str = "origin";
    /// `{ $visibility }`: `own` or `project`.
    pub const VISIBILITY: &str = "visibility";
    /// `{ $title }`: the title.
    pub const TITLE: &str = "title";
    /// `{ $scope }`: kind and name of the scope.
    pub const SCOPE: &str = "scope";
    /// `{ $author }`: the name the client gave.
    pub const AUTHOR: &str = "author";
}

/// Names of the arguments in the texts of `codeskimr annotations` and `codeskimr alerts`.
pub mod note_arg {
    /// `{ $id }`: id of an annotation or an alert.
    pub const ID: &str = "id";
    /// `{ $kind }`: kind of an annotation or an alert.
    pub const KIND: &str = "kind";
    /// `{ $name }`: qualified name of the symbol.
    pub const NAME: &str = "name";
    /// `{ $state }`: state of an alert.
    pub const STATE: &str = "state";
    /// `{ $parts }`: 0 if the line has no summary or detail, 1 if it has.
    pub const PARTS: &str = "parts";
    /// `{ $summary }`: what an annotation says.
    pub const SUMMARY: &str = "summary";
    /// `{ $detail }`: what an alert found.
    pub const DETAIL: &str = "detail";
    /// `{ $shown }`: rows on this page.
    pub const SHOWN: &str = "shown";
    /// `{ $total }`: rows of the whole list.
    pub const TOTAL: &str = "total";
    /// `{ $next }`: the offset of the next page.
    pub const NEXT: &str = "next";
    /// `{ $open }`: open alerts.
    pub const OPEN: &str = "open";
    /// `{ $dismissed }`: alerts that were dismissed.
    pub const DISMISSED: &str = "dismissed";
}

/// Name of the thread that counts the numbers of the statistics after a scan (ADR 0091).
pub const STATISTICS_THREAD_NAME: &str = "statistics-count";
/// How long watch mode must be quiet, in milliseconds, before the numbers of the statistics are
/// counted after a rescan: counting meanwhile would slow the next rescan down (blueprint 16.1).
/// Fixed time (ADR 0221): internal timing of watch mode.
pub const WATCH_COUNT_IDLE_MS: u64 = 3_000;
/// Log event: the numbers of the statistics could not be counted after a scan.
pub const LOG_STATISTICS_FAILED: &str = "statistics_count_failed";

/// What `codeskimr scope` prints for a number of files that was not counted.
pub const CLI_SCOPE_UNCOUNTED: &str = "?";
/// Value of the select key that marks a language or folder that scans cover.
pub const CLI_SCOPE_COVERED: &str = "covered";
/// Value of the select key that marks a language or folder that scans leave out.
pub const CLI_SCOPE_LEFT_OUT: &str = "left_out";

/// Names of the arguments of the messages of `codeskimr agent-setup`.
pub mod agent_setup_arg {
    /// `{ $file }`: the file a text belongs into.
    pub const FILE: &str = "file";
}

/// Names of the arguments of the messages of `codeskimr mcp-functions`.
pub mod functions_arg {
    /// `{ $project }`: the folder of the project.
    pub const PROJECT: &str = "project";
    /// `{ $group }`: the word of a group of tools.
    pub const GROUP: &str = "group";
    /// `{ $on }`: how many tools of the group are on.
    pub const ON: &str = "on";
    /// `{ $count }`: how many tools the group has.
    pub const COUNT: &str = "count";
    /// `{ $tools }`: the tools that are off.
    pub const TOOLS: &str = "tools";
}

/// Names of the arguments of the messages of `codeskimr mcp-stats`.
pub mod stats_arg {
    /// `{ $calls }`: number of calls.
    pub const CALLS: &str = "calls";
    /// `{ $sessions }`: number of sessions.
    pub const SESSIONS: &str = "sessions";
    /// `{ $median }`: a median.
    pub const MEDIAN: &str = "median";
    /// `{ $errors }`: number of failed calls.
    pub const ERRORS: &str = "errors";
    /// `{ $percent }`: share of failed calls in percent, with one decimal.
    pub const PERCENT: &str = "percent";
    /// `{ $bytes }`: a size in bytes.
    pub const BYTES: &str = "bytes";
    /// `{ $tokens }`: a rough count of tokens.
    pub const TOKENS: &str = "tokens";
    /// `{ $tool }`: the name of a tool.
    pub const TOOL: &str = "tool";
    /// `{ $high }`: the size that 95 of 100 answers do not exceed.
    pub const HIGH: &str = "high";
    /// `{ $duration }`: the median duration in milliseconds.
    pub const DURATION: &str = "duration";
    /// `{ $tools }`: the names of the tools, as a list.
    pub const TOOLS: &str = "tools";
    /// `{ $codes }`: the codes of the failed calls of a tool with their counts, as a list.
    pub const CODES: &str = "codes";
    /// `{ $reason }`: why the newest failed call of a tool failed.
    pub const REASON: &str = "reason";
    /// `{ $offered }`: how many tools the server offers.
    pub const OFFERED: &str = "offered";
}

/// Milliseconds of one day, for `--since-days` of `mcp-stats`.
pub const STATS_DAY_MS: i64 = 86_400_000;
/// Between a code of a failed call and its count in the line of `mcp-stats`.
pub const STATS_COUNT_MARK: &str = " x ";

/// How many parts of a thousand make a tenth of a percent: the share is shown with one decimal.
pub const STATS_PERCENT_DIVISOR: u64 = 10;
/// Separates the whole part and the decimal of the share of failed calls.
pub const STATS_DECIMAL_SEPARATOR: &str = ".";

/// Names of the arguments of the messages of `codeskimr scope`.
pub mod scope_arg {
    /// `{ $project }`: id of the project.
    pub const PROJECT: &str = "project";
    /// `{ $state }`: `covered` or `left_out`.
    pub const STATE: &str = "state";
    /// `{ $language }`: id of a language pack.
    pub const LANGUAGE: &str = "language";
    /// `{ $path }`: a folder of the project.
    pub const PATH: &str = "path";
    /// `{ $files }`: number of files, or `?`.
    pub const FILES: &str = "files";
    /// `{ $count }`: number of folders that are not listed.
    pub const COUNT: &str = "count";
    /// `{ $folder }`: the starting folder of an abapGit project.
    pub const FOLDER: &str = "folder";
    /// `{ $logic }`: the folder logic of an abapGit project.
    pub const LOGIC: &str = "logic";
    /// `{ $objects }`: number of objects of an abapGit project.
    pub const OBJECTS: &str = "objects";
    /// `{ $packages }`: number of packages of an abapGit project.
    pub const PACKAGES: &str = "packages";
}

/// Largest project file that is read; a bigger one is refused.
/// Fixed limit (ADR 0221): a file that is read whole must stay small.
pub const PROJECT_FILE_MAX_BYTES: u64 = 1_048_576;
/// File in the data folder that holds the settings the UI saved (ADR 0103).
pub const UI_SETTINGS_FILE: &str = "ui-settings.json";
/// Largest settings file that is read; anything bigger is ignored.
/// Fixed limit (ADR 0221): a file that is read whole must stay small.
pub const UI_SETTINGS_MAX_BYTES: u64 = 4096;
/// Header of the table of the configuration layer made from the saved memory limits.
pub const UI_LAYER_HEADER: &str = "[level2.indexer_memory_mb]";
/// Between a key and its value in a line of that layer.
pub const UI_LAYER_ASSIGN: &str = " = ";
/// Ending of a line of that layer.
pub const UI_LAYER_NEWLINE: &str = "\n";
/// Around the name of a table in the text of that layer.
pub const UI_LAYER_TABLE: (&str, &str) = ("[", "]");
/// Separates a table from its key in the dotted path of a setting.
pub const UI_KEY_SEPARATOR: char = '.';
/// What a setting row of `settings.effective` says about changing it: counts from the next scan.
pub const EDIT_SCAN: &str = "scan";
/// Counts from the next start.
pub const EDIT_START: &str = "start";
/// What a setting row of `settings.effective` says when a saved value counts at once.
pub const EDIT_NOW: &str = "now";
/// The tables the UI may save that the running program reads again at every use, so a saved value
/// counts at once (`mcp_log`: the pruning and the page "MCP" ask the settings each time, ADR 0131).
pub const UI_EDIT_NOW_TABLES: [&str; 1] = ["mcp_log"];
/// The tables of the configuration whose numbers and switches the UI may save, and that every
/// scan, check and export reads again (ADR 0118): they count from the next one.
pub const UI_EDIT_SCAN_TABLES: [&str; 4] = ["scan", "conventions", "similarity", "export"];
/// The settings that hold a list of texts and that the UI may save (mock 67, issue 1071). Only
/// lists that are no security matter and that no other screen edits.
pub const UI_EDIT_LIST_KEYS: [&str; 5] = [
    "conventions.allowed_numbers",
    "conventions.allowed_strings",
    "conventions.exempt_calls",
    "conventions.test_folders",
    "conventions.test_patterns",
];
/// The list of `UI_EDIT_LIST_KEYS` whose empty text is a valid entry (ADR 0246).
pub const UI_TEXT_LIST_KEY: &str = "conventions.allowed_strings";
/// The settings that hold one word out of a fixed set and that the UI may save (issue 1299). The
/// words of each are named next to it, see `crate::ui_settings::choices_of`.
pub const UI_EDIT_CHOICE_KEYS: [&str; 1] = ["scan.header_language"];
/// The words the UI offers for `scan.header_language` (ADR 0174): the project decides, or the
/// language of the packs that share `.h`.
pub const HEADER_LANGUAGE_CHOICES: [&str; 3] = ["auto", "c", "cpp"];
/// Most entries of a list the UI saves.
/// Fixed limit (ADR 0221): bounds what the UI may store.
pub const UI_LIST_MAX_ENTRIES: usize = 200;
/// Longest entry of a list the UI saves, in characters.
/// Fixed limit (ADR 0221): bounds what the UI may store.
pub const UI_LIST_MAX_ENTRY_CHARS: usize = 200;
/// The tables the UI may save that the running program reads when it starts.
pub const UI_EDIT_START_TABLES: [&str; 11] = [
    "metrics",
    "budgets",
    "mcp",
    "snapshots",
    "scans",
    "watcher",
    "annotations",
    "graph",
    "compare",
    "explain",
    "keys",
];

/// The numbers of the table `level2` that the UI may save (ADR 0167); each run of level 2 reads them
/// again, so they count from the next scan. The switch `level2.enabled` and the two pauses protect the
/// owner from running project code and stay in the configuration file; the configuration caps every
/// number here (`MAX_*_LIMIT`).
pub const UI_EDIT_LEVEL2_KEYS: [&str; 8] = [
    "level2.timeout_seconds",
    "level2.max_memory_mb",
    "level2.max_output_bytes",
    "level2.max_index_bytes",
    "level2.min_mapped",
    "level2.min_project_uses",
    "level2.min_language_share",
    "level2.max_created_symbols",
];

/// The number of level 2 runs at the same time (ADR 0167); the running program builds its gate
/// from it when it starts, so a saved value counts from the next start. It only limits load.
pub const UI_EDIT_LEVEL2_START_KEYS: [&str; 1] = ["level2.max_parallel_runs"];

/// Values the UI never changes although they are numbers in an editable table: they delete kept
/// data (dismissed alerts), so they stay with the configuration file (ADR 0118).
pub const UI_EDIT_LOCKED_KEYS: [&str; 8] = [
    // The AI explanation sends source text out; only its own command (ADR 0187) may change these.
    "explain.ai.enabled",
    "explain.ai.max_chars",
    "explain.ai.max_output_tokens",
    "explain.ai.timeout_seconds",
    "explain.ai.review_max_chars",
    "explain.ai.review_max_output_tokens",
    "explain.ai.review_timeout_seconds",
    "annotations.dismissed_retention_days",
];

/// The field of the answer of `rules` that counts the violations the held state does not have.
pub const NEW_VIOLATIONS: &str = "new";
/// Name of the file option of `similar`, reported when the file cannot be read.
pub const ARG_SIMILAR_FILE: &str = "file";

/// The folder of the log files inside the data folder (ADR 0115).
pub const LOG_DIR: &str = "logs";
/// The active log file inside [`LOG_DIR`]; older ones carry `.1`, `.2` and so on behind it.
pub const LOG_FILE: &str = "codeskimr.log";
/// The size at which the active log file is renamed and a new one starts.
/// Default, tunable (ADR 0221): the size at which the log rotates.
pub const LOG_FILE_MAX_BYTES: u64 = 10 * 1024 * 1024;
/// How many log files exist at most, the active one included.
pub const LOG_FILES_KEPT: u32 = 5;
/// How much of the end of the log file the UI can read at once.
pub const LOG_TAIL_BYTES: u64 = 512 * 1024;
/// The most lines one read of the log gives.
/// Fixed limit (ADR 0221): bounds what one read of the log returns.
pub const LOG_TAIL_MAX_LINES: usize = 2000;
/// How long a level other than the default stays; then the default counts again.
pub const LOG_LEVEL_HOLD: Duration = Duration::from_secs(24 * 60 * 60);
/// Permission bits of a log file on Unix: the owner only.
pub const LOG_FILE_MODE: u32 = 0o600;
/// Separates the name of the log file from the number of an old one: `codeskimr.log.1`.
pub const LOG_OLD_SEPARATOR: &str = ".";
/// Name of the thread that takes the default log level back.
pub const LOG_RESET_THREAD: &str = "log-level-reset";
/// The start of the targets (crate names) the chosen log level applies to. Libraries stay at the
/// default level, so that a level of Debug or Trace does not log their requests and headers.
pub const LOG_TARGET_PREFIX: &str = "codeskimr";
/// Permission bits of the folder of the log files on Unix: the owner only.
pub const LOG_DIR_MODE: u32 = 0o700;
/// The log levels the UI offers, from silent to everything.
pub const LOG_LEVELS: [tracing_subscriber::filter::LevelFilter; 5] = [
    tracing_subscriber::filter::LevelFilter::OFF,
    tracing_subscriber::filter::LevelFilter::WARN,
    tracing_subscriber::filter::LevelFilter::INFO,
    tracing_subscriber::filter::LevelFilter::DEBUG,
    tracing_subscriber::filter::LevelFilter::TRACE,
];

/// Most bytes read from `.abapgit.xml`; the file is a few hundred bytes long.
/// Fixed limit (ADR 0221): a file that is read whole must stay small.
pub const ABAPGIT_CONFIG_MAX_BYTES: u64 = 65_536;
/// Most `package.devc.xml` files the explorer reads for the descriptions of the packages.
/// Fixed limit (ADR 0221): bounds the cost of the package read.
pub const ABAPGIT_PACKAGE_FILES_MAX: usize = 5_000;

/// Name of the thread that writes the job of a scan of this process into the register (ADR 0120).
pub const JOB_MIRROR_THREAD_NAME: &str = "job-mirror";
/// Name of the thread that reads the jobs of other processes from the register (ADR 0120).
pub const JOB_WATCH_THREAD_NAME: &str = "job-watch";
/// How often at most the progress of a running scan is written into the register.
/// Fixed time (ADR 0221): internal timing of the job register.
pub const JOB_WRITE_INTERVAL: Duration = Duration::from_millis(500);
/// How often a running scan reports that it is alive, even without progress.
pub const JOB_HEARTBEAT: Duration = Duration::from_secs(2);
/// How often the server reads the register while a scan of another process runs.
/// Fixed time (ADR 0221): internal timing of the job register.
pub const JOB_POLL: Duration = Duration::from_secs(2);
/// How many times longer the server waits between two reads while no scan of another process
/// runs (ADR 0120, addendum): a console scan then shows up after at most this many polls.
/// Fixed time (ADR 0221): internal timing of the job register.
pub const JOB_POLL_IDLE_FACTOR: u32 = 5;
/// How the debug output names the job register that `RunningScans` reads on demand.
pub const REGISTER_HANDLE_NAME: &str = "RegisterHandle";
/// Separator between the time and the process in the owner token of a process.
pub const JOB_OWNER_SEPARATOR: char = '-';
/// Log event: the register could not be written; the scan goes on without a row.
pub const LOG_JOB_REGISTER_FAILED: &str = "job_register_failed";

/// Name of the thread that runs a sign-in with the device flow that the UI started (ADR 0124).
pub const LOGIN_THREAD_NAME: &str = "device-login";
/// How many sign-ins may wait for their approval at the same time.
/// Fixed limit (ADR 0221): bounds the sign-ins that wait at the same time.
pub const LOGIN_MAX_ACTIVE: usize = 4;
/// How long a start waits for the platform to answer with the code. A little more than the
/// request timeout of the flow, so a slow platform ends in its own error first.
/// Fixed limit (ADR 0221): a start must not wait without end for the platform.
pub const LOGIN_ANNOUNCE_TIMEOUT: Duration = Duration::from_secs(45);
/// Log event: a sign-in started from the UI ended. Carries the name and the outcome, never a token.
pub const LOG_LOGIN_ENDED: &str = "device_login_ended";
/// Outcome word in the log event of a sign-in that stored its token.
pub const LOG_LOGIN_OUTCOME_DONE: &str = "done";
/// Outcome word in the log event of a sign-in that failed.
pub const LOG_LOGIN_OUTCOME_FAILED: &str = "failed";

/// The key that marks an `OpenAPI` 3 document.
pub const SUGGEST_KEY_OPENAPI: &str = "openapi";
/// The key that marks a Swagger 2 document.
pub const SUGGEST_KEY_SWAGGER: &str = "swagger";
/// The table of the paths of the interface.
pub const SUGGEST_KEY_PATHS: &str = "paths";
/// The name of an operation that a client or a server is generated from.
pub const SUGGEST_KEY_OPERATION_ID: &str = "operationId";
/// The methods an operation can have; other keys of a path (`parameters`, `summary`) are no
/// operations.
pub const SUGGEST_METHODS: [&str; 8] = [
    "get", "put", "post", "delete", "options", "head", "patch", "trace",
];
/// The start of the name of every suggested rule.
pub const SUGGEST_NAME_PREFIX: &str = "openapi-";
/// Between the method and the path in the contract of a draft.
pub const SUGGEST_CONTRACT_SEPARATOR: &str = " ";
/// Matches the symbol whose name ends with the operation, whatever its namespace.
pub const SUGGEST_SYMBOL_PREFIX: &str = "*.";
/// Folders that never hold the interface of the project itself.
pub const SUGGEST_SKIPPED_FOLDERS: [&str; 7] = [
    ".git",
    ".claude",
    "node_modules",
    "target",
    "dist",
    "build",
    "vendor",
];
/// How deep below the project folder interface files are looked for.
/// Fixed limit (ADR 0221): bounds the cost of a search in the project folder.
pub const SUGGEST_MAX_DEPTH: usize = 6;
/// The most folder entries one search reads.
/// Fixed limit (ADR 0221): bounds the cost of a search in the project folder.
pub const SUGGEST_MAX_ENTRIES: usize = 50_000;
/// The largest interface file that is read, in bytes.
/// Fixed limit (ADR 0221): a file that is read whole must stay small.
pub const SUGGEST_MAX_FILE_BYTES: u64 = 8 * 1024 * 1024;
/// The most interface files one search returns.
/// Fixed limit (ADR 0221): bounds what one search returns.
pub const SUGGEST_MAX_FILES: usize = 20;
/// A file name that starts like this (in lower case) and ends like one of `SUGGEST_NAME_ENDS` may
/// be an interface.
pub const SUGGEST_NAME_STARTS: [&str; 2] = ["openapi", "swagger"];
/// The endings of the `OpenAPI` files that are read (JSON and YAML, ADR 0132).
pub const SUGGEST_NAME_ENDS: [&str; 3] = [".json", ".yaml", ".yml"];
/// The endings of the `OpenAPI` files that are YAML.
pub const SUGGEST_YAML_ENDS: [&str; 2] = [".yaml", ".yml"];
/// The most nodes the reader of a YAML file builds; an alias counts as the size of its target, so
/// a file of nested aliases is refused before anything is copied (ADR 0132).
/// Fixed limit (ADR 0221): bounds the memory for untrusted YAML.
pub const SUGGEST_YAML_MAX_NODES: usize = 200_000;
/// The deepest nesting of lists and maps in a YAML file that is read; a deeper file is refused.
/// Fixed limit (ADR 0221): bounds the nesting of untrusted YAML.
pub const SUGGEST_YAML_MAX_DEPTH: usize = 64;
/// Between the folders of a relative path in the answer.
pub const SUGGEST_PATH_SEPARATOR: &str = "/";
/// The ending of the files that hold the interface of a gRPC service.
pub const SUGGEST_PROTO_END: &str = ".proto";
/// The start of the name of every rule suggested from a `.proto` file.
pub const SUGGEST_PROTO_NAME_PREFIX: &str = "proto-";
/// The word that opens a service in a `.proto` file.
pub const SUGGEST_PROTO_SERVICE: &str = "service";
/// The word that opens a call of a service in a `.proto` file.
pub const SUGGEST_PROTO_RPC: &str = "rpc";
/// Between the service and the call in the contract of a `.proto` draft.
pub const SUGGEST_PROTO_SEPARATOR: &str = "/";
/// Between the service and the call in the name of a `.proto` draft.
pub const SUGGEST_PROTO_NAME_JOIN: &str = ".";
/// Starts a comment that runs to the end of the line.
pub const SUGGEST_LINE_COMMENT: &str = "//";
/// Starts a block comment.
pub const SUGGEST_BLOCK_OPEN: &str = "/*";
/// Ends a block comment.
pub const SUGGEST_BLOCK_CLOSE: &str = "*/";
/// Ends a line.
pub const SUGGEST_NEWLINE: &str = "\n";
/// The characters a text in quotes starts and ends with.
pub const SUGGEST_QUOTES: [char; 2] = ['"', '\''];
/// Opens a block.
pub const SUGGEST_OPEN: char = '{';
/// Closes a block.
pub const SUGGEST_CLOSE: char = '}';
/// Characters besides letters and digits that a name may hold.
pub const SUGGEST_WORD_EXTRA: [char; 2] = ['_', '.'];

/// How one language writes the route of a method in an attribute or decorator (ADR 0130).
pub struct RouteShape {
    /// Ending of the file names of the language.
    pub extension: &'static str,
    /// The language as the language pack names it.
    pub language: &'static str,
    /// What an attribute line starts with.
    pub marker: &'static str,
    /// Written before the method in the name of the attribute (`Http` in `HttpGet`).
    pub strip_prefix: &'static str,
    /// Written after the method in the name of the attribute (`Mapping` in `GetMapping`).
    pub strip_suffix: &'static str,
    /// Keywords right before the name of the declaration; none means the word in front of `(`.
    pub declares: &'static [&'static str],
}

/// The route attributes that are read, one entry per language.
pub const ROUTE_SHAPES: [RouteShape; 5] = [
    RouteShape {
        extension: ".cs",
        language: "csharp",
        marker: "[",
        strip_prefix: "Http",
        strip_suffix: "",
        declares: &[],
    },
    RouteShape {
        extension: ".java",
        language: "java",
        marker: "@",
        strip_prefix: "",
        strip_suffix: "Mapping",
        declares: &[],
    },
    RouteShape {
        extension: ".kt",
        language: "kotlin",
        marker: "@",
        strip_prefix: "",
        strip_suffix: "Mapping",
        declares: &["fun"],
    },
    RouteShape {
        extension: ".rs",
        language: "rust",
        marker: "#[",
        strip_prefix: "",
        strip_suffix: "",
        declares: &["fn"],
    },
    RouteShape {
        extension: ".py",
        language: "python",
        marker: "@",
        strip_prefix: "",
        strip_suffix: "",
        declares: &["def"],
    },
];
/// The HTTP methods that an attribute may name, in lower case.
pub const SUGGEST_HTTP_METHODS: [&str; 5] = ["get", "post", "put", "delete", "patch"];
/// The start of the name of a rule drafted from an attribute.
pub const SUGGEST_ATTR_NAME_PREFIX: &str = "attr-";
/// Joins the parts of the name of a rule drafted from an attribute.
pub const SUGGEST_ATTR_NAME_JOIN: &str = "-";
/// Opens the arguments of an attribute or the parameters of a declaration.
pub const SUGGEST_ARGS_OPEN: char = '(';
/// Separates the qualifier from the name of an attribute (`app.get`).
pub const SUGGEST_QUALIFIER: char = '.';
/// Besides letters and digits, what a name may contain.
pub const SUGGEST_IDENT_EXTRA: char = '_';
/// What a comment line between an attribute and its declaration starts with.
pub const SUGGEST_COMMENT_STARTS: [&str; 4] = ["//", "#", "/*", "*"];
/// At most this many source files are read for one question.
/// Fixed limit (ADR 0221): bounds the cost of one question.
pub const SUGGEST_CODE_MAX_FILES: usize = 200;
/// Source files above this size are skipped.
/// Fixed limit (ADR 0221): a file that is read whole must stay small.
pub const SUGGEST_CODE_MAX_BYTES: u64 = 512 * 1024;

/// Name of the thread that writes the MCP call log (ADR 0131).
pub const MCP_LOG_THREAD_NAME: &str = "mcp-log";
/// The queue between the calls and the writer of the MCP log: a full queue drops the row.
pub const MCP_LOG_QUEUE: usize = 256;
/// The writer waits this long for a lock of the catalog, in milliseconds; then the rows are dropped.
/// Fixed time (ADR 0221): internal timing of the MCP log writer.
pub const MCP_LOG_BUSY_MS: u64 = 50;
/// The writer takes at most this many rows into one transaction.
pub const MCP_LOG_BATCH: usize = 64;
/// The rows that wait for a locked catalog; a row beyond this is dropped. A row is at most a few
/// KB (parameters up to 4 KB, three text fields up to `MCP_LOG_FIELD_MAX`), so the backlog holds
/// about 10 MB at most.
/// Fixed limit (ADR 0221): bounds the memory of the MCP log writer.
pub const MCP_LOG_BACKLOG_MAX: usize = 2_000;
/// The writer waits this long before it tries a batch again.
/// Fixed time (ADR 0221): internal timing of the MCP log writer.
pub const MCP_LOG_RETRY_PAUSE: Duration = Duration::from_millis(250);
/// The writer forgets old rows at most this often.
/// Fixed time (ADR 0221): internal timing of the MCP log writer.
pub const MCP_LOG_PRUNE_INTERVAL: Duration = Duration::from_secs(60);
/// A failure of the MCP log is logged at most this often.
/// Fixed time (ADR 0221): internal timing of the MCP log writer.
pub const MCP_LOG_WARN_INTERVAL: Duration = Duration::from_secs(60);
/// A process reads the switch of MCP at most this often.
pub const MCP_SWITCH_CACHE: Duration = Duration::from_secs(1);
/// Log event: rows of the MCP log could not be written and were dropped.
pub const LOG_MCP_LOG_DROPPED: &str = "mcp_log_dropped";
/// Log event: the switch of MCP could not be read; the last value stays.
pub const LOG_MCP_SWITCH_UNREAD: &str = "mcp_switch_unread";

/// The longest text of the client, the tool or the symbol of a call in the log, in bytes: a row of
/// the log has a bounded size (ADR 0131).
/// Fixed limit (ADR 0221): bounds text that a client sends.
pub const MCP_LOG_FIELD_MAX: usize = 256;

/// Name of the thread that reads the switch of MCP.
pub const MCP_SWITCH_THREAD_NAME: &str = "codeskimr-mcp-switch";

/// Added to the name of the baseline file for the neighbour it is written to first (ADR 0142).
pub const BASELINE_NEIGHBOUR_SUFFIX: &str = ".new";

/// The environment variable that lists the folders where programs are searched.
pub const PATH_VARIABLE: &str = "PATH";

/// The name of Docker in the lines of `codeskimr level2 container`.
pub const ENGINE_NAME_DOCKER: &str = "docker";
/// The name of Podman in the lines of `codeskimr level2 container`.
pub const ENGINE_NAME_PODMAN: &str = "podman";

/// File in the data folder that held the kept answers of the AI explanation before ADR 0212.
pub const EXPLAIN_AI_CACHE_FILE: &str = "explain-ai-cache.json";
/// Ending of the file a content is written to before it replaces the real one.
pub const TEMP_SUFFIX: &str = ".tmp";
/// Separator in the name of that file.
pub const TEMP_SEPARATOR: &str = ".";

/// How long an answer about the freshness of a project folder may be handed out again, in
/// seconds: a chain of tool calls reads the folder once, not once per call (ADR 0232).
pub const FRESHNESS_REUSE_SECONDS: u64 = 2;

/// Between the name of a main project and the name of its sub project (`main/sub`, ADR 0256).
pub const SUB_PROJECT_NAME_SEPARATOR: char = '/';

/// Between the parts of a path relative to a project folder (a sub path, ADR 0256).
pub const PROJECT_PATH_SEPARATOR: char = '/';

/// The name of `ProjectRoots` in its `Debug` output.
pub(crate) const DEBUG_NAME: &str = "ProjectRoots";

/// The field of the clones in the `Debug` output of `ProjectRoots`.
pub(crate) const DEBUG_CLONES: &str = "clones";

/// The field that tells whether sub projects are known, in the `Debug` output of `ProjectRoots`.
pub(crate) const DEBUG_GROUPS: &str = "with_groups";

/// The name of the field with the folder of the local project files in the `Debug` output.
pub(crate) const DEBUG_FILES: &str = "files";
/// Between the two symbols of a violation of an architecture rule in the message of a finding.
pub const RULE_ARROW: &str = " -> ";

/// The most characters of a branch or tag name of a scan that are kept; secrets are masked before
/// the name is cut, so that none is cut in half (ADR 0263).
/// Fixed limit (ADR 0221): bounds a name from a foreign repository.
pub(crate) const MAX_REF_LABEL_CHARS: usize = 200;

/// The most characters of a commit subject of the Git history that are kept; secrets are masked
/// before the subject is cut, so that none is cut in half (ADR 0263).
/// Fixed limit (ADR 0221): bounds a text from a foreign repository.
pub(crate) const MAX_GIT_SUBJECT_CHARS: usize = 200;

/// The most characters of a file path of the Git history that are kept (masked first, as above).
/// Fixed limit (ADR 0221): bounds a text from a foreign repository.
pub(crate) const MAX_GIT_PATH_CHARS: usize = 500;

/// How many characters the adapter of the Git history reads beyond what the app keeps of a
/// subject or a path, at least. The adapter cuts at its limit and may leave the fragment of a
/// token there that the masking does not recognise; the margin is above the length of any token,
/// so the fragment lies beyond what is kept (issue 2054).
/// Fixed limit (ADR 0221): bounds a text from a foreign repository.
pub(crate) const MIN_MASK_MARGIN_CHARS: usize = 1_000;

/// The name of the entry in the start list of the system: the value in the Windows `Run` key (ADR 0271).
#[cfg(windows)]
pub const AUTOSTART_NAME: &str = "CodeSkimr";
/// The flag the system passes at login: tray icon, no browser (ADR 0271).
#[cfg(any(windows, target_os = "macos", test))]
pub const AUTOSTART_FLAG: &str = "--autostart";
/// The registry key of the programs that start with the login of the user (Windows).
#[cfg(windows)]
pub const AUTOSTART_RUN_KEY: &str = r"HKCU\Software\Microsoft\Windows\CurrentVersion\Run";
/// Environment variable with the Windows folder, from which the path of `reg.exe` is built so that
/// no program of the same name in another folder is started.
#[cfg(windows)]
pub const AUTOSTART_WINDOWS_ENV: &str = "SystemRoot";
/// The folder and the name of the registry tool, below the Windows folder.
#[cfg(any(windows, test))]
pub const AUTOSTART_REG_PROGRAM: [&str; 2] = ["System32", "reg.exe"];
/// The words of `reg.exe` that the entry uses: the three actions, the option that names the value,
/// the options of its type and data, and the one that overwrites without asking.
#[cfg(windows)]
pub const AUTOSTART_REG_QUERY: &str = "query";
/// See [`AUTOSTART_REG_QUERY`].
#[cfg(windows)]
pub const AUTOSTART_REG_ADD: &str = "add";
/// See [`AUTOSTART_REG_QUERY`].
#[cfg(windows)]
pub const AUTOSTART_REG_DELETE: &str = "delete";
/// See [`AUTOSTART_REG_QUERY`].
#[cfg(windows)]
pub const AUTOSTART_REG_VALUE: &str = "/v";
/// See [`AUTOSTART_REG_QUERY`]: type and data options of `reg add`.
#[cfg(windows)]
pub const AUTOSTART_REG_TYPE: [&str; 3] = ["/t", "REG_SZ", "/d"];
/// See [`AUTOSTART_REG_QUERY`].
#[cfg(windows)]
pub const AUTOSTART_REG_FORCE: &str = "/f";
/// The quotation mark of the command prompt form of a `reg add` value, and how one inside the value
/// is written.
#[cfg(windows)]
pub const AUTOSTART_QUOTE: [&str; 2] = ["\"", "\\\""];
/// The label of the macOS launch agent and the name of its file without the extension.
#[cfg(any(target_os = "macos", test))]
pub const AUTOSTART_LABEL: &str = "app.codeskimr.start";
/// The extension of a launch agent file.
#[cfg(any(target_os = "macos", test))]
pub const AUTOSTART_PLIST_EXTENSION: &str = "plist";
/// The folder of the launch agents of a user, below the home folder.
#[cfg(any(target_os = "macos", test))]
pub const AUTOSTART_AGENT_FOLDER: [&str; 2] = ["Library", "LaunchAgents"];
/// The environment variable with the home folder (macOS).
#[cfg(target_os = "macos")]
pub const AUTOSTART_HOME_ENV: &str = "HOME";

/// The version of the program, for the key of the check data of the files (ADR 0303).
pub const PROGRAM_VERSION: &str = env!("CARGO_PKG_VERSION");
/// Between the entries of a list in the key of the check data.
pub const CHECK_KEY_LIST_SEPARATOR: &str = "\u{1f}";

/// The name of the folder that makes a folder a Git repository.
pub const BASE_GIT_DIR: &str = ".git";
/// The separator of the sub path of a project below its repository, whatever the system uses.
pub const BASE_PATH_JOINER: &str = "/";
