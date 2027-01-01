//! Constants of the source adapter. Tunable values live in `config/default.toml`; what is here is
//! fixed by the formats the adapter speaks (paths, Git, hashing).

/// Separator of a `RelativePath`, independent of the operating system.
pub const RELATIVE_PATH_SEPARATOR: char = '/';
/// The dot in front of an extension, and inside one that holds more than one part (`module.css`).
pub const EXTENSION_DOT: char = '.';

/// Name of the Git metadata folder; it is never scanned.
pub const GIT_DIR_NAME: &str = ".git";

/// Read buffer size when hashing a file, in bytes.
/// Fixed limit (ADR 0221): internal buffer size, no user effect.
pub const HASH_BUFFER_BYTES: usize = 64 * 1024;

/// The file in `.git` that lists where the history of a shallow clone ends.
pub const SHALLOW_FILE_NAME: &str = "shallow";
/// The name beside it where the old content is written before it is renamed over the file.
pub const SHALLOW_RESTORE_NAME: &str = "shallow.restore";
/// Depth of a shallow clone: only the newest commit is needed.
pub const SHALLOW_CLONE_DEPTH: u32 = 1;

/// How often a running clone checks whether the scan was cancelled, in milliseconds.
/// Fixed time (ADR 0221): how fast a cancel is noticed.
pub const CANCEL_POLL_MS: u64 = 50;

/// The end of the name of the lock file that lies next to a clone folder.
pub const CLONE_LOCK_SUFFIX: &str = ".lock";

/// Prefix of a branch name in a full reference name.
pub const BRANCH_REF_PREFIX: &str = "refs/heads/";

/// Phrases in a transport error that show the remote asked for credentials (lower case).
pub const AUTH_FAILURE_HINTS: [&str; 4] = [
    "failed to obtain credentials",
    "could not obtain identity",
    "authentication failed",
    "permission denied (publickey",
];

/// Settings that every clone starts with: no prompt on the terminal. A server, an MCP session or a
/// scan in the background cannot answer a prompt and would hang (issue #58).
pub const CLONE_CONFIG_OVERRIDES: [&str; 1] = ["gitoxide.credentials.terminalPrompt=false"];

/// The connect timeout of an HTTP transport for the fetch of a base: 20 seconds (a gitoxide key in
/// milliseconds), so a host that does not answer ends the fetch then and not at the limit of the
/// whole fetch (issue #2520).
pub const BASE_FETCH_CONNECT_TIMEOUT: &str = "gitoxide.http.connectTimeout=20000";
/// The settings of the fetch of a base: the first of every clone and the connect timeout.
pub const BASE_FETCH_CONFIG_OVERRIDES: [&str; 2] =
    [CLONE_CONFIG_OVERRIDES[0], BASE_FETCH_CONNECT_TIMEOUT];

/// Phrase in a transport error for HTTP status 404 (lower case). `gix` has no variant for it, so
/// the text is the only sign; `tests/login.rs` fails if a `gix` update changes it.
pub const HTTP_NOT_FOUND_HINT: &str = "received http status 404";

/// Phrase in a fetch error that shows the requested branch does not exist (lower case).
pub const MISSING_BRANCH_HINT: &str = "didn't have any ref that matched";

/// Detail of the failure that is reported when a fetch was cancelled.
pub const CANCELLED_DETAIL: &str = "cancelled";

/// Prefix of the folders a clone is prepared in and the old copy is parked in.
pub const WORK_PREFIX: &str = ".work-";

/// Separator between the parts of a work folder name.
pub const WORK_SEPARATOR: char = '-';

/// How long nothing below a work folder may change before it counts as left behind by a crash. A
/// running clone keeps writing files below its folder; a day without a single change is no clone.
/// A parked copy counts as left behind when its fetch started this long ago.
/// Fixed time (ADR 0221): a day without change means a clone is left behind.
pub const WORK_FOLDER_MAX_AGE_SECS: u64 = 86_400;

/// Separator between the messages of an error chain.
pub const CHAIN_SEPARATOR: &str = ": ";

/// Text of the failure that stops a Git login when the secret store has no usable credential. The
/// reason itself travels as a coded error.
pub const NO_LOGIN_MESSAGE: &str = "no credential available";

/// Marker that separates the scheme of a URL from the host.
pub const URL_SCHEME_MARKER: &str = "://";

/// Precedes `LINE_END` in files with Windows line ends; it is not part of the line.
pub const CARRIAGE_RETURN: char = '\r';

/// Number of the first line of a file.
pub const FIRST_LINE: u32 = 1;

/// Marks a line of a plain-text requirement file as a comment.
pub const REQUIREMENT_COMMENT: char = '#';

/// Bytes in a kilobyte, for the size limit of key files.
pub const BYTES_PER_KB: u64 = 1024;

/// Extension of the configuration files whose keys are listed.
pub const CONFIG_EXTENSION: &str = "toml";

/// Extension of the translation files whose message ids are listed.
pub const FLUENT_EXTENSION: &str = "ftl";

/// Ends a line in the key files.
pub const LINE_END_CHAR: char = '\n';

/// Opens a TOML table header.
pub const TABLE_OPEN: char = '[';

/// Closes a TOML table header.
pub const TABLE_CLOSE: char = ']';

/// Starts a comment line in a TOML file.
pub const COMMENT_START: char = '#';

/// Separates a key from its value in TOML and Fluent.
pub const ASSIGNMENT: char = '=';

/// Quotes a TOML key.
pub const QUOTE: char = '"';

/// Joins a table name and a key to the dotted key path.
pub const KEY_SEPARATOR: &str = ".";

/// Characters besides letters and digits that a Fluent message id may contain.
pub const NAME_EXTRA: &str = "-_";

/// Opens an inline table in a TOML value.
pub const TABLE_VALUE_OPEN: char = '{';

/// Closes an inline table in a TOML value.
pub const TABLE_VALUE_CLOSE: char = '}';

/// Quotes a literal TOML string.
pub const SINGLE_QUOTE: char = '\'';

/// Opens and closes a TOML string over several lines.
pub const TRIPLE_QUOTE: &str = "\"\"\"";

/// Opens and closes a literal TOML string over several lines.
pub const TRIPLE_SINGLE_QUOTE: &str = "'''";

/// Escapes in a basic TOML string.
pub const BACKSLASH: char = '\\';

/// Characters besides letters and digits that a bare TOML key may contain, and the dot of a
/// dotted key.
pub const TOML_KEY_EXTRA: &str = "-_.";
/// Deepest folder level below the project root in which requirement files are looked for.
/// Fixed limit (ADR 0221): bounds the search for requirement files.
pub const REQUIREMENT_MAX_DEPTH: usize = 6;
/// Most requirement files of one name that are read.
/// Fixed limit (ADR 0221): bounds the search for requirement files.
pub const REQUIREMENT_MAX_FILES: usize = 32;
/// Most folders that are looked into when requirement files are searched.
/// Fixed limit (ADR 0221): bounds the search for requirement files.
pub const REQUIREMENT_MAX_FOLDERS: usize = 2000;
/// Folders that are not entered when requirement files are looked for: dependencies, build output
/// and virtual environments hold files of other projects.
pub const REQUIREMENT_SKIPPED_FOLDERS: &[&str] = &[
    ".git",
    ".claude",
    "node_modules",
    "target",
    "bin",
    "obj",
    "vendor",
    "dist",
    ".venv",
    "venv",
];
/// The characters of JSON that the tolerant reader of `global.json` looks at.
pub const JSON_QUOTE: char = '"';
/// Starts a comment (twice) or ends a block comment (after a star).
pub const JSON_SLASH: char = '/';
/// Opens or closes a block comment (next to a slash).
pub const JSON_STAR: char = '*';
/// Ends a line comment.
pub const JSON_NEWLINE: char = '\n';
/// Escapes the next character inside a string.
pub const JSON_ESCAPE: char = '\\';
/// Separates the members of an object or array.
pub const JSON_COMMA: char = ',';
/// What may follow a trailing comma.
pub const JSON_CLOSERS: [char; 2] = ['}', ']'];
/// Bytes read beyond the announced length of a file: one is enough to see that it grew.
pub const GROWTH_PROBE_BYTES: u64 = 1;

/// Name of the folder of the Git data that holds the objects.
pub const OBJECTS_DIR_NAME: &str = "objects";

/// Prefix of the references in which a clone keeps what it fetched from its remote.
pub const REMOTE_REF_PREFIX: &str = "refs/remotes/origin/";

/// Reflog message when an earlier clone is brought up to date.
pub const UPDATE_REFLOG_MESSAGE: &str = "codeskimr: update";

/// Detail of the failure when an earlier clone has no working tree.
pub const NO_WORKTREE_DETAIL: &str = "the clone has no working tree";

/// Detail of the failure when HEAD of an updated clone does not lead to the fetched commit.
pub const HEAD_MISMATCH_DETAIL: &str = "HEAD does not lead to the fetched commit";

/// Start of a refspec that may replace a reference that does not move forward (force-push).
pub const REFSPEC_FORCE: &str = "+";

/// Separator of source and destination in a refspec.
pub const REFSPEC_SEPARATOR: &str = ":";

/// Name of the folder with the pack files inside the Git data folder.
pub const PACK_DIR_NAME: &str = "pack";

/// File extension of a pack file.
pub const PACK_EXTENSION: &str = "pack";

/// Packs an updated clone may hold. Every update by fetch adds one, and the objects of earlier
/// commits stay in the older ones (issue #363); once the limit is reached the branch is cloned
/// again, which leaves one pack with the newest commit only.
/// Fixed limit (ADR 0221): bounds the packs a fetch leaves (issue #363).
pub const MAX_PACKS_BEFORE_RECLONE: usize = 20;

/// Detail of the reason when the pack limit made the update give way to a new clone.
pub const TOO_MANY_PACKS_DETAIL: &str = "the clone holds too many packs";

/// Name of the log field that carries why an update fell back to a new clone (issue #365).
pub const LOG_REASON: &str = "reason";

/// Name of the log field that carries the error code of a fallback.
pub const LOG_CODE: &str = "code";

/// A file with this byte is not text and is not searched for mentions of a name.
pub const BINARY_MARKER: u8 = 0;
/// Longest line text of a mention, in characters.
pub const MENTION_TEXT_CHARS: usize = 240;

/// A path part that stays where it is.
pub const CURRENT_PART: &str = ".";
/// A path part that leaves the folder.
pub const PARENT_PART: &str = "..";

/// Read buffer size when counting the lines of a file, in bytes.
/// Fixed limit (ADR 0221): internal buffer size, no user effect.
pub const BROWSE_BUFFER_BYTES: usize = 64 * 1024;

/// The byte that ends a line.
pub const LINE_BREAK: u8 = b'\n';

/// Start of a marker file name that stands for every name with the same ending (`*.csproj`).
pub const MARKER_SUFFIX_STAR: &str = "*";

/// Name of the folder inside the Git cache folder that holds probe clones (ADR 0256).
pub const PROBE_FOLDER_NAME: &str = ".probes";

/// Prefix of the folder of one probe clone; the start-up clean-up removes only entries with it.
pub const PROBE_PREFIX: &str = "probe-";

/// Rights of the folder of the probe clones: the owner only (Unix).
pub const PROBE_FOLDER_MODE: u32 = 0o700;

/// The time a probe clone may take, in seconds; the dialog gets an error after it.
pub const PROBE_TIME_LIMIT_SECS: u64 = 300;

/// The number of tree entries a probe clone may list; `--filter=blob:none` still brings all trees.
pub const PROBE_MAX_ENTRIES: usize = 2_000_000;

/// The number of entries (files and folders) the browse of a folder may visit, so that the dialog
/// of a huge or endless tree (a mount, a loop of mounts) fails instead of walking on.
pub const BROWSE_MAX_ENTRIES: usize = 2_000_000;

/// The deepest folder nesting a probe walks into.
pub const PROBE_MAX_DEPTH: usize = 64;

/// Detail text of a probe clone that went over a limit.
pub const PROBE_LIMIT_DETAIL: &str = "the repository is larger than a probe clone may read";

/// Detail text of a probe clone that took too long.
pub const PROBE_TIMEOUT_DETAIL: &str = "the probe clone took longer than the time limit";

/// How many times the size limit of a scan the probe clone may hold on disk, and the contents of
/// all files of the commit may add up to: a repository holds more than its code, and the Git data
/// is packed, so the folder stays below the plain size.
pub const PROBE_SIZE_FACTOR: u64 = 4;

/// The path prefix of the root of a repository tree.
pub const PROBE_ROOT_PREFIX: &str = "";

/// The log reason when a probe clone could not be removed.
pub const PROBE_REMOVE_FAILED: &str = "a probe clone could not be removed";

/// Name of the file that lists the object stores a repository borrows from. A repository that has
/// one is not read: it could lead out of the folder (blueprint S-07).
pub const ALTERNATES_FILE: &str = "objects/info/alternates";

/// Name of the file that makes a folder a linked worktree of another repository. A repository that
/// has one is not read: its objects and refs lie elsewhere (blueprint S-07).
pub const COMMONDIR_FILE: &str = "commondir";

/// What must be a real file and not a link inside `.git` for the repository to be read.
pub const GIT_PLAIN_FILES: [&str; 1] = ["HEAD"];

/// What may be there, but then must be a real file and not a link inside `.git`.
pub const GIT_OPTIONAL_PLAIN_FILES: [&str; 1] = ["packed-refs"];

/// What must be a real folder and not a link inside `.git` for the repository to be read.
pub const GIT_PLAIN_FOLDERS: [&str; 4] = ["refs", "objects", "objects/pack", "objects/info"];

/// How many tags are looked at when the tag of a commit is searched (blueprint S-07).
/// Fixed limit (ADR 0221): bounds the work on a repository with a hostile number of tags.
pub const MAX_TAGS_READ: usize = 20_000;

/// The largest tag object that is read, in bytes; a bigger one is skipped (blueprint S-07).
/// Fixed limit (ADR 0221): bounds what a hostile repository makes the reader inflate.
pub const MAX_TAG_OBJECT_BYTES: u64 = 64 * 1024;

/// How many tag objects may point at each other before the chain is given up (blueprint S-07).
/// Fixed limit (ADR 0221): bounds a chain of tags that point at tags.
pub const MAX_PEEL_DEPTH: usize = 8;

/// The deepest delta chain of a packed object that is read (blueprint S-07). Git itself writes
/// chains of at most 50.
/// Fixed limit (ADR 0221): bounds the work a hostile pack makes the reader do.
pub const MAX_DELTA_CHAIN: u32 = 50;

/// The character that separates the names of a path; a cut text is shortened back to it or to a
/// blank.
pub const WORD_PATH_SEPARATOR: char = '/';

/// The configuration override that switches replacement refs off (`refs/replace/<hash>`).
pub const USE_REPLACE_REFS_OFF: &str = "core.useReplaceRefs=false";

/// The configuration override that sets the largest single allocation `gix` may make while it
/// inflates an object of a pack or a loose object: 16 MiB, in bytes (blueprint S-07). The size of
/// the result and the length of the delta chain are checked from the header, but the base objects
/// of a chain are not: a pack with a huge base and a tiny delta (pack bomb) passes both checks.
/// This limit makes the decoder refuse it.
/// Fixed limit (ADR 0221): bounds the memory and the time a hostile pack makes the reader use.
pub const ALLOCATION_LIMIT_OVERRIDE: &str = "gitoxide.objects.allocLimit=16777216";

/// How long the search of the tag of a commit may take, in milliseconds (blueprint S-07). When the
/// time is over the scan has no tag; it is never held up.
/// Fixed time (ADR 0221): bounds the work on a repository that is slow or hostile.
pub const MAX_TAG_SEARCH_MS: u64 = 2_000;

/// The most characters of a branch or tag name the adapter keeps; the app masks secrets in it and
/// cuts it to its own length afterwards, so that a secret is never cut in half (ADR 0263).
/// Fixed limit (ADR 0221): bounds a name from a foreign repository.
pub const MAX_LABEL_READ_CHARS: usize = 1_000;

/// The most commits of the history that are read at one time (ADR 0263, blueprint S-07).
/// Fixed limit (ADR 0221): bounds a repository with a hostile number of commits.
pub const MAX_HISTORY_COMMITS: usize = 100_000;

/// How long the reading of the history may take, in milliseconds (blueprint S-07). When the time
/// is over, what has been read so far is kept, the older rest is missing and the result says so
/// (`HistoryEnd::Truncated`). Where the history is cut depends on the load of the machine and on
/// the commits that came since, so a later run may reach further or less far.
/// Fixed time (ADR 0221): bounds the work on a repository that is slow or hostile.
pub const MAX_HISTORY_MS: u64 = 60_000;

/// The largest commit object that is read, in bytes; a bigger one ends the reading (blueprint S-07).
/// Fixed limit (ADR 0221): bounds what a hostile repository makes the reader inflate.
pub const MAX_COMMIT_OBJECT_BYTES: u64 = 256 * 1024;

/// The largest tree object that is read for the files of a commit, in bytes; a commit whose tree
/// is bigger lists no files (blueprint S-07). The trees inside a tree are read by `gix` and not
/// checked one by one; the comparison stops after `MAX_COMMIT_PATHS` changes (residual risk).
/// Fixed limit (ADR 0221): bounds what a hostile repository makes the reader inflate.
pub const MAX_TREE_OBJECT_BYTES: u64 = 4 * 1024 * 1024;

/// A commit that changed more files than this has no file list: it is a merge of a vendor folder,
/// a mass rename or a reformat, and says nothing about what belongs together (ADR 0263). The
/// comparison of the trees stops at the first change over the limit.
/// Fixed limit (ADR 0221): bounds the work and the memory one commit takes.
pub const MAX_COMMIT_PATHS: usize = 30;

/// How many commits are handed over at a time, so that the memory does not grow with the history.
/// Fixed limit (ADR 0221).
pub const HISTORY_BATCH: usize = 500;

/// The most characters of a commit subject the adapter keeps. The caller masks secrets in it
/// first and cuts it to its own length afterwards, so that a secret is never cut in half. The
/// cut of the adapter may leave the fragment of a token at its edge, which the masking no longer
/// recognises; the caller keeps far fewer characters, with a margin of at least
/// `MIN_MASK_MARGIN_CHARS` (ADR 0263, issue 2054), so that no fragment reaches what it keeps.
/// Fixed limit (ADR 0221): bounds a text from a foreign repository.
pub const MAX_HISTORY_SUBJECT_READ_CHARS: usize = 2_000;

/// The most characters of a path the adapter keeps (see `MAX_HISTORY_SUBJECT_READ_CHARS`).
/// Fixed limit (ADR 0221): bounds a text from a foreign repository.
pub const MAX_HISTORY_PATH_CHARS: usize = 1_500;

/// The most characters of an author name or address the adapter keeps.
/// Fixed limit (ADR 0221): bounds a text from a foreign repository.
pub const MAX_AUTHOR_READ_CHARS: usize = 320;

/// Characters that change how a text is drawn but are not control characters, so that a name
/// could show something it does not hold: zero width and direction marks, embeddings, isolates
/// and the byte order mark. They are removed from a name.
pub const FORMAT_CHARACTERS: [std::ops::RangeInclusive<char>; 11] = [
    '\u{00AD}'..='\u{00AD}',
    '\u{180E}'..='\u{180E}',
    '\u{200B}'..='\u{200F}',
    '\u{2028}'..='\u{2029}',
    '\u{2060}'..='\u{2064}',
    '\u{206A}'..='\u{206F}',
    '\u{E0000}'..='\u{E007F}',
    '\u{202A}'..='\u{202E}',
    '\u{2066}'..='\u{2069}',
    '\u{FEFF}'..='\u{FEFF}',
    '\u{FFF9}'..='\u{FFFB}',
];

/// The largest file, before or after a commit, whose lines are compared for the lines the commit
/// changed, in bytes; a bigger one counts as changed with no line known (blueprint S-07).
/// Fixed limit (ADR 0221): bounds the memory and the time that one file of a commit takes.
pub const MAX_DIFF_BLOB_BYTES: u64 = 256 * 1024;
/// The most bytes of blobs, before and after together, that are compared for the lines of one
/// commit; the files that follow count as changed with no line known (blueprint S-07).
/// Fixed limit (ADR 0221): the comparison grows faster than the size of a file, and one commit
/// must not use up the time limit of the whole reading.
pub const MAX_DIFF_COMMIT_BYTES: u64 = 1024 * 1024;
/// The most milliseconds the comparison of the lines of one commit may start new work.
/// Fixed limit (ADR 0221): see `MAX_DIFF_COMMIT_BYTES`.
pub const MAX_DIFF_COMMIT_MS: u64 = 2_000;
/// About the most milliseconds the comparison of the two trees of one commit may take (checked at
/// each change found); past it the commit lists no file, as for a commit of too many files (blueprint S-07). Fixed limit: one
/// commit with huge trees must not use up the time limit of the whole reading.
pub const MAX_TREE_COMPARE_MS: u64 = 2_000;
/// How many bytes at the start of a file are searched for a zero byte, which marks it as binary.
pub const BINARY_PROBE_BYTES: usize = 8000;

/// How long the blame of one file may take, in milliseconds (ADR 0263 addendum, blueprint S-07).
/// When the time is over the file has no blame and the screen says so; a wrong value is never
/// shown. The check runs at every object that is read, so a slow disk or a long history ends it.
/// Fixed time (ADR 0221): bounds the work on a repository that is slow or hostile.
pub const MAX_BLAME_MS: u64 = 10_000;

/// The largest object (a file in one version) that the blame reads, in bytes. A bigger one ends the
/// blame of the file as too big.
/// Fixed limit (ADR 0221): bounds what a hostile repository makes the blame inflate.
pub const MAX_BLAME_OBJECT_BYTES: u64 = 1024 * 1024;

/// The names that mark an author as a bot, compared in lower case with the name and the part of
/// the address before the `@`; a name that ends in `[bot]` is a bot as well (ADR 0263, point 8).
pub const BOT_NAMES: [&str; 3] = ["dependabot", "renovate", "github-actions"];

/// The ending of the name of an app that acts as a bot on GitHub.
pub const BOT_SUFFIX: &str = "[bot]";

/// The name of the file that merges the authors of a repository.
pub const MAILMAP_FILE: &str = ".mailmap";

/// The largest `.mailmap` that is read, in bytes; a bigger file is read up to this size only.
/// Fixed limit (ADR 0221): bounds what a hostile repository makes the blame read.
pub const MAX_MAILMAP_BYTES: u64 = 256 * 1024;

/// The name of the folder of the objects that holds the files of the commit graph.
pub const OBJECTS_INFO_DIR: &str = "info";

/// The name of the commit graph file and of the folder of its chain, in `OBJECTS_INFO_DIR`.
pub const COMMIT_GRAPH_NAMES: [&str; 2] = ["commit-graph", "commit-graphs"];

/// The largest commit graph (the file, or all files of the chain) that the blame loads, in bytes;
/// a bigger one is left out, which only makes the blame slower. Fixed limit (ADR 0221): the graph
/// is read by the library outside the guarded object store.
pub const MAX_COMMIT_GRAPH_BYTES: u64 = 512 * 1024 * 1024;

/// The character that ends the user part of an address.
pub const EMAIL_AT: char = '@';

/// The most runs of lines a blame may have; more is too big (the library gives one run for each
/// change of author, so this is far above any real file).
/// Fixed limit (ADR 0221): bounds what the blame hands to the store.
pub const MAX_BLAME_HUNKS: usize = 50_000;

/// The most authors one blame names; the lines of the rest count for no person.
/// Fixed limit (ADR 0221): bounds the work of the store.
pub const MAX_BLAME_AUTHORS: usize = 500;

/// The longest path, in bytes, of a file of a base tree below its work folder (ADR 0305); the
/// old limit of Windows, so the tree can be read by every tool of every system.
pub const BASE_PATH_MAX_LEN: usize = 260;
/// The longest name, in bytes, of one file or folder of a base tree.
pub const BASE_NAME_MAX_BYTES: usize = 255;
/// Characters that no name of a base tree may hold: separators, the colon of an NTFS stream and
/// the characters Windows refuses in a name.
pub const BASE_FORBIDDEN_NAME_CHARS: &[char] = &['/', '\\', ':', '<', '>', '"', '|', '?', '*'];
/// The free disk space must be this many times the byte limit before the first byte is written.
pub const BASE_DISK_FACTOR: u64 = 2;
/// The rights of a folder of a base tree: the user only.
#[cfg(unix)]
pub const BASE_DIR_MODE: u32 = 0o700;
/// The rights of a file of a base tree: the user only.
#[cfg(unix)]
pub const BASE_FILE_MODE: u32 = 0o600;
/// The names that are no name of a file but a place in a folder.
pub const BASE_PLACE_NAMES: &[&str] = &[".", ".."];
/// Windows ignores these at the end of a name, so a name that ends with one is not written.
pub const BASE_TRAILING_CHARS: &[char] = &['.', ' '];
/// The place of the tags in the reference names of a clone.
pub const BASE_TAG_PREFIX: &str = "refs/tags/";
/// The places a branch is looked up, in this order: the clone's own, the remote's, and the one a
/// fetch of a base made (ADR 0305).
pub const BASE_BRANCH_PREFIXES: &[&str] = &[
    "refs/heads/",
    "refs/remotes/origin/",
    "refs/codeskimr/base/heads/",
];
/// The places a tag is looked up: the clone's own and the one a fetch of a base made.
pub const BASE_TAG_PREFIXES: &[&str] = &[BASE_TAG_PREFIX, "refs/codeskimr/base/tags/"];
/// The folder below `.git` that holds everything the fetches of a base wrote.
pub const BASE_REFS_DIR: &str = "refs/codeskimr/base";
/// How many references of the fetches of a base a clone keeps; the newest stay (issue #2519).
pub const BASE_REFS_KEEP: usize = 50;
/// Where the fetch of a base puts a tag, a branch and a commit; nothing else is ever written.
pub const BASE_FETCH_TAG_TARGET: &str = "refs/codeskimr/base/tags/";
/// See [`BASE_FETCH_TAG_TARGET`].
pub const BASE_FETCH_BRANCH_TARGET: &str = "refs/codeskimr/base/heads/";
/// See [`BASE_FETCH_TAG_TARGET`].
pub const BASE_FETCH_COMMIT_TARGET: &str = "refs/codeskimr/base/commits/";
/// The place of the branches on a remote.
pub const BASE_FETCH_BRANCH_SOURCE: &str = "refs/heads/";
/// Characters of a full object name: SHA-1 and SHA-256.
pub const BASE_FETCH_HASH_LENGTHS: [usize; 2] = [40, 64];

/// How often the fetch of a base looks at the time, the size and the cancel, in milliseconds.
pub const BASE_FETCH_POLL_MS: u64 = 200;
/// Milliseconds in a second.
pub const MILLIS_PER_SECOND: u64 = 1000;
/// What Git reports when the pattern of a fetch matches no reference of the remote.
pub const BASE_FETCH_NO_MATCH_HINT: &str = "None of the refspec(s)";

/// Where the tip of a followed branch is fetched to: below it, the id of the work and the name
/// of the branch (ADR 0315). No other reference is touched.
pub const WORK_FETCH_TARGET: &str = "refs/codeskimr/work/";
/// Separates the id of a work from the name of its branch in the target of a fetch.
pub const WORK_TARGET_SEPARATOR: &str = "/";
/// A name of a followed branch must not start with this character, so no tool reads it as an option.
pub const WORK_NAME_NO_START: char = '-';
/// The pattern of the listing of the branches of a remote (ADR 0315): it only selects what the
/// remote advertises, nothing is fetched and the target is never written.
pub const WORK_LIST_REFSPEC: &str = "+refs/heads/*:refs/codeskimr/work/list/*";
/// The deepest shallow fetch of a followed branch that the adapter allows, whatever the setting says.
pub const WORK_FETCH_DEPTH_CAP: u32 = 200;
