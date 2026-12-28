//! Fixed values of the command line: command and flag names, value placeholders, languages.

/// Name of the program in usage lines.
pub const BINARY_NAME: &str = codeskimr_shared::PROGRAM_NAME;
/// Version shown by `--version`.
pub const VERSION: &str = env!("CARGO_PKG_VERSION");

/// Sub-command that scans a source.
pub const COMMAND_SCAN: &str = "scan";
/// Sub-command that serves MCP over standard input and output.
pub const COMMAND_MCP: &str = "mcp";
/// Sub-command that starts the local server.
pub const COMMAND_SERVE: &str = "serve";
/// Sub-command that opens the UI in the browser.
pub const COMMAND_OPEN: &str = "open";
/// Flag of `open` that keeps the browser from starting.
pub const ARG_NO_BROWSER: &str = "no-browser";
/// Flag of `open` that prints the address with the one-time code (ADR 0088).
pub const ARG_PRINT_URL: &str = "print-url";

/// Flag of the bare start that keeps the program in the console window.
pub const ARG_CONSOLE: &str = "console";
/// Flag of the bare start that the system makes at login: no browser opens (ADR 0271).
pub const ARG_AUTOSTART: &str = "autostart";

/// Sub-command that exports a project.
pub const COMMAND_EXPORT: &str = "export";
/// Argument id of the project of `export`.
pub const ARG_EXPORT_PROJECT: &str = "export-project";
/// Placeholder shown for the project of `export`.
pub const VALUE_EXPORT_PROJECT: &str = "PROJECT";
/// Argument id and long flag of the HTML file of `export`.
pub const ARG_HTML: &str = "html";

/// Sub-command that allows or forbids level 2 for a project.
pub const COMMAND_LEVEL2: &str = "level2";
/// Sub-command of `level2` that allows the indexers.
pub const COMMAND_LEVEL2_CONFIRM: &str = "confirm";
/// Sub-command of `level2` that forbids them.
pub const COMMAND_LEVEL2_REVOKE: &str = "revoke";
/// Sub-command of `level2` that chooses the container engine of a project (ADR 0138).
pub const COMMAND_LEVEL2_CONTAINER: &str = "container";
/// Sub-command of `level2` that releases a root daemon for the containers of a project.
pub const COMMAND_LEVEL2_CONTAINER_ROOT: &str = "container-root";
/// Argument id of the engine of `level2 container`.
pub const ARG_LEVEL2_ENGINE: &str = "level2-engine";
/// Argument id and long flag of `level2 container-root` that takes the release back.
pub const ARG_LEVEL2_WITHDRAW: &str = "withdraw";
/// The engine names `level2 container` accepts; `none` forgets the choice.
pub const LEVEL2_ENGINE_VALUES: [&str; 3] = [LEVEL2_ENGINE_DOCKER, LEVEL2_ENGINE_PODMAN, "none"];
/// The name of Docker in `level2 container`.
pub const LEVEL2_ENGINE_DOCKER: &str = "docker";
/// The name of Podman in `level2 container`.
pub const LEVEL2_ENGINE_PODMAN: &str = "podman";
/// Argument id of the project of `level2`.
pub const ARG_LEVEL2_PROJECT: &str = "level2-project";
/// Flag of `level2 confirm` that marks a window the server opened for the page in the browser
/// (ADR 0071, decision 5). It changes what the window shows, never what it asks.
pub const ARG_LEVEL2_FROM_UI: &str = "from-ui";

/// Sub-command that manages credentials for Git sources.
pub const COMMAND_CREDENTIAL: &str = "credential";
/// Sub-command of `credential` that stores a credential.
pub const COMMAND_CREDENTIAL_SET: &str = "set";
/// Sub-command of `credential` that removes a credential.
pub const COMMAND_CREDENTIAL_DELETE: &str = "delete";
/// Sub-command of `credential` that signs in with the OAuth device flow.
pub const COMMAND_CREDENTIAL_LOGIN: &str = "login";
/// Argument id of the credential name.
pub const ARG_ID: &str = "id";
/// Placeholder shown for the credential name.
pub const VALUE_ID: &str = "ID";
/// Argument id and long flag of the user name of a credential.
pub const ARG_USER: &str = "user";
/// Placeholder shown for the user name.
pub const VALUE_USER: &str = "USER";
/// Argument id and long flag of the platform.
pub const ARG_PROVIDER: &str = "provider";
/// Placeholder shown for the platform.
pub const VALUE_PROVIDER: &str = "PROVIDER";
/// Value of `--provider` for GitHub.
pub const PROVIDER_GITHUB: &str = "github";
/// Value of `--provider` for GitLab.
pub const PROVIDER_GITLAB: &str = "gitlab";
/// Argument id and long flag of the OAuth application id.
pub const ARG_CLIENT_ID: &str = "client-id";
/// Placeholder shown for the OAuth application id.
pub const VALUE_CLIENT_ID: &str = "CLIENT-ID";
/// Argument id and long flag of the address of a self-managed installation.
pub const ARG_HOST: &str = "host";
/// Placeholder shown for the address of a self-managed installation.
pub const VALUE_HOST: &str = "URL";
/// Argument id and long flag of the credential of a Git source.
pub const ARG_CREDENTIAL: &str = "credential";
/// Argument id and long flag of the display name of a project (`scan --name`).
pub const ARG_NAME: &str = "name";
/// Placeholder shown for the display name.
pub const VALUE_NAME: &str = "NAME";

/// Sub-command that lists the error codes or explains one.
pub const COMMAND_CODES: &str = "codes";
/// Argument id of the code that `codes` explains.
pub const ARG_CODE: &str = "code";
/// Placeholder shown for the code that `codes` explains.
pub const VALUE_CODE: &str = "CODE";
/// Select keys of the Fluent message that explains a code.
pub const SELECT_YES: &str = "yes";
/// Select key of a code that cannot succeed on a retry.
pub const SELECT_NO: &str = "no";

/// Sub-command that checks the code against the code rules.
pub const COMMAND_CHECK: &str = "check";
/// Argument id of the paths of `check`.
pub const ARG_PATHS: &str = "paths";
/// Placeholder shown for a file or folder to check.
pub const VALUE_PATH: &str = "PATH";

/// Argument id and long flag of the source to scan.
pub const ARG_SOURCE: &str = "source";
/// Argument id and long flag of the Git branch.
pub const ARG_BRANCH: &str = "branch";
/// Argument id and long flag that writes the baseline of known convention findings (ADR 0142).
pub const ARG_UPDATE_BASELINE: &str = "update-baseline";
/// Argument id and long flag that also lists the known convention findings.
pub const ARG_INCLUDE_KNOWN: &str = "include-known";
/// Argument id and long flag that makes warnings fail the check too (ADR 0161).
pub const ARG_STRICT: &str = "strict";
/// Argument id and long flag of the JSON output switch.
pub const ARG_JSON: &str = "json";
/// Argument id and long flag of the output format of `check` (ADR 0159).
pub const ARG_FORMAT: &str = "format";
/// Placeholder shown for the format of `check`.
pub const VALUE_FORMAT: &str = "FORMAT";
/// The formats `check` knows, as written after `--format`.
pub const CHECK_FORMATS: [&str; 4] = [FORMAT_TEXT, FORMAT_JSON, FORMAT_MARKDOWN, FORMAT_SARIF];
/// `--format text`.
pub const FORMAT_TEXT: &str = "text";
/// `--format json`.
pub const FORMAT_JSON: &str = "json";
/// `--format markdown`.
pub const FORMAT_MARKDOWN: &str = "markdown";
/// `--format sarif`.
pub const FORMAT_SARIF: &str = "sarif";
/// Argument id and long flag of the watch mode switch.
pub const ARG_WATCH: &str = "watch";
/// Argument id and long flag of the project folder of `mcp`.
pub const ARG_PROJECT: &str = "project";
/// Sub-command that prints the texts that set an agent up (ADR 0248).
pub const COMMAND_AGENT_SETUP: &str = "agent-setup";
/// Sub-command that shows which MCP tools are on (ADR 0295).
pub const COMMAND_MCP_FUNCTIONS: &str = "mcp-functions";
/// Its only verb: it reads, a person sets the switches in the app.
pub const COMMAND_MCP_FUNCTIONS_GET: &str = "get";
/// Argument id and long flag of the tool profile of `codeskimr mcp` (ADR 0241).
pub const ARG_TOOLS: &str = "tools";
/// Value name of [`ARG_TOOLS`] in the help.
pub const VALUE_TOOLS: &str = "PROFILE";
/// The tool profile with the core tools only.
pub const TOOLS_CORE: &str = "core";
/// The tool profile with all tools, the default.
pub const TOOLS_ALL: &str = "all";
/// Argument id and long flag of the data folder.
pub const ARG_DATA_DIR: &str = "data-dir";
/// Argument id and long flag of the language pack folder.
pub const ARG_LANGUAGES: &str = "languages";
/// Argument id and long flag of the user configuration file.
pub const ARG_CONFIG: &str = "config";
/// Argument id and long flag of a setting override.
pub const ARG_SET: &str = "set";

/// Placeholder shown for a folder value.
pub const VALUE_DIR: &str = "DIR";
/// Placeholder shown for a file value.
pub const VALUE_FILE: &str = "FILE";
/// Placeholder shown for a Git branch.
pub const VALUE_BRANCH: &str = "BRANCH";
/// Placeholder shown for a setting override.
pub const VALUE_OVERRIDE: &str = "KEY=VALUE";
/// Placeholder shown for the source to scan.
pub const VALUE_SOURCE: &str = "PATH|GIT-URL";

/// Separates key and value in `--set key=value`.
pub const OVERRIDE_SEPARATOR: char = '=';
/// Start of a long flag on the command line.
pub const LONG_FLAG_PREFIX: &str = "--";

/// German, the second language of the texts.
pub const LANGUAGE_DE: &str = "de";
/// English, the default language of the texts.
pub const LANGUAGE_EN: &str = "en";

/// Number of decimals of the seconds in the scan summary.
pub const SECONDS_DECIMALS: i32 = 2;
/// Factor that moves `SECONDS_DECIMALS` decimals in front of the point.
pub const SECONDS_BASE: f64 = 10.0;

/// Name of the command that handles annotations.
pub const COMMAND_ANNOTATIONS: &str = "annotations";
/// Name of the command that handles alerts.
pub const COMMAND_ALERTS: &str = "alerts";
/// The command that shows the instructions for agents.
pub const COMMAND_INSTRUCTIONS: &str = "instructions";
/// The sub-command that shows one instruction.
pub const COMMAND_GET: &str = "get";
/// Sub-command of `annotations` and `alerts`: list.
pub const COMMAND_LIST: &str = "list";
/// Sub-command of `annotations`: add one.
pub const COMMAND_ADD: &str = "add";
/// Sub-command of `annotations`: change one.
pub const COMMAND_UPDATE: &str = "update";
/// Sub-command of `annotations`: delete one.
pub const COMMAND_REMOVE: &str = "remove";
/// Sub-command of `alerts`: dismiss one.
pub const COMMAND_DISMISS: &str = "dismiss";
/// Sub-command of `alerts`: dismiss all of a filter.
pub const COMMAND_DISMISS_ALL: &str = "dismiss-all";
/// Argument: the project, a number or the folder or Git URL it was scanned from.
pub const ARG_NOTE_PROJECT: &str = "note-project";
/// Value name of the project argument.
pub const VALUE_NOTE_PROJECT: &str = "PROJECT";
/// Argument: the id of an annotation.
pub const ARG_ANNOTATION: &str = "annotation";
/// Argument: the id of an alert.
pub const ARG_ALERT: &str = "alert";
/// Name of the argument with the id of an instruction.
pub const ARG_INSTRUCTION: &str = "instruction";
/// Value name of an id.
pub const VALUE_NUMBER: &str = "ID";
/// Option: the qualified name of a symbol.
pub const ARG_SYMBOL: &str = "symbol";
/// Value name of the symbol.
pub const VALUE_SYMBOL: &str = "NAME";
/// Option: the kind of a symbol.
pub const ARG_SYMBOL_KIND: &str = "symbol-kind";
/// Value name of the kind of a symbol.
pub const VALUE_SYMBOL_KIND: &str = "KIND";
/// Option: a parameter type of a symbol.
pub const ARG_PARAM: &str = "param";
/// Value name of a parameter type.
pub const VALUE_PARAM: &str = "TYPE";
/// Option: the kind of an annotation.
pub const ARG_KIND: &str = "kind";
/// Value name of the kind of an annotation.
pub const VALUE_KIND: &str = "KIND";
/// Option: the status of a task.
pub const ARG_STATUS: &str = "status";
/// Value name of a status.
pub const VALUE_STATUS: &str = "STATUS";
/// Option: the title of a task.
pub const ARG_TITLE: &str = "title";
/// Value name of a title.
pub const VALUE_TITLE: &str = "TITLE";
/// Option: the text of an annotation.
pub const ARG_TEXT: &str = "text";
/// Value name of a text.
pub const VALUE_TEXT: &str = "TEXT";
/// Option: the due date of a task.
pub const ARG_DUE: &str = "due";
/// Value name of the due date.
pub const VALUE_DUE: &str = "SECONDS";
/// Option: the assignee of a task.
pub const ARG_ASSIGNEE: &str = "assignee";
/// Value name of the assignee.
pub const VALUE_ASSIGNEE: &str = "NAME";
/// Flag: remove the text.
pub const ARG_CLEAR_TEXT: &str = "clear-text";
/// Flag: remove the due date.
pub const ARG_CLEAR_DUE: &str = "clear-due";
/// Flag: remove the assignee.
pub const ARG_CLEAR_ASSIGNEE: &str = "clear-assignee";
/// Option: rows to skip.
pub const ARG_OFFSET: &str = "offset";
/// Option: rows to return.
pub const ARG_ROWS: &str = "limit";
/// Value name of a row count.
pub const VALUE_ROWS: &str = "N";
/// Option: the state of an alert.
pub const ARG_STATE: &str = "state";
/// Value name of a state.
pub const VALUE_STATE: &str = "STATE";
/// Flag: the confirmation of `dismiss-all`.
pub const ARG_YES: &str = "yes";
/// The kinds of annotations the command line accepts.
pub const ANNOTATION_KINDS: [&str; 3] = ["critical", "note", "task"];
/// The statuses of a task the command line accepts.
pub const TASK_STATUSES: [&str; 3] = ["open", "in_progress", "done"];
/// The states of an alert the command line accepts.
pub const ALERT_STATES: [&str; 2] = ["open", "dismissed"];
/// The kinds of alerts the command line accepts.
pub const ALERT_KINDS: [&str; 3] = ["changed", "removed", "orphaned"];

/// Names of the Fluent arguments of the messages.
pub mod arg {
    /// `{ $contract }`: the contract of a bridge rule in words.
    pub const CONTRACT: &str = "contract";
    /// `{ $fromPath }`: the file of the consumer of a bridge link.
    pub const FROM_PATH: &str = "fromPath";
    /// `{ $toPath }`: the file of the provider of a bridge link.
    pub const TO_PATH: &str = "toPath";
    /// `{ $place }`: the folder or Git address of a project.
    pub const PLACE: &str = "place";
    /// `{ $branch }`: the Git branch of a project.
    pub const BRANCH: &str = "branch";
    /// `{ $engine }`: the container engine of a project, `docker` or `podman`.
    pub const ENGINE: &str = "engine";
    /// `{ $project }`: the project a message is about.
    pub const PROJECT: &str = "project";
    /// `{ $language }`: name of a language.
    pub const LANGUAGE: &str = "language";
    /// `{ $count }`: how many times something happened.
    pub const COUNT: &str = "count";
    /// `{ $from_layer }`: the layer of a function that breaks the layer rule.
    pub const FROM_LAYER: &str = "from_layer";
    /// `{ $to_layer }`: the layer that function must not use.
    pub const TO_LAYER: &str = "to_layer";
    /// `{ $stale }`: files that changed since the scan.
    pub const STALE: &str = "stale";
    /// `{ $reason }`: why level 2 was skipped, or why a symbol counts as unused.
    pub const REASON: &str = "reason";
    /// `{ $assessment }`: how much "no usage found" says about a symbol.
    pub const ASSESSMENT: &str = "assessment";
    /// `{ $new }`: the proposed new name, or how many violations are new.
    pub const NEW: &str = "new";
    /// `{ $date }`: the day the state of the rules was held.
    pub const DATE: &str = "date";
    /// `{ $entries }`: how many violations the held state has.
    pub const ENTRIES: &str = "entries";
    /// `{ $held }`: how many violations the held state has, or whether one is held.
    pub const HELD: &str = "held";
    /// `{ $resolved }`: how many held violations are gone.
    pub const RESOLVED: &str = "resolved";
    /// `{ $places }`: how many places a violation has.
    pub const PLACES: &str = "places";
    /// `{ $checked }`: how many certain references the rules judged.
    pub const CHECKED: &str = "checked";
    /// `{ $uncertain }`: how many references the rules left out as uncertain.
    pub const UNCERTAIN: &str = "uncertain";
    /// `{ $possible }`: how many pairs of symbols among them would break a rule.
    pub const POSSIBLE: &str = "possible";
    /// `{ $narrowed }`: how many places name several candidates of which one is allowed.
    pub const NARROWED: &str = "narrowed";
    /// `{ $rule }`: the id of a rule.
    pub const RULE: &str = "rule";
    /// `{ $chain }`: the way round a ring of modules.
    pub const CHAIN: &str = "chain";
    /// `{ $incoming }`: places in other modules that use a module.
    pub const INCOMING: &str = "incoming";
    /// `{ $outgoing }`: places in a module that use other modules.
    pub const OUTGOING: &str = "outgoing";
    /// `{ $kept }`: the scans a project holds now.
    pub const KEPT: &str = "kept";
    /// `{ $source }`: where the number of last scans comes from, as text.
    pub const SOURCE: &str = "source";
    /// `{ $max }`: the largest number of kept scans a project may be set to.
    pub const MAX: &str = "max";
    /// `{ $before }`: the size of a file before it was shrunk.
    pub const BEFORE: &str = "before";
    /// `{ $after }`: the size of a file after it was shrunk.
    pub const AFTER: &str = "after";
    /// `{ $whole }`: the part of a stability before the separator.
    pub const WHOLE: &str = "whole";
    /// `{ $hundredths }`: the two digits of a stability after the separator.
    pub const HUNDREDTHS: &str = "hundredths";
    /// `{ $stability }`: the stability of a module as text.
    pub const STABILITY: &str = "stability";
    /// `{ $layer }`: the layer that owns a module, as text with its brackets.
    pub const LAYER: &str = "layer";
    /// `{ $flags }`: what stands out about a module, as text.
    pub const FLAGS: &str = "flags";
    /// `{ $other }`: the module a risky module depends on.
    pub const OTHER: &str = "other";
    /// `{ $otherStability }`: the stability of that module as text.
    pub const OTHER_STABILITY: &str = "otherStability";
    /// `{ $modules }`: how many modules a ring has.
    pub const MODULES: &str = "modules";
    /// `{ $weakest }`: how many references the weakest edge of a ring has.
    pub const WEAKEST: &str = "weakest";
    /// `{ $edges }`: over how many edges a ring is resolved.
    pub const EDGES: &str = "edges";
    /// `{ $to }`: the symbol a violation must not reach; `{ $from }` is the one that refers.
    pub const TO: &str = "to";
    /// `{ $from }`: the symbol that refers.
    pub const FROM: &str = "from";
    /// `{ $verified }`: number of places that level 2 verified.
    pub const VERIFIED: &str = "verified";
    /// `{ $clash }`: whether two signatures are the same.
    pub const CLASH: &str = "clash";
    /// `{ $group }`: the id prefix of the group of an error code.
    pub const GROUP: &str = "group";
    /// `{ $description }`: the English developer description of an error code.
    pub const DESCRIPTION: &str = "description";
    /// `{ $tenth }`: the first decimal of the share of ambiguous places, in percent.
    pub const TENTH: &str = "tenth";
    /// `{ $severity }`: `error`, `warning` or `info`.
    pub const SEVERITY: &str = "severity";
    /// `{ $retryable }`: `yes` or `no`.
    pub const RETRYABLE: &str = "retryable";
    /// `{ $since }`: the first release that has the code.
    pub const SINCE: &str = "since";
    /// `{ $code }`: the error code id.
    pub const CODE: &str = "code";
    /// `{ $message }`: the user-facing text of an error.
    pub const MESSAGE: &str = "message";
    /// `{ $path }`: the source being scanned.
    pub const PATH: &str = "path";
    /// `{ $files }`: number of scanned files.
    pub const FILES: &str = "files";
    /// `{ $stage }`: the label of a stage of a scan.
    pub const STAGE: &str = "stage";
    /// `{ $stages }`: the times of the stages of a scan, one text per stage.
    pub const STAGES: &str = "stages";
    /// `{ $symbols }`: number of symbols.
    pub const SYMBOLS: &str = "symbols";
    /// `{ $references }`: number of references.
    pub const REFERENCES: &str = "references";
    /// `{ $snapshot }`: id of the new snapshot.
    pub const SNAPSHOT: &str = "snapshot";
    /// `{ $seconds }`: duration of the scan.
    pub const SECONDS: &str = "seconds";
    /// `{ $changed }`: number of files that changed since the last scan.
    pub const CHANGED: &str = "changed";
    /// `{ $millis }`: duration of a re-scan in milliseconds.
    pub const MILLIS: &str = "millis";
    /// `{ $log }`: path of the log file.
    pub const LOG: &str = "log";
    /// `{ $url }`: address of the local server.
    pub const URL: &str = "url";
    /// `{ $line }`: one-based line of a finding.
    pub const LINE: &str = "line";
    /// `{ $name }`: qualified name of a function.
    pub const NAME: &str = "name";
    /// `{ $lines }`: code lines of a function.
    pub const LINES: &str = "lines";
    /// `{ $tenths }`: the digit after the decimal separator of a size.
    pub const TENTHS: &str = "tenths";
    /// `{ $unit }`: the unit of a size.
    pub const UNIT: &str = "unit";
    /// `{ $unused }`: how many bytes of a table or index hold no data.
    pub const UNUSED: &str = "unused";
    /// `{ $used }`: how many bytes of a database file hold data.
    pub const USED: &str = "used";
    /// `{ $free }`: how many bytes of a database file are free.
    pub const FREE: &str = "free";
    /// `{ $page }`: how many bytes a page of a database file has.
    pub const PAGE: &str = "page";
    /// `{ $size }`: how many bytes a table or index takes.
    pub const SIZE: &str = "size";
    /// `{ $cells }`: how many cells a table or index has.
    pub const CELLS: &str = "cells";
    /// A count that is above its maximum.
    pub const VALUE: &str = "value";
    /// `{ $kind }`: the kind of a symbol, of a reference or of an annotation.
    pub const KIND: &str = "kind";
    /// `{ $column }`: one-based column of a usage.
    pub const COLUMN: &str = "column";
    /// `{ $detail }`: the token a syntax problem expects or the text it met.
    pub const DETAIL: &str = "detail";
    /// `{ $confidence }`: `certain` or `probable`.
    pub const CONFIDENCE: &str = "confidence";
    /// `{ $depth }`: the step of a walk a symbol was reached in.
    pub const DEPTH: &str = "depth";
    /// `{ $shown }`: how many entries of a list are shown.
    pub const SHOWN: &str = "shown";
    /// `{ $total }`: how many entries a list has in all.
    pub const TOTAL: &str = "total";
    /// `{ $text }`: a text that was taken from the project as it is.
    pub const TEXT: &str = "text";
    /// `{ $limit }`: the configured maximum.
    pub const LIMIT: &str = "limit";
    /// `{ $end }`: one-based last line of a function.
    pub const END: &str = "end";
    /// `{ $signature }`: the declaration of a constant as written.
    pub const SIGNATURE: &str = "signature";
    /// `{ $percent }`: similarity in percent.
    pub const PERCENT: &str = "percent";
    /// `{ $original }`: qualified name of the function that was copied.
    pub const ORIGINAL: &str = "original";
    /// `{ $findings }`: number of findings.
    pub const FINDINGS: &str = "findings";
    /// `{ $id }`: name of a credential.
    pub const ID: &str = "id";
    /// `{ $uri }`: page where a sign-in code is entered.
    pub const URI: &str = "uri";
    /// `{ $user_code }`: the code that the user enters on that page.
    pub const USER_CODE: &str = "user_code";
    /// `{ $codes }`: error codes, separated by `CODE_LIST_SEPARATOR`.
    pub const CODES: &str = "codes";
    /// `{ $kilobytes }`: size of an export file.
    pub const KILOBYTES: &str = "kilobytes";
    /// `{ $tool }`: name of a tool the project needs.
    pub const TOOL: &str = "tool";
    /// `{ $languages }`: the languages that need the tool, separated by `LIST_SEPARATOR`.
    pub const LANGUAGES: &str = "languages";
    /// `{ $found }`: the version of the tool that is installed.
    pub const FOUND: &str = "found";
    /// `{ $required }`: the version the project requires.
    pub const REQUIRED: &str = "required";
    /// `{ $purpose }`: what the tool is needed for.
    pub const PURPOSE: &str = "purpose";
    /// `{ $install }`: how to install the tool.
    pub const INSTALL: &str = "install";
    /// `{ $seconds }` in the launch message is the same name as the scan duration.
    pub const LAUNCH_SECONDS: &str = SECONDS;
    /// `{ $layers }`: the layers a layer may use.
    pub const LAYERS: &str = "layers";
    /// `{ $namespaces }`: the namespaces of a layer.
    pub const NAMESPACES: &str = "namespaces";
    /// `{ $names }`: namespaces without a layer.
    pub const NAMES: &str = "names";
}

/// Separates the lines of a multi-line message.
pub const LINE_BREAK: &str = "\n";

/// Separates the languages in the line of a tool.
pub const LIST_SEPARATOR: &str = ", ";

/// Stands in for a version that is not known.
pub const NO_VERSION: &str = "?";

/// Separates the codes in a list of codes.
pub const CODE_LIST_SEPARATOR: &str = ", ";
/// Opens the list of languages behind a code that a language pack does not report (#1852).
pub const LANGUAGE_LIST_OPEN: &str = " (";
/// Closes the list of languages behind a code.
pub const LANGUAGE_LIST_CLOSE: &str = ")";
/// Between the language and the number of its files.
pub const LANGUAGE_FILES_SEPARATOR: &str = ": ";

/// Sub-command that shows what agents do with the MCP tools (ADR 0239).
pub const COMMAND_MCP_STATS: &str = "mcp-stats";
/// Argument id of `mcp-stats`: only this client.
pub const ARG_STATS_CLIENT: &str = "client";
/// Argument id of `mcp-stats`: only this tool.
pub const ARG_STATS_TOOL: &str = "tool";
/// Argument id of `mcp-stats`: only the calls that failed.
pub const ARG_ERRORS_ONLY: &str = "errors-only";
/// Argument id of `mcp-stats`: only the calls of the last days.
pub const ARG_STATS_SINCE_DAYS: &str = "since-days";
/// Value name of the days of `mcp-stats`.
pub const VALUE_STATS_DAYS: &str = "DAYS";
/// Value name of the client of `mcp-stats`.
pub const VALUE_STATS_CLIENT: &str = "CLIENT";
/// Value name of the tool of `mcp-stats`.
pub const VALUE_STATS_TOOL: &str = "TOOL";

/// Sub-command that shows or changes what a project covers (ADR 0102).
pub const COMMAND_SCOPE: &str = "scope";
/// Argument id of the project of `scope`.
pub const ARG_SCOPE_PROJECT: &str = "scope-project";
/// Flag of `scope` that leaves a language out.
pub const ARG_WITHOUT_LANGUAGE: &str = "without-language";
/// Flag of `scope` that takes a language back in.
pub const ARG_WITH_LANGUAGE: &str = "with-language";
/// Flag of `scope` that leaves a folder out.
pub const ARG_WITHOUT_FOLDER: &str = "without-folder";
/// Flag of `scope` that takes a folder back in.
pub const ARG_WITH_FOLDER: &str = "with-folder";
/// Flag of `scope` that takes everything back in.
pub const ARG_RESET: &str = "reset";
/// Placeholder shown for a folder of `scope`.
pub const VALUE_FOLDER: &str = "FOLDER";
/// Sub-command that searches symbols by name.
pub const COMMAND_SYMBOLS: &str = "symbols";
/// Sub-command that lists the usages of a symbol.
pub const COMMAND_USAGES: &str = "usages";
/// Sub-command that lists what a change of a symbol can reach.
pub const COMMAND_IMPACT: &str = "impact";
/// Sub-command that gives the context of a symbol in one answer.
pub const COMMAND_CONTEXT: &str = "context";
/// Sub-command that lists the symbols without a usage.
pub const COMMAND_UNUSED: &str = "unused";
/// Sub-command that says which tests reach a symbol and which code no test reaches.
pub const COMMAND_TESTS: &str = "tests";
/// Sub-command that judges the architecture rules of the project.
pub const COMMAND_RULES: &str = "rules";
/// Sub-command that shows the modules of the project with cycles, coupling and stability.
pub const COMMAND_MODULES: &str = "modules";
/// Sub-command that shows what a new name for a symbol would hit.
pub const COMMAND_PREVIEW_RENAME: &str = "preview-rename";
/// Argument id of the new name of `preview-rename`.
pub const ARG_QUERY_NEW_NAME: &str = "query-new-name";
/// Placeholder shown for the new name.
pub const VALUE_QUERY_NEW_NAME: &str = "NEW_NAME";
/// Option of `unused`: only symbols of this language.
pub const ARG_LANGUAGE: &str = "language";
/// Placeholder shown for the language.
pub const VALUE_LANGUAGE: &str = "LANGUAGE";
/// Option of `unused`: only symbols with this assessment.
pub const ARG_ASSESSMENT: &str = "assessment";
/// Placeholder shown for the assessment.
pub const VALUE_ASSESSMENT: &str = "ASSESSMENT";
/// The assessments the command line accepts.
pub const ASSESSMENTS: [&str; 3] = ["likely", "public", "approximate"];
/// Option of `unused`: only symbols with this reason.
pub const ARG_REASON: &str = "reason";
/// Placeholder shown for the reason.
pub const VALUE_REASON: &str = "REASON";
/// The reasons the command line accepts.
pub const REASONS: [&str; 5] = [
    "private",
    "internal",
    "public",
    "approximate",
    "tested_only",
];
/// The groups of kinds `unused` accepts.
pub const UNUSED_KINDS: [&str; 3] = ["all", "types", "functions"];
/// Argument id of the search text of `symbols`.
pub const ARG_QUERY_TEXT: &str = "query-text";
/// Placeholder shown for the search text.
pub const VALUE_QUERY_TEXT: &str = "QUERY";
/// Argument id of the symbol of `usages`, `impact` and `context`.
pub const ARG_QUERY_SYMBOL: &str = "query-symbol";
/// Placeholder shown for that symbol.
pub const VALUE_QUERY_SYMBOL: &str = "SYMBOL";
/// Argument id of the project of the query commands; the long flag is [`ARG_PROJECT`].
pub const ARG_QUERY_PROJECT: &str = "query-project";
/// Placeholder shown for it.
pub const VALUE_QUERY_PROJECT: &str = "ID|FOLDER";
/// Option of `usages`: which way the walk goes.
pub const ARG_DIRECTION: &str = "direction";
/// Placeholder shown for the direction.
pub const VALUE_DIRECTION: &str = "DIRECTION";
/// The directions the command line accepts.
pub const DIRECTIONS: [&str; 2] = ["incoming", "outgoing"];
/// Option of `usages`: how many steps the walk goes.
pub const ARG_DEPTH: &str = "depth";
/// Option of `modules`: the depending module of the dependency whose places are listed.
pub const ARG_MODULE_FROM: &str = "from";
/// Option of `modules`: the module that is depended on.
pub const ARG_MODULE_TO: &str = "to";
/// Value name of the module options of `modules`.
pub const VALUE_MODULE: &str = "MODULE";
/// Flag of `usages`: references from tests count.
pub const ARG_INCLUDE_TESTS: &str = "include-tests";
/// Long flag of `rules` that holds the state.
pub const ARG_HOLD: &str = "hold";
/// Name of the argument that lists every place of every violation.
pub const ARG_EXPLAIN: &str = "explain";
/// Option of `context`: how much room the answer takes.
pub const ARG_BUDGET: &str = "budget";
/// Placeholder shown for the budget.
pub const VALUE_BUDGET: &str = "BUDGET";
/// The budgets the command line accepts.
pub const BUDGETS: [&str; 3] = ["short", "medium", "long"];
/// Version of the JSON of the query commands (`schema`); it grows when a field changes meaning or
/// goes away.
pub const QUERY_SCHEMA_VERSION: u32 = 1;

/// The names of the fields of the answers of the query commands, which are those of the MCP tools.
pub mod key {
    /// The tests of `tests --symbol`.
    pub const TESTS: &str = "tests";
    /// The sums of `tests`.
    pub const TOTALS: &str = "totals";
    /// How near the tests reach a symbol.
    pub const REACH: &str = "reach";
    /// Steps from the nearest test.
    pub const DISTANCE: &str = "distance";
    /// Whether the project was too large for the count of the reach.
    pub const NOT_COUNTED: &str = "not_counted";
    /// The key that says the count of the reach failed.
    pub const COUNT_FAILED: &str = "count_failed";
    /// How many symbols no test reaches.
    pub const NOT_REACHED: &str = "not_reached";
    /// How many symbols tests reach only indirectly.
    pub const INDIRECT: &str = "indirect";
    /// Whether the project has a scan.
    pub const SCANNED: &str = "scanned";
    /// How many links a bridge rule made.
    pub const LINKS: &str = "links";
    /// The contract of a bridge rule in words.
    pub const CONTRACT: &str = "contract";
    /// The first links of a bridge rule.
    pub const SAMPLE: &str = "sample";
    /// The bridge uses of a symbol in the answer of `usages` and `impact`.
    pub const VIA_BRIDGE: &str = "via_bridge";
    /// The symbol at the other end of a bridge link.
    pub const OTHER: &str = "other";
    /// Version of the format; added to every answer.
    pub const SCHEMA: &str = "schema";
    /// Whether files changed since the scan; added to every answer.
    pub const STALE: &str = "stale";
    /// The registered code of a failure.
    pub const CODE: &str = "code";
    /// The line of code a place of `preview-rename` stands on.
    pub const SITE_CODE: &str = "code";
    /// The failure of a command.
    pub const ERROR: &str = "error";
    /// An answer that is not an object, as a field.
    pub const RESULT: &str = "result";
    /// The functions of `similar`.
    pub const MATCHES: &str = "matches";
    /// The similarity of a function of `similar`.
    pub const SIMILARITY_PERCENT: &str = "similarity_percent";
    /// The last line of a function of `similar`.
    pub const END_LINE: &str = "end_line";
    /// Whether the key files of `constants` were looked at.
    pub const KEYS_SEARCHED: &str = "keys_searched";
    /// The constants of `constants`.
    pub const CONSTANTS: &str = "constants";
    /// The configuration and translation keys of `constants`.
    pub const KEYS: &str = "keys";
    /// The hits of `symbols`.
    pub const HITS: &str = "hits";
    /// The usages of `usages`.
    pub const USAGES: &str = "usages";
    /// The symbols of `impact`.
    pub const SYMBOLS: &str = "symbols";
    /// The symbol of `context`.
    pub const SYMBOL: &str = "symbol";
    /// The places of `preview-rename`.
    pub const SITES: &str = "sites";
    /// The name conflicts of `preview-rename`.
    pub const CONFLICTS: &str = "conflicts";
    /// The text lines of `preview-rename`.
    pub const TEXT_HITS: &str = "text_hits";
    /// The proposed name of `preview-rename`.
    pub const NEW_NAME: &str = "new_name";
    /// Whether the text of the project folder was searched.
    pub const SEARCHED: &str = "searched";
    /// Whether the symbol is public and used by code the answer cannot see.
    pub const PUBLIC_INTERFACE: &str = "public_interface";
    /// Places that level 2 verified.
    pub const VERIFIED: &str = "verified";
    /// Files that hold places.
    pub const FILES: &str = "files";
    /// Whether a name conflict has the same signature.
    pub const SAME_SIGNATURE: &str = "same_signature";
    /// The rules of `rules`.
    pub const RULES: &str = "rules";
    /// The day the state was held.
    pub const HELD_ON: &str = "held_on";
    /// How many violations the held state has.
    pub const ENTRIES: &str = "entries";
    /// The violations of a rule.
    pub const VIOLATIONS: &str = "violations";
    /// What the rules checked and left out (ADR 0140).
    pub const COVERAGE: &str = "coverage";
    /// The rules again over the uncertain references.
    pub const POSSIBLE: &str = "possible";
    /// Certain references the rules judged.
    pub const CHECKED: &str = "checked";
    /// References the rules left out.
    pub const UNCERTAIN: &str = "uncertain";
    /// Places with an allowed candidate among several, not counted as possible (ADR 0148).
    pub const NARROWED: &str = "narrowed";
    /// The places of a violation.
    pub const PLACES: &str = "places";
    /// The ring of modules behind a cycle violation.
    pub const RING: &str = "ring";
    /// Every module of a ring.
    pub const MODULES: &str = "modules";
    /// A way round a ring.
    pub const CHAIN: &str = "chain";
    /// How many references the weakest edge of a ring has.
    pub const WEAKEST_COUNT: &str = "weakest_count";
    /// Over how many edges a ring is resolved.
    pub const RESOLUTION_EDGES: &str = "resolution_edges";
    /// Whether a violation is an old burden, or how many there are.
    pub const OLD: &str = "old";
    /// How many violations are new.
    pub const NEW: &str = "new";
    /// How many held violations are gone.
    pub const RESOLVED: &str = "resolved";
    /// The symbol a violation must not reach.
    pub const TO: &str = "to";
    /// The symbols without a usage of `unused`.
    pub const UNUSED: &str = "unused";
    /// The symbols the exception list takes out, in `unused`.
    pub const LEFT_OUT: &str = "left_out";
    /// The counts of `unused`.
    pub const COUNTS: &str = "counts";
    /// The entry of the exception list that takes a symbol out.
    pub const RULE: &str = "rule";
    /// Why a symbol counts as unused.
    pub const REASON: &str = "reason";
    /// How much "no usage found" says about a symbol.
    pub const ASSESSMENT: &str = "assessment";
    /// The callers of `context`.
    pub const CALLERS: &str = "callers";
    /// The dependencies of `context`.
    pub const DEPENDENCIES: &str = "dependencies";
    /// The files of `context`.
    pub const AFFECTED_FILES: &str = "affected_files";
    /// The annotations of `context`.
    pub const ANNOTATIONS: &str = "annotations";
    /// The entries of a list of `context`.
    pub const ITEMS: &str = "items";
    /// The number of entries a list has in all.
    pub const TOTAL: &str = "total";
    /// The notice that a list was cut.
    pub const NOTICE: &str = "notice";
    /// Whether an answer rests on unchecked references.
    pub const PRELIMINARY: &str = "preliminary";
    /// The id of a symbol.
    pub const ID: &str = "id";
    /// The kind of a symbol, a reference or an annotation.
    pub const KIND: &str = "kind";
    /// The qualified name of a symbol.
    pub const QUALIFIED_NAME: &str = "qualified_name";
    /// The file of a symbol or a usage.
    pub const PATH: &str = "path";
    /// The language of a file with syntax errors.
    pub const LANGUAGE: &str = "language";
    /// The lines of code of a file with syntax errors.
    pub const LOC: &str = "loc";
    /// The syntax problems of a file with syntax errors.
    pub const PROBLEMS: &str = "problems";
    /// The token a syntax problem expects or the text it met.
    pub const DETAIL: &str = "detail";
    /// The `kind` of a syntax problem in which a token is missing.
    pub const PROBLEM_MISSING: &str = "missing";
    /// The bytes of a table or index of a database file.
    pub const BYTES: &str = "bytes";
    /// The bytes of a table or index that hold no data.
    pub const UNUSED_BYTES: &str = "unused_bytes";
    /// The cells of a table or index.
    pub const CELLS: &str = "cells";
    /// The bytes of all tables and indexes of a database file.
    pub const USED_BYTES: &str = "used_bytes";
    /// The bytes of a database file that nothing uses.
    pub const FREE_BYTES: &str = "free_bytes";
    /// The number of last scans the log keeps (ADR 0155).
    pub const RECENT: &str = "recent";
    /// Whether the number of last scans is the project's own.
    pub const RECENT_OWN: &str = "recent_own";
    /// The largest number of last scans a project may be set to.
    pub const RECENT_MAX: &str = "recent_max";
    /// Whether `retention` saved the number.
    pub const SAVED: &str = "saved";
    /// The bytes of a database file before it was shrunk.
    pub const BEFORE_BYTES: &str = "before_bytes";
    /// The bytes of a database file after it was shrunk.
    pub const AFTER_BYTES: &str = "after_bytes";
    /// The bytes of a page of a database file.
    pub const PAGE_BYTES: &str = "page_bytes";
    /// The one-based line of a usage.
    pub const LINE: &str = "line";
    /// The first line of a symbol.
    pub const FIRST_LINE: &str = "first_line";
    /// The one-based column of a usage.
    pub const COLUMN: &str = "column";
    /// `certain` or `probable`.
    pub const CONFIDENCE: &str = "confidence";
    /// The step of a walk.
    pub const DEPTH: &str = "depth";
    /// The symbol that contains a usage.
    pub const FROM: &str = "from";
    /// The number of references of a dependency.
    pub const COUNT: &str = "count";
    /// The signature of a symbol.
    pub const SIGNATURE: &str = "signature";
    /// The layer of a symbol.
    pub const LAYER: &str = "layer";
    /// The documentation of a symbol.
    pub const DOC: &str = "doc";
    /// The title of an annotation.
    pub const TITLE: &str = "title";
    /// The text of an annotation.
    pub const TEXT: &str = "text";
    /// Field of the answer about modules: places in other modules that use one.
    pub const INCOMING: &str = "incoming";
    /// Field of the answer about modules: places in a module that use other modules.
    pub const OUTGOING: &str = "outgoing";
    /// Field of the answer about modules: stability in thousandths, `null` without a dependency.
    pub const STABILITY: &str = "stability";
    /// Field of the answer about modules: whether a module is part of a cycle.
    pub const IN_CYCLE: &str = "in_cycle";
    /// Field of the answer about modules: the rings.
    pub const CYCLES: &str = "cycles";
    /// Field of the answer about modules: the rings that only probable references close.
    pub const POSSIBLE_CYCLES: &str = "possible_cycles";
    /// Field of a possible ring: the dependencies that no certain reference shows.
    pub const UNSURE: &str = "unsure";
    /// Field of the answer about modules: the modules that stand out.
    pub const RISKS: &str = "risks";
    /// Field of a ring: the dependencies to remove to end it.
    pub const RESOLUTION: &str = "resolution";
    /// Field of a violation: the dependency.
    pub const EDGE: &str = "edge";
    /// Field of a risk: the risky module.
    pub const MODULE: &str = "module";
    /// Field of a risk: the less stable module it depends on.
    pub const DEPENDS_ON: &str = "depends_on";
    /// Field of a risk: the stability of that module.
    pub const DEPENDS_ON_STABILITY: &str = "depends_on_stability";
    /// Field of a violation: the layer of the depending module.
    pub const FROM_LAYER: &str = "from_layer";
    /// Field of a violation: the layer of the module it depends on.
    pub const TO_LAYER: &str = "to_layer";
    /// Field of a module: its name.
    pub const NAME: &str = "name";
    /// Field of the answer of `layers suggest`: the namespaces of a layer.
    pub const NAMESPACES: &str = "namespaces";
    /// Field of the answer of `layers suggest`: the layers a layer may use.
    pub const MAY_USE: &str = "may_use";
    /// Field of the answer of `layers suggest`: dependencies against the layering.
    pub const BACK_REFERENCES: &str = "back_references";
    /// Field of the answer of `layers suggest`: namespaces no dependency touches.
    pub const UNPLACED: &str = "unplaced";
    /// Field of the answer of `layers suggest`: the layers the project file has already.
    pub const LAYERS_EXIST: &str = "layers_exist";
    /// Field of the answer of `layers suggest`: whether the file was written.
    pub const WRITTEN: &str = "written";
    /// Field of the answer of `layers suggest`: the proposed layers.
    pub const LAYERS: &str = "layers";
    /// Field of the answer of `layers suggest`: the references the proposal is based on.
    pub const REFERENCES: &str = "references";
}

/// The first line of `change --markdown`: a script that updates one comment on a pull request
/// finds its own comment by it.
pub const MARKDOWN_MARKER: &str = "<!-- codeskimr-change -->";
/// The first line of `compare --metrics --markdown`, so that a bot can find its own comment.
pub const METRICS_MARKDOWN_MARKER: &str = "<!-- codeskimr-metrics -->";
/// Sub-command that lists the retained scans of a project.
pub const COMMAND_SCANS: &str = "scans";
/// Name of the command that lists the design patterns (ADR 0152).
pub const COMMAND_PATTERNS: &str = "patterns";
/// Option of `patterns`: only the places of this pattern.
pub const ARG_PATTERN: &str = "pattern";
/// Placeholder shown for the pattern.
pub const VALUE_PATTERN: &str = "PATTERN";
/// Option of `patterns`: only the places of this certainty.
pub const ARG_CERTAINTY: &str = "certainty";
/// Placeholder shown for the certainty.
pub const VALUE_CERTAINTY: &str = "CERTAINTY";
/// The certainties the command line accepts.
pub const CERTAINTIES: [&str; 2] = ["certain", "probable"];
/// Option of `patterns`: the column to sort by.
pub const ARG_PATTERNS_SORT: &str = "sort";
/// Placeholder shown for it.
pub const VALUE_PATTERNS_SORT: &str = "COLUMN";
/// The columns the command line accepts.
pub const PATTERNS_COLUMNS: &[&str] = &["pattern", "symbol", "path", "role", "certainty"];
/// Option of `patterns`: the last text first.
pub const ARG_PATTERNS_DESCENDING: &str = "descending";
/// Name of the command that lists files that change in the same scans (ADR 0220).
pub const COMMAND_COUPLING: &str = "coupling";
/// Option of `coupling`: shared scans a pair needs at least.
pub const ARG_MIN_SHARED: &str = "min-shared";
/// Placeholder shown for the number of shared scans.
pub const VALUE_MIN_SHARED: &str = "SCANS";
/// Option of `coupling`: only pairs without a dependency in the code.
pub const ARG_HIDDEN: &str = "hidden";
/// Names in the answer of `coupling` and in its messages.
pub mod coupling {
    /// The list of pairs.
    pub const PAIRS: &str = "pairs";
    /// The first file of a pair.
    pub const FILE_A: &str = "a";
    /// The second file of a pair.
    pub const FILE_B: &str = "b";
    /// The shared scans of a pair.
    pub const SHARED: &str = "shared";
    /// The coupling of a pair in percent.
    pub const COUPLING: &str = "coupling";
    /// Whether the code has no dependency between the two files.
    pub const HIDDEN: &str = "hidden";
    /// The number of scans that were counted.
    pub const SCANS: &str = "scans";
    /// The number of scans that were skipped.
    pub const SKIPPED: &str = "skipped";
    /// `{ $a }` of the line of a pair.
    pub const ARG_A: &str = "a";
    /// `{ $b }` of the line of a pair.
    pub const ARG_B: &str = "b";
    /// `{ $shared }` of the line of a pair.
    pub const ARG_SHARED: &str = "shared";
    /// `{ $coupling }` of the line of a pair.
    pub const ARG_COUPLING: &str = "coupling";
    /// `{ $kind }` of the line of a pair: hidden or in the code.
    pub const ARG_KIND: &str = "kind";
    /// `{ $count }` of the head.
    pub const ARG_COUNT: &str = "count";
    /// `{ $scans }` of the note.
    pub const ARG_SCANS: &str = "scans";
    /// `{ $skipped }` of the note.
    pub const ARG_SKIPPED: &str = "skipped";
}
/// Names in the answer of `patterns` and in its messages.
pub mod patterns {
    /// The list of places.
    pub const PLACES: &str = "places";
    /// The id of the pattern of a place.
    pub const PATTERN: &str = "pattern";
    /// The role of the symbol in a place.
    pub const ROLE: &str = "role";
    /// The certainty of a place.
    pub const CERTAINTY: &str = "certainty";
    /// Whether the search was cut at its limit.
    pub const LEFT_OUT: &str = "left_out";
    /// The languages that are not judged.
    pub const NOT_JUDGED: &str = "not_judged";
    /// `{ $languages }` of the message of the languages.
    pub const LANGUAGES: &str = "languages";
    /// `{ $count }` of the messages.
    pub const COUNT: &str = "count";
    /// `{ $pattern }` of the line of a place.
    pub const ARG_PATTERN: &str = "pattern";
    /// `{ $role }` of the line of a place.
    pub const ARG_ROLE: &str = "role";
    /// `{ $name }` of the line of a place.
    pub const ARG_NAME: &str = "name";
    /// `{ $path }` of the line of a place.
    pub const ARG_PATH: &str = "path";
    /// `{ $certainty }` of the line of a place.
    pub const ARG_CERTAINTY: &str = "certainty";
    /// How the languages are joined.
    pub const JOIN: &str = ", ";
}
/// Name of the command that maps a pasted stack trace onto the symbols of a snapshot (ADR 0311).
pub const COMMAND_TRACE: &str = "trace";
/// Option of `trace`: the file that holds the trace, `-` for the standard input.
pub const ARG_TRACE_FILE: &str = "file";
/// Option of `trace`: the scan whose snapshot the trace is mapped onto.
pub const ARG_TRACE_SNAPSHOT: &str = "snapshot";
/// Option of `trace`: the language of the trace.
pub const ARG_TRACE_LANGUAGE: &str = "language";
/// Placeholder shown for the file of the trace.
pub const VALUE_TRACE_FILE: &str = "FILE";
/// Placeholder shown for the scan.
pub const VALUE_TRACE_SNAPSHOT: &str = "SCAN";
/// The languages of a trace that `trace` accepts.
pub const TRACE_LANGUAGES: [&str; 2] = ["csharp", "java"];
/// What `trace` reads from its answer and passes to its messages.
pub mod trace {
    /// Fields of the answer.
    pub mod field {
        /// Language of the trace.
        pub const LANGUAGE: &str = "language";
        /// Whether the text was cut at a limit.
        pub const CUT: &str = "cut";
        /// The frames.
        pub const FRAMES: &str = "frames";
        /// Place of a frame.
        pub const INDEX: &str = "index";
        /// Status of a frame.
        pub const STATUS: &str = "status";
        /// Symbol of a frame.
        pub const SYMBOL: &str = "symbol";
        /// Symbols to choose from.
        pub const CANDIDATES: &str = "candidates";
        /// Qualified name of a symbol.
        pub const NAME: &str = "name";
        /// File of a symbol.
        pub const PATH: &str = "path";
        /// First line of a symbol.
        pub const FIRST_LINE: &str = "first_line";
        /// Last line of a symbol.
        pub const LAST_LINE: &str = "last_line";
    }
    /// Names of the arguments of the messages.
    pub mod name {
        /// `{ $language }`.
        pub const LANGUAGE: &str = "language";
        /// `{ $count }`.
        pub const COUNT: &str = "count";
        /// `{ $index }`.
        pub const INDEX: &str = "index";
        /// `{ $name }`.
        pub const NAME: &str = "name";
        /// `{ $path }`.
        pub const PATH: &str = "path";
        /// `{ $first }`.
        pub const FIRST: &str = "first";
        /// `{ $last }`.
        pub const LAST: &str = "last";
    }
    /// The status of a sure frame.
    pub const STATUS_SURE: &str = "sure";
    /// The status of a probable frame.
    pub const STATUS_PROBABLE: &str = "probable";
    /// The status of a frame with several symbols to choose from.
    pub const STATUS_CHOICE: &str = "choice";
    /// The status of a frame of the project that no symbol fits.
    pub const STATUS_NOT_FOUND: &str = "not_found";
}
/// Name of the command that explains the code of a symbol (ADR 0158).
pub const COMMAND_EXPLAIN: &str = "explain";
/// Option of `explain`: the view.
pub const ARG_EXPLAIN_MODE: &str = "mode";
/// Placeholder shown for the view.
pub const VALUE_EXPLAIN_MODE: &str = "MODE";
/// The views `explain` accepts so far.
pub const EXPLAIN_MODES: [&str; 1] = ["flow"];
/// The view `explain` shows without `--mode`.
pub const EXPLAIN_MODE_DEFAULT: &str = "flow";
/// What `explain` reads from the answer of `symbols.explain` and passes to its messages.
pub mod symbols_explain {
    /// Fields of the answer.
    pub mod field {
        /// Qualified name.
        pub const NAME: &str = "name";
        /// Kind label.
        pub const KIND: &str = "kind";
        /// Language of the symbol.
        pub const LANGUAGE: &str = "language";
        /// Whether the file changed since the scan.
        pub const STALE: &str = "stale";
        /// First line of the symbol, or of a node.
        pub const FIRST_LINE: &str = "first_line";
        /// Last line of the symbol, or of a node.
        pub const LAST_LINE: &str = "last_line";
        /// The flow graph.
        pub const FLOW: &str = "flow";
        /// Nodes of the graph.
        pub const NODES: &str = "nodes";
        /// Edges of the graph.
        pub const EDGES: &str = "edges";
        /// Start of an edge.
        pub const FROM: &str = "from";
        /// End of an edge.
        pub const TO: &str = "to";
    }
    /// Names of the arguments of the messages.
    pub mod name {
        /// `{ $name }`.
        pub const NAME: &str = "name";
        /// `{ $kind }`.
        pub const KIND: &str = "kind";
        /// `{ $language }`.
        pub const LANGUAGE: &str = "language";
        /// `{ $first }`.
        pub const FIRST: &str = "first";
        /// `{ $last }`.
        pub const LAST: &str = "last";
        /// `{ $index }`.
        pub const INDEX: &str = "index";
        /// `{ $ways }`.
        pub const WAYS: &str = "ways";
        /// `{ $to }`.
        pub const TO: &str = "to";
    }
    /// Joins the first and the last line of a node.
    pub const RANGE_JOIN: &str = "-";
    /// Joins the parts of the line of a node.
    pub const PART_SEPARATOR: &str = " ";
    /// Joins the ways out of a node.
    pub const WAY_SEPARATOR: &str = ", ";
    /// Message ids of the words for the kinds of nodes and edges: the kind from the answer,
    /// then the id.
    pub const KIND_WORDS: [(&str, &str); 14] = [
        ("start", "cli-explain-kind-start"),
        ("step", "cli-explain-kind-step"),
        ("decision", "cli-explain-kind-decision"),
        ("loop", "cli-explain-kind-loop"),
        ("guard", "cli-explain-kind-guard"),
        ("return", "cli-explain-kind-return"),
        ("throw", "cli-explain-kind-throw"),
        ("end", "cli-explain-kind-end"),
        ("next", "cli-explain-way-next"),
        ("yes", "cli-explain-way-yes"),
        ("no", "cli-explain-way-no"),
        ("case", "cli-explain-way-case"),
        ("handler", "cli-explain-way-handler"),
        ("back", "cli-explain-way-back"),
    ];
}
/// Name of the command that lists the snapshots (ADR 0155).
pub const COMMAND_SNAPSHOTS: &str = "snapshots";
/// Sub-command that lists the files of the newest scan that were read with syntax errors.
pub const COMMAND_SYNTAX_ERRORS: &str = "syntax-errors";
/// Sub-command that finds functions that resemble a function or a piece of code.
pub const COMMAND_SIMILAR: &str = "similar";
/// Sub-command that finds constants and keys by name.
pub const COMMAND_CONSTANTS: &str = "constants";
/// Option of `similar`: a file with the code to compare with the project.
pub const ARG_SNIPPET_FILE: &str = "file";
/// Option of `similar`: the smallest similarity in percent.
pub const ARG_MIN_SIMILARITY: &str = "min-similarity";
/// Placeholder shown for a percentage.
pub const VALUE_PERCENT: &str = "PERCENT";
/// Sub-command that lists the room the tables and indexes of the file of a project take.
pub const COMMAND_DB_SIZES: &str = "db-sizes";
/// Sub-command that shows the code of two symbols side by side (ADR 0154).
pub const COMMAND_COMPARE_SYMBOLS: &str = "compare-symbols";
/// Argument id of the left side of `compare-symbols`.
pub const ARG_SIDE_LEFT: &str = "side-left";
/// Argument id of the right side of `compare-symbols`.
pub const ARG_SIDE_RIGHT: &str = "side-right";
/// Placeholder shown for the left side.
pub const VALUE_SIDE_LEFT: &str = "A";
/// Placeholder shown for the right side.
pub const VALUE_SIDE_RIGHT: &str = "B";
/// Flag of `compare-symbols`: lines that differ only in white space count as equal.
pub const ARG_IGNORE_WHITESPACE: &str = "ignore-whitespace";

/// What `compare-symbols` reads from a side and prints of the answer (ADR 0154).
pub mod symbols_compare {
    /// Separates the path from the lines of a place.
    pub const PLACE_SEPARATOR: char = ':';
    /// Separates the first from the last line of a place.
    pub const RANGE_SEPARATOR: char = '-';
    /// Between the figures of a side.
    pub const FIGURE_SEPARATOR: &str = ", ";
    /// Between a figure and its name.
    pub const FIGURE_NAME_SEPARATOR: &str = " ";
    /// Between the two columns of the rows.
    pub const COLUMN_SEPARATOR: &str = " | ";
    /// Between the mark of a row and its left column.
    pub const MARK_GAP: &str = " ";
    /// Mark of a row whose lines are equal.
    pub const MARK_EQUAL: &str = " ";
    /// Mark of a row that has a line on the left only.
    pub const MARK_REMOVED: &str = "-";
    /// Mark of a row that has a line on the right only.
    pub const MARK_ADDED: &str = "+";
    /// Mark of a row whose lines differ.
    pub const MARK_CHANGED: &str = "~";
    /// The arguments of the texts.
    pub mod name {
        pub const LEFT: &str = "left";
        pub const RIGHT: &str = "right";
        pub const REMOVED: &str = "removed";
        pub const ADDED: &str = "added";
        pub const CHANGED: &str = "changed";
        pub const PERCENT: &str = "percent";
        pub const SIDE: &str = "side";
        pub const NAME: &str = "name";
        pub const PLACE: &str = "place";
        pub const FIGURES: &str = "figures";
    }
    /// The fields of the answer this module reads.
    pub mod field {
        pub const LEFT: &str = "left";
        pub const RIGHT: &str = "right";
        pub const NAME: &str = "name";
        pub const PATH: &str = "path";
        pub const FIRST_LINE: &str = "first_line";
        pub const LAST_LINE: &str = "last_line";
        pub const LINES: &str = "lines";
        pub const METRICS: &str = "metrics";
        pub const KIND: &str = "kind";
        pub const VALUE: &str = "value";
        pub const SIMILARITY: &str = "similarity_percent";
        pub const STALE: &str = "stale";
        pub const ROWS: &str = "rows";
        pub const ROWS_SKIPPED: &str = "rows_skipped";
        pub const REMOVED: &str = "removed";
        pub const ADDED: &str = "added";
        pub const CHANGED: &str = "changed";
        /// The `kind` of a row with a line on the left only.
        pub const ROW_REMOVED: &str = "removed";
        /// The `kind` of a row with a line on the right only.
        pub const ROW_ADDED: &str = "added";
        /// The `kind` of a row whose lines differ.
        pub const ROW_CHANGED: &str = "changed";
    }
}
/// Sub-command that shows or sets how many last scans a project lists.
pub const COMMAND_RETENTION: &str = "retention";
/// Option of `retention`: the number of last scans to list (ADR 0155).
pub const ARG_RETENTION_RECENT: &str = "recent";
/// Flag of `retention`: go back to the default number of last scans.
pub const ARG_RETENTION_RECENT_DEFAULT: &str = "recent-default";
/// Sub-command group of the layers; its only command is `suggest`.
pub const COMMAND_LAYERS: &str = "layers";
/// Sub-command of `layers` that proposes layers from the dependencies.
pub const COMMAND_LAYERS_SUGGEST: &str = "suggest";
/// Option of `layers suggest`: the most layers proposed.
pub const ARG_MAX_LAYERS: &str = "max-layers";
/// Flag of `layers suggest`: write the proposal into the project file.
pub const ARG_WRITE: &str = "write";
/// Sub-command that shrinks the database file of a project.
pub const COMMAND_COMPACT: &str = "compact";
/// Sub-command that lists the bridge rules of a project and what they link.
pub const COMMAND_BRIDGES: &str = "bridges";
/// The units `db-sizes` writes sizes in, each 1,024 times the one before.
pub const SIZE_UNITS: [&str; 5] = ["B", "KiB", "MiB", "GiB", "TiB"];
/// How many of a unit make the next one.
pub const SIZE_STEP: u64 = 1_024;
/// Tenths in one whole of a size.
pub const SIZE_TENTHS: u64 = 10;
/// Sub-command that compares two scans of a project.
pub const COMMAND_COMPARE: &str = "compare";
/// Sub-command that shows what the difference between two scans hits.
pub const COMMAND_CHANGE: &str = "change";
/// Option of `compare` and `change`: the older scan.
pub const ARG_BASE: &str = "base";
/// Option of `compare` and `change`: the newer scan.
pub const ARG_SCAN_TARGET: &str = "target";
/// Start of a base that names a tag (`--base tag:v1.0`, ADR 0263).
pub const BASE_PREFIX_TAG: &str = "tag:";
/// Start of a base that names a commit (`--base commit:3fa9c21`, ADR 0263).
pub const BASE_PREFIX_COMMIT: &str = "commit:";
/// Start of a base that names a release (`--base release:v1.0.0`, ADR 0290).
pub const BASE_PREFIX_RELEASE: &str = "release:";
/// Start of a base that names a branch (`--base branch:main`, ADR 0263).
pub const BASE_PREFIX_BRANCH: &str = "branch:";
/// Placeholder shown for the base of a comparison.
/// The value of `scan --base`: a state of the clone that can be scanned (ADR 0305).
pub const VALUE_SCAN_BASE: &str = "tag:NAME|commit:HASH|branch:NAME";
pub const VALUE_BASE: &str = "SNAPSHOT|tag:NAME|commit:HASH|branch:NAME";
/// Placeholder shown for the id of a scan.
pub const VALUE_SNAPSHOT: &str = "SNAPSHOT";
/// Option of `compare` and `change`: text the qualified name contains (#826).
pub const ARG_MATCH: &str = "match";
/// Option of `compare` and `change`: what happened to the symbols.
pub const ARG_CAUSE: &str = "cause";
/// Flag of `compare` and `change`: only symbols that are visible everywhere.
pub const ARG_PUBLIC: &str = "public";
/// Flag of `compare` and `change`: only symbols with places that no change touches.
pub const ARG_ONLY_OPEN: &str = "only-open";
/// Flag of `compare` and `change`: only symbols that an older one of several targets alone has.
pub const ARG_IN_BETWEEN: &str = "in-between";
/// Placeholder shown for the cause of a change.
pub const VALUE_CAUSE: &str = "CAUSE";
/// The causes of a change, as the filter takes them.
pub const CAUSES: [&str; 4] = ["added", "changed", "removed", "moved"];
/// Flag of `change`: the answer as Markdown.
pub const ARG_MARKDOWN: &str = "markdown";
/// Flag of `compare`: the metric changes instead of the changed symbols (ADR 0114).
pub const ARG_METRICS: &str = "metrics";
/// Flag of `compare --metrics`: only what got worse.
pub const ARG_WORSE: &str = "worse";
/// Flag of `compare --metrics`: only what got better.
pub const ARG_BETTER: &str = "better";
/// Option of `compare --metrics`: only objects in which one of these metrics moved.
pub const ARG_METRIC: &str = "metric";
/// Option of `compare --metrics`: the level to list.
pub const ARG_LEVEL: &str = "level";
/// Placeholder shown for the list of metrics.
pub const VALUE_METRICS: &str = "METRICS";
/// Placeholder shown for the level.
pub const VALUE_LEVEL: &str = "LEVEL";

/// The names the text of `compare --metrics` reads from the JSON of the answer and passes to the
/// texts (ADR 0114).
pub mod metrics {
    /// The field of the answer that lists what got worse (a key of the JSON, not a verdict).
    pub const WORSE: &str = "worse";
    /// The field of the answer that lists what got better.
    pub const BETTER: &str = "better";
    /// The level of the answer.
    pub const LEVEL: &str = "level";
    /// How many objects the newer scan has on the level.
    pub const LOOKED_AT: &str = "looked_at";
    /// The moves of one object.
    pub const MOVES: &str = "moves";
    /// The metric of a move.
    pub const METRIC: &str = "metric";
    /// The value before a move.
    pub const FROM: &str = "from";
    /// The value after a move.
    pub const TO: &str = "to";
    /// Whether a move crossed the bound of the rating, and which way.
    pub const CROSSING: &str = "crossing";
    /// `{ $metric }` and the other arguments of the texts of a move.
    pub const ARG_METRIC: &str = "metric";
    /// `{ $from }`.
    pub const ARG_FROM: &str = "from";
    /// `{ $to }`.
    pub const ARG_TO: &str = "to";
    /// `{ $move }`.
    pub const ARG_MOVE: &str = "move";
    /// `{ $crossing }`.
    pub const ARG_CROSSING: &str = "crossing";
    /// `{ $moves }`.
    pub const ARG_MOVES: &str = "moves";
    /// `{ $level }`.
    pub const ARG_LEVEL: &str = "level";
    /// `{ $worse }`.
    pub const ARG_WORSE: &str = "worse";
    /// `{ $better }`.
    pub const ARG_BETTER: &str = "better";
    /// `{ $looked }`.
    pub const ARG_LOOKED: &str = "looked";
    /// Separates the moves of one object.
    pub const MOVE_JOIN: &str = ", ";
    /// Values are shown with this many hundredths of precision: the value is multiplied by it,
    /// rounded and divided again.
    pub const ROUNDING: f64 = 100.0;
}

/// Separates the names after `--metric`, so that `--metric cc,mi` names two metrics.
pub const METRIC_LIST_DELIMITER: char = ',';
/// What a missing `layer` or `signature` is in the JSON.
pub const JSON_NULL_TEXT: &str = "null";
/// What a control character in a text of the project becomes.
pub const CONTROL_REPLACEMENT: char = ' ';
/// Number of arguments that name a violation and the first place of its reference.
pub const PLACE_ARGS: usize = 5;
/// Puts the entries of a list below its heading.
pub const LIST_INDENT: &str = "  ";
/// The indent of a list whose lines start at the left edge, as in Markdown.
pub const NO_INDENT: &str = "";
/// Between the flags of one module in the text of `modules`.
pub const FLAG_JOIN: &str = ", ";
/// Before the flags of a module in the text of `modules`.
pub const FLAG_PREFIX: &str = "  ";
/// Before the layer of a module in the text of `modules`.
pub const LAYER_PREFIX: &str = " ";
/// Thousandths in one hundredth, the step the text of `modules` shows.
pub const STABILITY_STEP: u64 = 10;
/// Half a step, added before the division so that the hundredths are rounded like in the UI.
pub const STABILITY_HALF_STEP: u64 = 5;
/// Hundredths in one whole.
pub const STABILITY_HUNDRED: u64 = 100;
/// Digits after the separator in the text of a stability.
pub const STABILITY_DIGITS: usize = 2;
/// Joins the modules of the way round a ring in a line of the terminal.
pub const CHAIN_JOIN: &str = " -> ";
/// Separates the title of an annotation from its text.
pub const TITLE_SEPARATOR: &str = " ";

/// The `kind` of a place of `preview-rename` that is a declaration, not a usage.
pub const KIND_DECLARATION: &str = "declaration";

/// Names, fields and numbers of the texts of `scans`, `compare` and `change` (ADR 0097).
pub mod change {
    /// The names of the arguments of the texts of this module.
    pub mod name {
        pub const COUNT: &str = "count";
        pub const KEEP: &str = "keep";
        pub const AVERAGE: &str = "average";
        pub const SNAPSHOT: &str = "snapshot";
        pub const CREATED: &str = "created";
        pub const MODE: &str = "mode";
        pub const FILES: &str = "files";
        pub const CHANGED: &str = "changed";
        pub const DURATION: &str = "duration";
        pub const COMMIT: &str = "commit";
        pub const VERSION: &str = "version";
        pub const ORIGIN: &str = "origin";
        pub const BRANCH: &str = "branch";
        pub const TAG: &str = "tag";
        pub const SYMBOLS: &str = "symbols";
        pub const CONFIRMED: &str = "confirmed";
        pub const LANGUAGES: &str = "languages";
        pub const LANGUAGE: &str = "language";
        pub const LOC: &str = "loc";
        pub const MS: &str = "ms";
        pub const STEP: &str = "step";
        pub const STEPS: &str = "steps";
        pub const BASE: &str = "base";
        pub const BASE_TIME: &str = "base_time";
        pub const TARGET: &str = "target";
        pub const TARGET_TIME: &str = "target_time";
        pub const ADDED: &str = "added";
        pub const REMOVED: &str = "removed";
        pub const MOVED: &str = "moved";
        pub const KIND: &str = "kind";
        pub const NAME: &str = "name";
        pub const PATH: &str = "path";
        pub const FROM: &str = "from";
        pub const TO: &str = "to";
        pub const OUTCOME: &str = "outcome";
        pub const PUBLIC: &str = "public";
        pub const CERTAIN: &str = "certain";
        pub const PROBABLE: &str = "probable";
        pub const TIMES: &str = "times";
        pub const OPEN_CERTAIN: &str = "open_certain";
        pub const OPEN_PROBABLE: &str = "open_probable";
        pub const BRIDGED: &str = "bridged";
        pub const OPEN_BRIDGED: &str = "open_bridged";
        pub const RULE: &str = "rule";
        pub const CONTRACT: &str = "contract";
        pub const CAUSE: &str = "cause";
        pub const LINE: &str = "line";
        pub const STATUS: &str = "status";
        pub const SYMBOL: &str = "symbol";
        pub const HOLDER: &str = "holder";
        pub const NOTE: &str = "note";
        pub const REASON: &str = "reason";
        pub const REASONS: &str = "reasons";
    }
    /// The fields of the answer that only this module reads.
    pub mod field_name {
        /// The levels of attention of the listed symbols (ADR 0291).
        pub const RISK: &str = "risk";
        pub const LEVEL: &str = "level";
        pub const REASON: &str = "reason";
        pub const SCANS: &str = "scans";
        pub const SNAPSHOTS: &str = "snapshots";
        pub const SYMBOLS: &str = "symbols";
        pub const CONFIRMED: &str = "confirmed";
        pub const LANGUAGES: &str = "languages";
        pub const LANGUAGE: &str = "language";
        pub const LOC: &str = "loc";
        pub const KEEP: &str = "keep";
        pub const AVERAGE: &str = "average_ms";
        pub const SNAPSHOT: &str = "snapshot";
        pub const CREATED: &str = "created";
        pub const MODE: &str = "mode";
        pub const FILES: &str = "files";
        pub const FILES_CHANGED: &str = "files_changed";
        pub const DURATION: &str = "duration_ms";
        pub const STEP: &str = "step";
        pub const STEPS: &str = "steps";
        pub const COMMIT: &str = "commit";
        pub const PROGRAM_VERSION: &str = "program_version";
        pub const ORIGIN: &str = "origin";
        pub const BRANCH: &str = "branch";
        pub const TAG: &str = "tag";
        pub const BASE: &str = "base";
        pub const TARGET: &str = "target";
        pub const ADDED: &str = "added";
        pub const REMOVED: &str = "removed";
        pub const CHANGED: &str = "changed";
        pub const MOVED: &str = "moved";
        pub const REASONS: &str = "reasons";
        pub const NARROWED: &str = "narrowed";
        pub const CRITICAL: &str = "critical";
        pub const OUTCOME: &str = "outcome";
        pub const LAYERS: &str = "layers";
        pub const NEW_VIOLATIONS: &str = "new_violations";
        pub const NEW_CYCLES: &str = "new_cycles";
        pub const TO: &str = "to";
        pub const SUMMARY: &str = "summary";
        pub const CHANGED_SYMBOLS: &str = "changed_symbols";
        pub const PUBLIC_SYMBOLS: &str = "public_symbols";
        pub const USAGES_CERTAIN: &str = "usages_certain";
        pub const USAGES_PROBABLE: &str = "usages_probable";
        pub const USAGES_NOT_TOUCHED: &str = "usages_not_touched";
        pub const USAGES_NOT_TOUCHED_PROBABLE: &str = "usages_not_touched_probable";
        pub const USAGES_BRIDGED: &str = "usages_bridged";
        pub const USAGES_NOT_TOUCHED_BRIDGED: &str = "usages_not_touched_bridged";
        /// The consumers of a symbol over a bridge rule, apart from its usages.
        pub const BRIDGED: &str = "bridged";
        pub const CONFIDENCE: &str = "confidence";
        pub const IMPACT: &str = "impact";
        pub const CAUSE: &str = "cause";
        pub const IS_CUT: &str = "is_cut";
        pub const STATUS: &str = "status";
        pub const SYMBOL: &str = "symbol";
        pub const BASE_SYMBOL: &str = "base";
        pub const TARGET_SYMBOL: &str = "target";
    }

    pub const SECONDS_PER_DAY: i64 = 86_400;
    pub const SECONDS_PER_HOUR: i64 = 3_600;
    pub const SECONDS_PER_MINUTE: i64 = 60;
    pub const REASON_SEPARATOR: &str = ", ";
    /// The level of attention that the Markdown lists (ADR 0291).
    pub const RISK_LEVEL_HIGH: &str = "high";
    /// Separates the reasons of a level of attention in a line of the Markdown.
    pub const RISK_REASON_SEPARATOR: &str = "; ";
    /// The `cause` of a symbol that is gone, as the answer says it.
    pub const REMOVED_CAUSE: &str = "removed";
    /// The `status` of a usage whose holder is untouched, as the answer says it.
    pub const NOT_TOUCHED_STATUS: &str = "not_touched";
    /// The `confidence` of a usage that is only probable, as the answer says it.
    pub const PROBABLE_CONFIDENCE: &str = "probable";
    pub const BACKTICK: char = '`';
    pub const APOSTROPHE: &str = "'";
    pub const ERA_DAYS: i64 = 146_097;
    pub const EPOCH_SHIFT: i64 = 719_468;
    pub const YEAR_DAYS: i64 = 365;
    pub const FOUR_YEARS_DAYS: i64 = 1_460;
    pub const CENTURY_DAYS: i64 = 36_524;
    pub const MONTH_CYCLE_MONTHS: i64 = 5;
    pub const MONTH_CYCLE_DAYS: i64 = 153;
    pub const MONTH_OFFSET: i64 = 2;
    pub const MARCH_BASED_NEW_YEAR: i64 = 10;
    pub const MARCH: i64 = 3;
    pub const MONTHS_SHIFT_BACK: i64 = 9;
    pub const YEARS_PER_ERA: i64 = 400;
    pub const LEAP_CYCLE: i64 = 4;
    pub const CENTURY: i64 = 100;
    /// Number of list sections of `compare`.
    pub const LIST_SECTIONS: usize = 4;
    /// Number of arguments of the summary text.
    pub const SUMMARY_ARGUMENTS: usize = 8;
    /// The arguments of the texts about the uses over a bridge: how many, how many not touched.
    pub const BRIDGE_ARGUMENTS: usize = 2;
    /// Separates year, month and day.
    pub const DATE_SEPARATOR: &str = "-";
    /// Separates the date from the time.
    pub const DATE_TIME_SEPARATOR: &str = " ";
    /// Separates hour and minute.
    pub const TIME_SEPARATOR: &str = ":";
    /// Digits of a year.
    pub const YEAR_WIDTH: usize = 4;
    /// Digits of month, day, hour and minute.
    pub const PAIR_WIDTH: usize = 2;
    /// Fills a number up to its width.
    pub const ZERO_DIGIT: &str = "0";
}

/// What starts a finding in a Markdown list (ADR 0159).
pub const MARKDOWN_BULLET: &str = "- ";
/// What joins the parts of a finding in a Markdown list.
pub const MARKDOWN_JOIN: &str = " · ";
/// What puts a code or a place in a code span of Markdown.
pub const MARKDOWN_CODE: &str = "`";
/// Separates the file from the line in a place.
pub const PLACE_SEPARATOR: &str = ":";
/// The separators of a qualified name, `::` before `.`.
pub const NAME_SEPARATORS: [&str; 2] = ["::", "."];
/// The schema of the SARIF of `check`.
pub const SARIF_SCHEMA: &str = "https://json.schemastore.org/sarif-2.1.0.json";
/// The version of the SARIF format.
pub const SARIF_VERSION: &str = "2.1.0";
/// The name of the tool in the SARIF of `check`.
pub const SARIF_TOOL: &str = "codeskimr";
/// The SARIF level of a finding of severity error (ADR 0161).
pub const SARIF_LEVEL_ERROR: &str = "error";
/// The SARIF level of a finding of severity warning.
pub const SARIF_LEVEL_WARNING: &str = "warning";
/// The SARIF level of a finding of severity info.
pub const SARIF_LEVEL_NOTE: &str = "note";
/// The base of the file addresses in SARIF: the folder of the project.
pub const SARIF_SRCROOT: &str = "%SRCROOT%";

/// SARIF: the kind of the suppression of a known finding.
pub(crate) const SARIF_EXTERNAL: &str = "external";

/// The bytes besides letters and digits that a path keeps in a SARIF URI: the unreserved marks of
/// RFC 3986 and the folder separator.
pub(crate) const URI_KEPT: [u8; 5] = *b"-._~/";

/// The escape mark of a percent-encoded byte, the radix of its digits and the size of a nibble.
pub(crate) const URI_ESCAPE: char = '%';
pub(crate) const HEX_RADIX: u32 = 16;
pub(crate) const NIBBLE_BITS: u32 = 4;
pub(crate) const NIBBLE_MASK: u8 = 0x0F;

/// The member of a SARIF document that names its schema, and the separator between the name of a
/// function and the text of the rule in a message.
pub(crate) const SARIF_SCHEMA_KEY: &str = "$schema";
pub(crate) const SARIF_MESSAGE_SEPARATOR: &str = ": ";

/// Joins the names of a list in a line of text.
pub const NAME_LIST_SEPARATOR: &str = ", ";
/// The tenths of a percent in one percent.
pub const TENTHS_PER_PERCENT: u32 = 10;
/// The stable code of the reason "the caller may not start indexers" in the JSON of a scan (ADR 0162).
pub const LEVEL2_CODE_NOT_PERMITTED: &str = "not_permitted";
/// The code of the reason "level 2 is not enabled and confirmed".
pub const LEVEL2_CODE_NOT_CONFIRMED: &str = "not_confirmed";
/// The code of the reason "the indexer or its toolchain is missing or too old".
pub const LEVEL2_CODE_UNAVAILABLE: &str = "unavailable";
/// The code of the reason "the folder holds none of the files the indexer needs".
pub const LEVEL2_CODE_NO_PROJECT_FILE: &str = "no_project_file";
/// The code of the reason "every file changed since the scan".
pub const LEVEL2_CODE_STALE: &str = "stale";
/// The code of the reason "the scan was cancelled".
pub const LEVEL2_CODE_CANCELLED: &str = "cancelled";
/// The code of the reason "the index holds too little material for a verdict" (ADR 0170).
pub const LEVEL2_CODE_TOO_LITTLE_MATERIAL: &str = "too_little_material";
/// The code of the reason "the run failed"; its parameter `code` is the error code.
pub const LEVEL2_CODE_FAILED: &str = "failed";
/// The key of the list of languages of level 2 and of the reason of a line in the JSON of a scan.
pub const JSON_LEVEL2: &str = "level2";
/// The key of the reason of a line of level 2 in the JSON of a scan.
pub const JSON_REASON: &str = "reason";

/// Sub-command that finds the shortest call path between two symbols (ADR 0217).
pub const COMMAND_PATH: &str = "path";
/// Option of `path`: the symbol the path starts at.
pub const ARG_PATH_FROM: &str = "from";
/// Option of `path`: the symbol the path ends at.
pub const ARG_PATH_TO: &str = "to";
/// Placeholder shown for a symbol of `path`.
pub const VALUE_PATH_SYMBOL: &str = "SYMBOL";

/// What `path` reads of the answer and puts into its texts (ADR 0217).
pub mod path_text {
    /// Between the symbols of a path in the head of a route.
    pub const CHAIN_ARROW: &str = " -> ";
    /// Between the layers a route crosses.
    pub const LAYER_JOIN: &str = " -> ";
    /// The arguments of the texts.
    pub mod name {
        pub const NUMBER: &str = "number";
        pub const LENGTH: &str = "length";
        pub const CONFIDENCE: &str = "confidence";
        pub const CHAIN: &str = "chain";
        pub const LAYERS: &str = "layers";
        pub const FROM: &str = "from";
        pub const TO: &str = "to";
        pub const PATH: &str = "path";
        pub const LINE: &str = "line";
        pub const DEPTH: &str = "depth";
        pub const ALTERNATIVES: &str = "alternatives";
    }
    /// The fields of the answer this module reads.
    pub mod field {
        pub const ROUTES: &str = "routes";
        pub const STEPS: &str = "steps";
        pub const LENGTH: &str = "length";
        pub const CONFIDENCE: &str = "confidence";
        pub const LAYERS: &str = "layers";
        pub const CALLER: &str = "caller";
        pub const CALLEE: &str = "callee";
        pub const QUALIFIED_NAME: &str = "qualified_name";
        pub const PATH: &str = "path";
        pub const LINE: &str = "line";
        pub const ALTERNATIVES: &str = "alternatives";
        pub const DEPTH: &str = "depth";
        pub const CUT: &str = "cut";
    }
}

/// Option of `tests`: the symbol whose tests are listed.
pub const ARG_TESTS_SYMBOL: &str = "symbol";
/// Placeholder shown for it.
pub const VALUE_TESTS_SYMBOL: &str = "SYMBOL";
/// Option of `tests`: which symbols the list holds.
pub const ARG_TESTS_FILTER: &str = "filter";
/// Placeholder shown for it.
pub const VALUE_TESTS_FILTER: &str = "FILTER";
/// The filters the command line accepts.
pub const TESTS_FILTERS: &[&str] = &["needs_test", "not_reached", "indirect", "all"];
/// Option of `tests`: only symbols with this visibility.
pub const ARG_TESTS_VISIBILITY: &str = "visibility";
/// Placeholder shown for it.
pub const VALUE_TESTS_VISIBILITY: &str = "VISIBILITY";
/// Option of `tests`: count only ways of certain references.
pub const ARG_TESTS_ONLY_CHECKED: &str = "only-checked";
/// Option of `tests`: the column to sort by.
pub const ARG_TESTS_SORT: &str = "sort";
/// Placeholder shown for it.
pub const VALUE_TESTS_SORT: &str = "COLUMN";
/// The columns the command line accepts.
pub const TESTS_COLUMNS: &[&str] = &["name", "path", "visibility", "usages", "state"];
/// Option of `tests`: the largest value first.
pub const ARG_TESTS_DESCENDING: &str = "descending";
/// Name of the command that shows the drift of the architecture (ADR 0219).
pub const COMMAND_DRIFT: &str = "drift";
/// Option: the last days the drift shows.
pub const ARG_DRIFT_WINDOW: &str = "window";
/// Option: how the points of the drift are put together.
pub const ARG_DRIFT_GROUP: &str = "group";
/// Value name of a number of days.
pub const VALUE_DAYS: &str = "DAYS";
/// Value name of a grouping.
pub const VALUE_GROUPING: &str = "GROUPING";
/// The words of `--group`, the same as the groupings of the drift report.
pub const DRIFT_GROUPS: [&str; 3] = ["scan", "day", "week"];

/// Names in the answer of the drift report and in the texts made from it.
pub mod drift {
    use codeskimr_codes::i18n;

    /// Field: how many scans are in the window.
    pub const SCANS: &str = "scans";
    /// Field: the grouping of the series.
    pub const GROUPING: &str = "grouping";
    /// Field: the rows of the table.
    pub const ROWS: &str = "rows";
    /// Field: the markers.
    pub const MARKERS: &str = "markers";
    /// Field: the figure of a row.
    pub const FIGURE: &str = "figure";
    /// Field: the newest value of a row.
    pub const NOW: &str = "now";
    /// Field: the value 30 days ago.
    pub const DAYS_30: &str = "days_30";
    /// Field: the value 6 months ago.
    pub const DAYS_180: &str = "days_180";
    /// Field: the verdict of a row.
    pub const VERDICT: &str = "verdict";
    /// Field: the time of a marker.
    pub const AT: &str = "at";
    /// Field: the kind of a marker.
    pub const KIND: &str = "kind";
    /// Field: the version of the program of a marker.
    pub const PROGRAM_VERSION: &str = "program_version";
    /// Field: the time of the first scan with a point.
    pub const FIRST_AT: &str = "first_at";
    /// The kind of a marker for a new program version.
    pub const KIND_VERSION: &str = "program_version";

    /// Argument `{ $scans }`.
    pub const ARG_SCANS: &str = "scans";
    /// Argument `{ $grouping }`.
    pub const ARG_GROUPING: &str = "grouping";
    /// Argument `{ $figure }`.
    pub const ARG_FIGURE: &str = "figure";
    /// Argument `{ $now }`.
    pub const ARG_NOW: &str = "now";
    /// Argument `{ $month }`.
    pub const ARG_MONTH: &str = "month";
    /// Argument `{ $half }`.
    pub const ARG_HALF: &str = "half";
    /// Argument `{ $verdict }`.
    pub const ARG_VERDICT: &str = "verdict";
    /// Argument `{ $time }`.
    pub const ARG_TIME: &str = "time";
    /// Argument `{ $version }`.
    pub const ARG_VERSION: &str = "version";

    /// The text of each figure, by the word in the answer.
    pub const FIGURES: [(&str, &str); 4] = [
        ("layer_violations_new", i18n::DRIFT_FIGURE_LAYER_NEW),
        ("layer_violations_old", i18n::DRIFT_FIGURE_LAYER_OLD),
        ("module_cycles", i18n::DRIFT_FIGURE_CYCLES),
        ("coupling_ce", i18n::DRIFT_FIGURE_COUPLING),
    ];
    /// The text of each verdict, by the word in the answer.
    pub const VERDICTS: [(&str, &str); 4] = [
        ("better", i18n::DRIFT_VERDICT_BETTER),
        ("worse", i18n::DRIFT_VERDICT_WORSE),
        ("same", i18n::DRIFT_VERDICT_SAME),
        ("unknown", i18n::DRIFT_VERDICT_UNKNOWN),
    ];
}
