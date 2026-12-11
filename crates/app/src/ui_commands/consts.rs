//! Fixed values of the commands the browser UI uses.

use codeskimr_application::ports::McpLogLevel;
use codeskimr_codes::i18n;

/// Id of the command that lists the projects.
pub const PROJECTS_LIST: &str = "projects.list";
/// Id of the command that registers a project and scans it.
pub const PROJECTS_ADD: &str = "projects.add";
/// Id of the command that scans a registered project again.
pub const PROJECTS_RESCAN: &str = "projects.rescan";
/// Id of the command that removes a project from the app.
pub const PROJECTS_REMOVE: &str = "projects.remove";
/// Id of the command that renames a project.
pub const PROJECTS_RENAME: &str = "projects.rename";
/// Title key of `projects.rename`.
pub const RENAME_TITLE: &str = i18n::COMMAND_PROJECTS_RENAME_TITLE;
/// Description key of `projects.rename`.
pub const RENAME_DESCRIPTION: &str = i18n::COMMAND_PROJECTS_RENAME_DESCRIPTION;
/// Id of the command that tells the name a source would get.
pub const PROJECTS_SUGGEST_NAME: &str = "projects.suggest_name";
/// Title key of `projects.suggest_name`.
pub const SUGGEST_NAME_TITLE: &str = i18n::COMMAND_PROJECTS_SUGGEST_NAME_TITLE;
/// Description key of `projects.suggest_name`.
pub const SUGGEST_NAME_DESCRIPTION: &str = i18n::COMMAND_PROJECTS_SUGGEST_NAME_DESCRIPTION;
/// Id of the command that tells whether a folder dialog exists on this machine.
pub const PROJECTS_FOLDER_DIALOG: &str = "projects.folder_dialog";
/// Id of the command that shows the folder dialog.
pub const PROJECTS_PICK_FOLDER: &str = "projects.pick_folder";

/// Id of the command that checks the tools of a project.
pub const PROJECTS_TOOLS: &str = "projects.tools";
/// Title key of `projects.tools`.
pub const TOOLS_TITLE: &str = i18n::COMMAND_PROJECTS_TOOLS_TITLE;
/// Description key of `projects.tools`.
pub const TOOLS_DESCRIPTION: &str = i18n::COMMAND_PROJECTS_TOOLS_DESCRIPTION;
/// Id of the command that lists the indexers of this machine.
pub const TOOLS_INDEXERS: &str = "tools.indexers";
/// Title key of `tools.indexers`.
pub const INDEXERS_TITLE: &str = i18n::COMMAND_TOOLS_INDEXERS_TITLE;
/// Description key of `tools.indexers`.
pub const INDEXERS_DESCRIPTION: &str = i18n::COMMAND_TOOLS_INDEXERS_DESCRIPTION;
/// Id of the command that reports where level 2 stands for a project (ADR 0071).
pub const LEVEL2_STATUS: &str = "level2.status";
/// Title key of `level2.status`.
pub const LEVEL2_STATUS_TITLE: &str = i18n::COMMAND_LEVEL2_STATUS_TITLE;
/// Description key of `level2.status`.
pub const LEVEL2_STATUS_DESCRIPTION: &str = i18n::COMMAND_LEVEL2_STATUS_DESCRIPTION;
/// Id of the command that takes the level 2 confirmation of a project back (ADR 0071).
pub const LEVEL2_REVOKE: &str = "level2.revoke";
/// Title key of `level2.revoke`.
pub const LEVEL2_REVOKE_TITLE: &str = i18n::COMMAND_LEVEL2_REVOKE_TITLE;
/// Description key of `level2.revoke`.
pub const LEVEL2_REVOKE_DESCRIPTION: &str = i18n::COMMAND_LEVEL2_REVOKE_DESCRIPTION;
/// Id of the command that cancels a running scan.
pub const PROJECTS_CANCEL: &str = "projects.cancel";

/// Id of the command that returns the explorer tree.
pub const EXPLORER_OUTLINE: &str = "explorer.outline";
/// Id of the command that compares the code of two symbols or places (ADR 0154).
pub const SYMBOLS_COMPARE: &str = "symbols.compare";
/// Title key of `symbols.compare`.
pub const SYMBOLS_COMPARE_TITLE: &str = i18n::COMMAND_SYMBOLS_COMPARE_TITLE;
/// Description key of `symbols.compare`.
pub const SYMBOLS_COMPARE_DESCRIPTION: &str = i18n::COMMAND_SYMBOLS_COMPARE_DESCRIPTION;
/// Label of a row of the comparison with the same line on both sides.
pub const ROW_EQUAL: &str = "equal";
/// Label of a row with a line on the left side only.
pub const ROW_REMOVED: &str = "removed";
/// Label of a row with a line on the right side only.
pub const ROW_ADDED: &str = "added";
/// Label of a row with different lines on both sides.
pub const ROW_CHANGED: &str = "changed";
/// Id of the command that explains the code of a symbol (ADR 0158).
pub const SYMBOLS_EXPLAIN: &str = "symbols.explain";
/// Title key of `symbols.explain`.
pub const SYMBOLS_EXPLAIN_TITLE: &str = i18n::COMMAND_SYMBOLS_EXPLAIN_TITLE;
/// Description key of `symbols.explain`.
pub const SYMBOLS_EXPLAIN_DESCRIPTION: &str = i18n::COMMAND_SYMBOLS_EXPLAIN_DESCRIPTION;
/// Most lines of a file that the explanation reads; a longer file is not covered.
pub const EXPLAIN_FILE_MAX_LINES: u32 = 100_000;
/// Id of the command that explains the code of a symbol with an AI provider (ADR 0187).
pub const SYMBOLS_EXPLAIN_AI: &str = "symbols.explain_ai";
/// Title key of `symbols.explain_ai`.
pub const SYMBOLS_EXPLAIN_AI_TITLE: &str = i18n::COMMAND_SYMBOLS_EXPLAIN_AI_TITLE;
/// Description key of `symbols.explain_ai`.
pub const SYMBOLS_EXPLAIN_AI_DESCRIPTION: &str = i18n::COMMAND_SYMBOLS_EXPLAIN_AI_DESCRIPTION;
/// Name of the log event that tells a text was sent to an AI provider (ADR 0187).
pub const LOG_AI_EXPLAIN_SENT: &str = "ai_explain_sent";
/// The word the answer names the AI view by.
pub const MODE_AI: &str = "ai";
/// The word the answer names the provider Anthropic by.
pub const PROVIDER_ANTHROPIC: &str = "anthropic";
/// The word the answer names a local model by.
pub const PROVIDER_LOCAL: &str = "local";
/// The word the answer names a missing provider by.
pub const PROVIDER_NONE: &str = "none";
/// The word the answer names the flow view by.
pub const MODE_FLOW: &str = "flow";
/// The mode of `symbols.explain` that answers with the code alone (ADR 0158).
pub const MODE_CODE: &str = "code";
/// What joins the lines of a file into its text.
pub const LINE_JOIN: &str = "\n";
/// Label of the entry node of a flow graph.
pub const NODE_START: &str = "start";
/// Label of a node with statements that run one after the other.
pub const NODE_STEP: &str = "step";
/// Label of a node with a condition or a `switch`.
pub const NODE_DECISION: &str = "decision";
/// Label of the head of a loop.
pub const NODE_LOOP: &str = "loop";
/// Label of the `try` of a `try` statement.
pub const NODE_GUARD: &str = "guard";
/// Label of a `return`.
pub const NODE_RETURN: &str = "return";
/// Label of a `throw`.
pub const NODE_THROW: &str = "throw";
/// Label of the exit node of a flow graph.
pub const NODE_END: &str = "end";
/// Label of an edge that goes on with what follows.
pub const EDGE_NEXT: &str = "next";
/// Label of an edge for a condition that holds or a loop that runs again.
pub const EDGE_YES: &str = "yes";
/// Label of an edge for a condition that does not hold or a loop that is over.
pub const EDGE_NO: &str = "no";
/// Label of an edge to a case of a `switch`.
pub const EDGE_CASE: &str = "case";
/// Label of an edge to the handler of an exception.
pub const EDGE_HANDLER: &str = "handler";
/// Label of an edge back to the head of a loop.
pub const EDGE_BACK: &str = "back";
/// Id of the command that returns one symbol of the explorer.
pub const EXPLORER_SYMBOL: &str = "explorer.symbol";

/// Id of the command that returns the source of one symbol.
pub const EXPLORER_SOURCE: &str = "explorer.source";
/// Title key of `explorer.source`.
pub const SOURCE_TITLE: &str = i18n::COMMAND_EXPLORER_SOURCE_TITLE;
/// Description key of `explorer.source`.
pub const SOURCE_DESCRIPTION: &str = i18n::COMMAND_EXPLORER_SOURCE_DESCRIPTION;
/// Most lines of one declaration that `explorer.source` returns: a safety cap far above any real
/// declaration, so the code is not cut in practice (#1337).
pub const SOURCE_MAX_LINES: u32 = 100_000;
/// Largest file that `explorer.source` reads, in bytes: 16 MiB (#1339).
pub const SOURCE_MAX_BYTES: u64 = 16_777_216;
/// The most places in a declaration where a symbol is named that the source column gets.
pub const SOURCE_MAX_SPANS: usize = 4_000;

/// Id of the command that places the layers of the dependency map.
pub const GRAPH_LAYERS: &str = "graph.layers";
/// Title key of `graph.layers`.
pub const GRAPH_TITLE: &str = i18n::COMMAND_GRAPH_LAYERS_TITLE;
/// Description key of `graph.layers`.
pub const GRAPH_DESCRIPTION: &str = i18n::COMMAND_GRAPH_LAYERS_DESCRIPTION;

/// Id of the command behind the tab "Modules" of the dependency map (ADR 0108).
pub const GRAPH_MODULES: &str = "graph.modules";
/// Title key of `graph.modules`.
pub const GRAPH_MODULES_TITLE: &str = i18n::COMMAND_GRAPH_MODULES_TITLE;
/// Description key of `graph.modules`.
pub const GRAPH_MODULES_DESCRIPTION: &str = i18n::COMMAND_GRAPH_MODULES_DESCRIPTION;

/// Id of the command that lists the places of one dependency between two modules (ADR 0108).
pub const GRAPH_MODULE_PLACES: &str = "graph.module_places";
/// Id of the command `graph.files`.
pub const GRAPH_FILES: &str = "graph.files";
/// Title key of `graph.files`.
pub const GRAPH_FILES_TITLE: &str = i18n::COMMAND_GRAPH_FILES_TITLE;
/// Description key of `graph.files`.
pub const GRAPH_FILES_DESCRIPTION: &str = i18n::COMMAND_GRAPH_FILES_DESCRIPTION;
/// Title key of `graph.module_places`.
pub const GRAPH_MODULE_PLACES_TITLE: &str = i18n::COMMAND_GRAPH_MODULE_PLACES_TITLE;
/// Description key of `graph.module_places`.
pub const GRAPH_MODULE_PLACES_DESCRIPTION: &str = i18n::COMMAND_GRAPH_MODULE_PLACES_DESCRIPTION;

/// Id of the command of the quick search.
pub const SEARCH_QUERY: &str = "search.query";
/// Most hits the quick search returns.
pub const SEARCH_LIMIT: u32 = 50;
/// The fewest hits a project gets in a search over all projects.
pub const SEARCH_MIN_SHARE: u32 = 5;
/// The most files a search returns.
pub const SEARCH_FILE_LIMIT: u32 = 10;
/// Title key of `search.query`.
pub const SEARCH_TITLE: &str = i18n::COMMAND_SEARCH_QUERY_TITLE;
/// Description key of `search.query`.
pub const SEARCH_DESCRIPTION: &str = i18n::COMMAND_SEARCH_QUERY_DESCRIPTION;

/// Id of the command of the usages screen.
pub const USAGES_QUERY: &str = "usages.query";
/// Title key of `usages.query`.
pub const USAGES_TITLE: &str = i18n::COMMAND_USAGES_QUERY_TITLE;
/// Description key of `usages.query`.
pub const USAGES_DESCRIPTION: &str = i18n::COMMAND_USAGES_QUERY_DESCRIPTION;
/// Most references and symbols of one walk that `usages.query` returns.
pub const USAGES_LIMIT: u32 = 500;
/// Id of the command that returns the code lines of the hits of a usages query.
pub const USAGES_CODE: &str = "usages.code";
/// Title key of `usages.code`.
pub const USAGES_CODE_TITLE: &str = i18n::COMMAND_USAGES_CODE_TITLE;
/// Description key of `usages.code`.
pub const USAGES_CODE_DESCRIPTION: &str = i18n::COMMAND_USAGES_CODE_DESCRIPTION;
/// Most hits `usages.code` reads a line for; the hit list shows the first ones.
pub const USAGES_CODE_MAX_HITS: usize = 200;
/// Most lines `usages.code` reads from one file to reach all its hits; hits further down get no code.
pub const USAGES_CODE_MAX_SPAN: u32 = 5_000;
/// Most characters of one code line `usages.code` returns.
pub const USAGES_CODE_MAX_CHARS: usize = 240;
/// State of level 2 when no hit of the answer was verified by an indexer (ADR 0033): level 2 is off,
/// was not run, or did not reach the symbol.
pub const LEVEL2_UNAVAILABLE: &str = "unavailable";
/// State of level 2 when at least one hit of the answer was verified by an indexer.
pub const LEVEL2_ACTIVE: &str = "active";

/// Id of the command of the status bar.
pub const STATUS_INFO: &str = "status.info";
/// Title key of `status.info`.
pub const STATUS_TITLE: &str = i18n::COMMAND_STATUS_INFO_TITLE;
/// Description key of `status.info`.
pub const STATUS_DESCRIPTION: &str = i18n::COMMAND_STATUS_INFO_DESCRIPTION;
/// The version of the program, as `codeskimr --version` prints it.
pub const PROGRAM_VERSION: &str = env!("CARGO_PKG_VERSION");
/// Bytes in a megabyte, for the memory shown in the status bar.
pub const BYTES_PER_MEGABYTE: u64 = 1_048_576;

/// Shortcut of the new-project form.
pub const SHORTCUT_NEW: &str = "N";
/// Shortcut of the re-scan.
pub const SHORTCUT_RESCAN: &str = "R";

/// Title key of `projects.list`.
pub const LIST_TITLE: &str = i18n::COMMAND_PROJECTS_LIST_TITLE;
/// Description key of `projects.list`.
pub const LIST_DESCRIPTION: &str = i18n::COMMAND_PROJECTS_LIST_DESCRIPTION;
/// Title key of `projects.add`.
pub const ADD_TITLE: &str = i18n::COMMAND_PROJECTS_ADD_TITLE;
/// Description key of `projects.add`.
pub const ADD_DESCRIPTION: &str = i18n::COMMAND_PROJECTS_ADD_DESCRIPTION;
/// Title key of `projects.rescan`.
pub const RESCAN_TITLE: &str = i18n::COMMAND_PROJECTS_RESCAN_TITLE;
/// Description key of `projects.rescan`.
pub const RESCAN_DESCRIPTION: &str = i18n::COMMAND_PROJECTS_RESCAN_DESCRIPTION;

/// Title key of `projects.remove`.
pub const REMOVE_TITLE: &str = i18n::COMMAND_PROJECTS_REMOVE_TITLE;
/// Description key of `projects.remove`.
pub const REMOVE_DESCRIPTION: &str = i18n::COMMAND_PROJECTS_REMOVE_DESCRIPTION;

/// Title key of `projects.folder_dialog`.
pub const FOLDER_DIALOG_TITLE: &str = i18n::COMMAND_PROJECTS_FOLDER_DIALOG_TITLE;
/// Description key of `projects.folder_dialog`.
pub const FOLDER_DIALOG_DESCRIPTION: &str = i18n::COMMAND_PROJECTS_FOLDER_DIALOG_DESCRIPTION;
/// Title key of `projects.pick_folder`.
pub const PICK_FOLDER_TITLE: &str = i18n::COMMAND_PROJECTS_PICK_FOLDER_TITLE;
/// Description key of `projects.pick_folder`.
pub const PICK_FOLDER_DESCRIPTION: &str = i18n::COMMAND_PROJECTS_PICK_FOLDER_DESCRIPTION;

/// Title key of `projects.cancel`.
pub const CANCEL_TITLE: &str = i18n::COMMAND_PROJECTS_CANCEL_TITLE;
/// Description key of `projects.cancel`.
pub const CANCEL_DESCRIPTION: &str = i18n::COMMAND_PROJECTS_CANCEL_DESCRIPTION;

/// How a project's source is named on the wire.
pub const KIND_FOLDER: &str = "folder";
/// How a Git source is named on the wire.
pub const KIND_GIT: &str = "git";
/// `database.state` of a project whose file is there.
pub const DATABASE_OK: &str = "ok";
/// `database.state` of a registered project whose file is missing.
pub const DATABASE_MISSING: &str = "missing";
/// `database.state` of a project that is being removed.
pub const DATABASE_REMOVING: &str = "removing";
/// The state of a project file that cannot be opened.
pub const DATABASE_UNREADABLE: &str = "unreadable";

/// Title key of `explorer.outline`.
pub const OUTLINE_TITLE: &str = i18n::COMMAND_EXPLORER_OUTLINE_TITLE;
/// Description key of `explorer.outline`.
pub const OUTLINE_DESCRIPTION: &str = i18n::COMMAND_EXPLORER_OUTLINE_DESCRIPTION;
/// Title key of `explorer.symbol`.
pub const SYMBOL_TITLE: &str = i18n::COMMAND_EXPLORER_SYMBOL_TITLE;
/// Description key of `explorer.symbol`.
pub const SYMBOL_DESCRIPTION: &str = i18n::COMMAND_EXPLORER_SYMBOL_DESCRIPTION;

/// Id of the command that finds the symbol of the newest scan with a qualified name.
pub const EXPLORER_LOCATE: &str = "explorer.locate";
/// Title key of `explorer.locate`.
pub const LOCATE_TITLE: &str = i18n::COMMAND_EXPLORER_LOCATE_TITLE;
/// Description key of `explorer.locate`.
pub const LOCATE_DESCRIPTION: &str = i18n::COMMAND_EXPLORER_LOCATE_DESCRIPTION;

/// Id of the command that says who the caller is.
pub const AUTH_ME: &str = "auth.me";
/// Title key of `auth.me`.
pub const AUTH_ME_TITLE: &str = i18n::COMMAND_AUTH_ME_TITLE;
/// Description key of `auth.me`.
pub const AUTH_ME_DESCRIPTION: &str = i18n::COMMAND_AUTH_ME_DESCRIPTION;

/// Longest chain of enclosing symbols in the breadcrumb.
pub const BREADCRUMB_DEPTH: usize = 8;

/// Rating label of a value within the good range.
pub const RATING_GOOD: &str = "good";
/// Rating label of a value within the medium range.
pub const RATING_MEDIUM: &str = "medium";
/// Rating label of a value beyond the medium range.
pub const RATING_POOR: &str = "poor";

/// Id of the command that exports a project as one HTML page.
pub const EXPORT_HTML: &str = "export.html";
/// Title key of `export.html`.
pub const EXPORT_TITLE: &str = i18n::COMMAND_EXPORT_HTML_TITLE;
/// Description key of `export.html`.
pub const EXPORT_DESCRIPTION: &str = i18n::COMMAND_EXPORT_HTML_DESCRIPTION;
/// Version of the data block inside the export, so the page can refuse data it does not know.
pub const EXPORT_FORMAT: u32 = 1;
/// Folder of the UI folder that holds the export page.
pub const EXPORT_BUNDLE_DIR: &str = "export";
/// The page the export is made from: the built UI in one file, with a place for the data.
pub const EXPORT_BUNDLE_FILE: &str = "export.html";
/// Separator of the paths in the list of embedded UI files.
pub const EXPORT_PATH_SEPARATOR: &str = "/";
/// The place in that file where the data block goes, exactly once.
pub const EXPORT_DATA_PLACEHOLDER: &str = "__CODESKIMR_EXPORT_DATA__";
/// A character that must not stand in the data block as it is: it could end the script element.
pub const EXPORT_ESCAPED_CHAR: char = '<';
/// What takes its place; JSON reads it back as the character.
pub const EXPORT_ESCAPE: &str = "\\u003c";
/// Steps of the walk that counts the direct usages of a symbol: one.
pub const DIRECT_DEPTH: u32 = 1;
/// Steps of the usages walk in the export: only the direct usages. Deeper walks grow with the
/// number of paths, not of symbols (440,000 of 450,000 hits of a 1,286 symbol project were deeper
/// than one step, 150 MB), so they stay with the app. The page offers no deeper select.
pub const EXPORT_DEPTH: u32 = 1;
/// Keys of the usages answer that the export packs: the two walks, their hits and the ends of a hit.
pub const EXPORT_INCOMING: &str = "incoming";
/// See [`EXPORT_INCOMING`].
pub const EXPORT_OUTGOING: &str = "outgoing";
/// See [`EXPORT_INCOMING`].
pub const EXPORT_HITS: &str = "hits";
/// See [`EXPORT_INCOMING`].
pub const EXPORT_FROM: &str = "from";
/// See [`EXPORT_INCOMING`].
pub const EXPORT_TO: &str = "to";
/// Key of the id in a place.
pub const EXPORT_ID: &str = "id";

/// The gap between two rows is divided by this to get the space a layer band adds above and
/// below its boxes.
pub const BAND_PAD_DIVISOR: u32 = 2;
/// The gap between two rows is divided by this to get the vertical gap between two lines of one
/// wrapped row.
pub const LINE_GAP_DIVISOR: u32 = 2;
/// A line of a wrapped row is centred: the free space is divided by this and put on the left.
pub const CENTRE_DIVISOR: u32 = 2;
/// The fewest boxes in a line of a row, whatever the configuration says.
pub const MIN_LINE_BOXES: u32 = 1;
/// Joins the namespaces in the breadcrumb of a type box.
pub const BREADCRUMB_JOIN: &str = " › ";
/// The margin of the picture applies on both sides.
pub const MARGIN_SIDES: u32 = 2;
/// Id of the command that lists the credentials of the Git projects.
pub const CREDENTIALS_LIST: &str = "credentials.list";
/// Id of the command that stores a credential.
pub const CREDENTIALS_SET: &str = "credentials.set";
/// Id of the command that removes a credential.
pub const CREDENTIALS_DELETE: &str = "credentials.delete";
/// Title key of `credentials.list`.
pub const CREDENTIALS_LIST_TITLE: &str = i18n::COMMAND_CREDENTIALS_LIST_TITLE;
/// Description key of `credentials.list`.
pub const CREDENTIALS_LIST_DESCRIPTION: &str = i18n::COMMAND_CREDENTIALS_LIST_DESCRIPTION;
/// Title key of `credentials.set`.
pub const CREDENTIALS_SET_TITLE: &str = i18n::COMMAND_CREDENTIALS_SET_TITLE;
/// Description key of `credentials.set`.
pub const CREDENTIALS_SET_DESCRIPTION: &str = i18n::COMMAND_CREDENTIALS_SET_DESCRIPTION;
/// Title key of `credentials.delete`.
pub const CREDENTIALS_DELETE_TITLE: &str = i18n::COMMAND_CREDENTIALS_DELETE_TITLE;
/// Description key of `credentials.delete`.
pub const CREDENTIALS_DELETE_DESCRIPTION: &str = i18n::COMMAND_CREDENTIALS_DELETE_DESCRIPTION;

/// Id of the command that starts a sign-in with the device flow.
pub const CREDENTIALS_LOGIN_START: &str = "credentials.login_start";
/// Id of the command that lists the sign-ins of this process.
pub const CREDENTIALS_LOGIN_LIST: &str = "credentials.login_list";
/// Id of the command that stops or forgets a sign-in.
pub const CREDENTIALS_LOGIN_CANCEL: &str = "credentials.login_cancel";
/// Title key of `credentials.login_start`.
pub const CREDENTIALS_LOGIN_START_TITLE: &str = i18n::COMMAND_CREDENTIALS_LOGIN_START_TITLE;
/// Description key of `credentials.login_start`.
pub const CREDENTIALS_LOGIN_START_DESCRIPTION: &str =
    i18n::COMMAND_CREDENTIALS_LOGIN_START_DESCRIPTION;
/// Title key of `credentials.login_list`.
pub const CREDENTIALS_LOGIN_LIST_TITLE: &str = i18n::COMMAND_CREDENTIALS_LOGIN_LIST_TITLE;
/// Description key of `credentials.login_list`.
pub const CREDENTIALS_LOGIN_LIST_DESCRIPTION: &str =
    i18n::COMMAND_CREDENTIALS_LOGIN_LIST_DESCRIPTION;
/// Title key of `credentials.login_cancel`.
pub const CREDENTIALS_LOGIN_CANCEL_TITLE: &str = i18n::COMMAND_CREDENTIALS_LOGIN_CANCEL_TITLE;
/// Description key of `credentials.login_cancel`.
pub const CREDENTIALS_LOGIN_CANCEL_DESCRIPTION: &str =
    i18n::COMMAND_CREDENTIALS_LOGIN_CANCEL_DESCRIPTION;
/// A host for a sign-in must start with this: the device flow sends the code and the token there.
pub const LOGIN_HOST_PREFIX: &str = "https://";

/// Most types drawn on each side of the type in the middle of the map; the rest is counted.
pub const TYPE_SIDE_MAX: usize = 12;
/// The most namespaces drawn on each side of the namespace in the middle.
pub const NAMESPACE_SIDE_MAX: usize = 24;
/// Between the qualified name and the id in the name of a box, if two drawn types share a name.
pub const BOX_ID_SEPARATOR: &str = " #";
/// Row of the types that use the type in the middle.
pub const TYPE_ROW_USERS: u32 = 0;
/// Row of the type in the middle.
pub const TYPE_ROW_FOCUS: u32 = 1;
/// Row of the types the type in the middle uses.
pub const TYPE_ROW_USED: u32 = 2;

/// Id of the command that returns the preferences of the user (theme and language).
pub const PREFERENCES_GET: &str = "preferences.get";
/// Title key of `preferences.get`.
pub const PREFERENCES_GET_TITLE: &str = i18n::COMMAND_PREFERENCES_GET_TITLE;
/// Description key of `preferences.get`.
pub const PREFERENCES_GET_DESCRIPTION: &str = i18n::COMMAND_PREFERENCES_GET_DESCRIPTION;
/// Id of the command that stores the preferences of the user.
pub const PREFERENCES_SET: &str = "preferences.set";
/// Title key of `preferences.set`.
pub const PREFERENCES_SET_TITLE: &str = i18n::COMMAND_PREFERENCES_SET_TITLE;
/// Description key of `preferences.set`.
pub const PREFERENCES_SET_DESCRIPTION: &str = i18n::COMMAND_PREFERENCES_SET_DESCRIPTION;
/// File in the data folder that holds the preferences.
pub const PREFERENCES_FILE: &str = "preferences.json";
/// Id of the command that returns the settings the UI saved (ADR 0103).
pub const UI_SETTINGS_GET: &str = "ui_settings.get";
/// Title key of `ui_settings.get`.
pub const UI_SETTINGS_GET_TITLE: &str = i18n::COMMAND_UI_SETTINGS_GET_TITLE;
/// Description key of `ui_settings.get`.
pub const UI_SETTINGS_GET_DESCRIPTION: &str = i18n::COMMAND_UI_SETTINGS_GET_DESCRIPTION;
/// Id of the command that saves or forgets the memory limit of one indexer.
pub const UI_SETTINGS_SET_INDEXER_MEMORY: &str = "ui_settings.set_indexer_memory";
/// Title key of `ui_settings.set_indexer_memory`.
pub const UI_SETTINGS_SET_INDEXER_MEMORY_TITLE: &str =
    i18n::COMMAND_UI_SETTINGS_SET_INDEXER_MEMORY_TITLE;
/// Description key of `ui_settings.set_indexer_memory`.
pub const UI_SETTINGS_SET_INDEXER_MEMORY_DESCRIPTION: &str =
    i18n::COMMAND_UI_SETTINGS_SET_INDEXER_MEMORY_DESCRIPTION;
/// Id of the command that saves or forgets the value of one setting (ADR 0118).
pub const UI_SETTINGS_SET_VALUE: &str = "ui_settings.set_value";
/// Title key of `ui_settings.set_value`.
pub const UI_SETTINGS_SET_VALUE_TITLE: &str = i18n::COMMAND_UI_SETTINGS_SET_VALUE_TITLE;
/// Description key of `ui_settings.set_value`.
pub const UI_SETTINGS_SET_VALUE_DESCRIPTION: &str = i18n::COMMAND_UI_SETTINGS_SET_VALUE_DESCRIPTION;
/// What a setting row of `settings.effective` says about changing it: counts from the next scan.
pub const EDIT_SCAN: &str = "scan";
/// Counts from the next start.
pub const EDIT_START: &str = "start";
/// Set by a command line flag, which wins; the UI cannot change it.
pub const EDIT_CLI: &str = "cli";
/// Only the configuration file may change it.
pub const EDIT_LOCKED: &str = "locked";
/// Ending of the file a content is written to before it replaces the real one.
pub const TEMP_SUFFIX: &str = ".tmp";
/// Longest name of a theme or a language that is stored.
pub const PREFERENCE_MAX_CHARS: usize = 32;
/// Characters besides lower-case letters and digits that a stored name may contain.
pub const PREFERENCE_EXTRA_CHAR: char = '-';
/// Largest preferences file that is read; anything bigger is ignored.
pub const PREFERENCES_MAX_BYTES: u64 = 4096;
/// Mode of the preferences file: the owner may read and write, nobody else.
#[cfg(unix)]
pub const PREFERENCES_FILE_MODE: u32 = 0o600;
/// Separator in the name of that file.
pub const TEMP_SEPARATOR: &str = ".";

/// Id of the command that proposes layers from the measured dependencies (ADR 0145).
pub const LAYERS_SUGGEST: &str = "layers.suggest";
/// Title key of `layers.suggest`.
pub const LAYERS_SUGGEST_TITLE: &str = i18n::COMMAND_LAYERS_SUGGEST_TITLE;
/// Description key of `layers.suggest`.
pub const LAYERS_SUGGEST_DESCRIPTION: &str = i18n::COMMAND_LAYERS_SUGGEST_DESCRIPTION;

/// Id of the command that shows the layers of a project and the namespaces to build them from.
pub const LAYERS_GET: &str = "layers.get";
/// Title key of `layers.get`.
pub const LAYERS_GET_TITLE: &str = i18n::COMMAND_LAYERS_GET_TITLE;
/// Description key of `layers.get`.
pub const LAYERS_GET_DESCRIPTION: &str = i18n::COMMAND_LAYERS_GET_DESCRIPTION;
/// Kind of a rule in the answer of `rules.show`: the layers of the project.
pub const LAYERS: &str = "layers";
/// Kind of a rule in the answer of `rules.show`: no cycles between modules.
pub const CYCLES: &str = "cycles";
/// Kind of a rule in the answer of `rules.show`: modules that must not use each other.
pub const FORBID: &str = "forbid";
/// Kind of a rule in the answer of `rules.show`: the inside of a module is closed.
pub const PUBLIC_API: &str = "public_api";
/// Id of the command that shows the architecture rules of a project and their violations.
pub const RULES_SHOW: &str = "rules.show";
/// Title key of `rules.show`.
pub const RULES_SHOW_TITLE: &str = i18n::COMMAND_RULES_SHOW_TITLE;
/// Description key of `rules.show`.
pub const RULES_SHOW_DESCRIPTION: &str = i18n::COMMAND_RULES_SHOW_DESCRIPTION;
/// Id of the command that says how many references each rule is about and could judge.
pub const RULES_COVERAGE: &str = "rules.coverage";
/// Title key of `rules.coverage`.
pub const RULES_COVERAGE_TITLE: &str = i18n::COMMAND_RULES_COVERAGE_TITLE;
/// Description key of `rules.coverage`.
pub const RULES_COVERAGE_DESCRIPTION: &str = i18n::COMMAND_RULES_COVERAGE_DESCRIPTION;
/// Id of the command that opens the project file of a folder project.
pub const PROJECT_FILE_OPEN: &str = "project_file.open";
/// Title key of `project_file.open`.
pub const PROJECT_FILE_OPEN_TITLE: &str = i18n::COMMAND_PROJECT_FILE_OPEN_TITLE;
/// Description key of `project_file.open`.
pub const PROJECT_FILE_OPEN_DESCRIPTION: &str = i18n::COMMAND_PROJECT_FILE_OPEN_DESCRIPTION;
/// Id of the command that holds the state of the rules: every violation counts as old burden.
pub const RULES_HOLD: &str = "rules.hold";
/// Title key of `rules.hold`.
pub const RULES_HOLD_TITLE: &str = i18n::COMMAND_RULES_HOLD_TITLE;
/// Description key of `rules.hold`.
pub const RULES_HOLD_DESCRIPTION: &str = i18n::COMMAND_RULES_HOLD_DESCRIPTION;
/// Id of the command that lists the entries of the held state of the rules (ADR 0176).
pub const RULES_BASELINE_ENTRIES: &str = "rules.baseline_entries";
/// Title key of `rules.baseline_entries`.
pub const RULES_BASELINE_ENTRIES_TITLE: &str = i18n::COMMAND_RULES_BASELINE_ENTRIES_TITLE;
/// Description key of `rules.baseline_entries`.
pub const RULES_BASELINE_ENTRIES_DESCRIPTION: &str =
    i18n::COMMAND_RULES_BASELINE_ENTRIES_DESCRIPTION;
/// Id of the command that removes entries from the held state of the rules (ADR 0176).
pub const RULES_BASELINE_EDIT: &str = "rules.baseline_edit";
/// Title key of `rules.baseline_edit`.
pub const RULES_BASELINE_EDIT_TITLE: &str = i18n::COMMAND_RULES_BASELINE_EDIT_TITLE;
/// Description key of `rules.baseline_edit`.
pub const RULES_BASELINE_EDIT_DESCRIPTION: &str = i18n::COMMAND_RULES_BASELINE_EDIT_DESCRIPTION;
/// Most rules (bans and public interfaces together, or bridge rules) that one call of `rules.set`,
/// `rules.preview`, `bridges.set` or `bridges.preview` takes.
pub const MAX_RULES_PER_CALL: usize = 500;
/// Id of the command that writes the architecture rules into the project file.
pub const RULES_SET: &str = "rules.set";
/// Title key of `rules.set`.
pub const RULES_SET_TITLE: &str = i18n::COMMAND_RULES_SET_TITLE;
/// Description key of `rules.set`.
pub const RULES_SET_DESCRIPTION: &str = i18n::COMMAND_RULES_SET_DESCRIPTION;
/// Id of the command that judges wanted rules over the newest scan without writing them.
pub const RULES_PREVIEW: &str = "rules.preview";
/// Title key of `rules.preview`.
pub const RULES_PREVIEW_TITLE: &str = i18n::COMMAND_RULES_PREVIEW_TITLE;
/// Description key of `rules.preview`.
pub const RULES_PREVIEW_DESCRIPTION: &str = i18n::COMMAND_RULES_PREVIEW_DESCRIPTION;
/// Id of the command that keeps a symbol on purpose (an entry of `[[unused.ignore]]`).
pub const UNUSED_KEEP: &str = "unused.keep";
/// Title key of `unused.keep`.
pub const UNUSED_KEEP_TITLE: &str = i18n::COMMAND_UNUSED_KEEP_TITLE;
/// Description key of `unused.keep`.
pub const UNUSED_KEEP_DESCRIPTION: &str = i18n::COMMAND_UNUSED_KEEP_DESCRIPTION;
/// Id of the command that takes an entry out of `[[unused.ignore]]` again.
pub const UNUSED_LIFT: &str = "unused.lift";
/// Title key of `unused.lift`.
pub const UNUSED_LIFT_TITLE: &str = i18n::COMMAND_UNUSED_LIFT_TITLE;
/// Description key of `unused.lift`.
pub const UNUSED_LIFT_DESCRIPTION: &str = i18n::COMMAND_UNUSED_LIFT_DESCRIPTION;
/// Id of the command that writes the layers into the project file.
pub const LAYERS_SET: &str = "layers.set";
/// Title key of `layers.set`.
pub const LAYERS_SET_TITLE: &str = i18n::COMMAND_LAYERS_SET_TITLE;
/// Description key of `layers.set`.
pub const LAYERS_SET_DESCRIPTION: &str = i18n::COMMAND_LAYERS_SET_DESCRIPTION;

/// Id of the command that lists annotations.
pub const ANNOTATIONS_LIST: &str = "annotations.list";
/// Id of the command that counts annotations per symbol.
pub const ANNOTATIONS_SUMMARY: &str = "annotations.summary";
/// Id of the command that adds an annotation of any kind.
pub const ANNOTATIONS_CREATE: &str = "annotations.create";
/// Id of the command that marks a symbol as critical.
pub const ANNOTATIONS_MARK_CRITICAL: &str = "annotations.mark_critical";
/// Id of the command that adds a note.
pub const ANNOTATIONS_ADD_NOTE: &str = "annotations.add_note";
/// Id of the command that adds a task.
pub const ANNOTATIONS_ADD_TASK: &str = "annotations.add_task";
/// Id of the command that changes an annotation.
pub const ANNOTATIONS_UPDATE: &str = "annotations.update";
/// Id of the command that deletes an annotation.
pub const ANNOTATIONS_DELETE: &str = "annotations.delete";
/// Id of the command that lists alerts.
pub const ALERTS_LIST: &str = "alerts.list";
/// Id of the command that dismisses one alert.
pub const ALERTS_DISMISS: &str = "alerts.dismiss";
/// Id of the command that dismisses the alerts of a filter.
pub const ALERTS_DISMISS_ALL: &str = "alerts.dismiss_all";
/// Default shortcut of `annotations.mark_critical` (blueprint 15.4).
pub const SHORTCUT_CRITICAL: &str = "K";
/// Default shortcut of `annotations.add_note`.
pub const SHORTCUT_NOTE: &str = "N";
/// Default shortcut of `annotations.add_task`.
pub const SHORTCUT_TASK: &str = "T";
/// The name for a person when the environment names none (ADR 0068, ADR 0153).
pub const LOCAL_AUTHOR: &str = "local";

/// `Level2Answer::state` when a background task runs level 2.
pub const LEVEL2_STARTED: &str = "started";
/// `Level2Answer::state` when level 2 did not start; the reason says why.
pub const LEVEL2_NOT_STARTED: &str = "not_started";
/// `Level2Answer::state` when the caller asked for level 1 only.
pub const LEVEL2_NOT_REQUESTED: &str = "not_requested";

/// Id of the command that lists the last scans of a project (ADR 0097).
pub const SCANS_LIST: &str = "scans.list";
/// Title key of `scans.list`.
pub const SCANS_LIST_TITLE: &str = i18n::COMMAND_SCANS_LIST_TITLE;
/// Description key of `scans.list`.
pub const SCANS_LIST_DESCRIPTION: &str = i18n::COMMAND_SCANS_LIST_DESCRIPTION;
/// Id of the command that lists the kept snapshots of a project (ADR 0155).
pub const SNAPSHOTS_LIST: &str = "snapshots.list";
/// Title key of `snapshots.list`.
pub const SNAPSHOTS_LIST_TITLE: &str = i18n::COMMAND_SNAPSHOTS_LIST_TITLE;
/// Description key of `snapshots.list`.
pub const SNAPSHOTS_LIST_DESCRIPTION: &str = i18n::COMMAND_SNAPSHOTS_LIST_DESCRIPTION;
/// Id of the command that finds constants and keys by name (issue #892).
pub const LOOKUP_CONSTANTS: &str = "search.constants";
/// Title key of `search.constants`.
pub const LOOKUP_CONSTANTS_TITLE: &str = i18n::COMMAND_SEARCH_CONSTANTS_TITLE;
/// Description key of `search.constants`.
pub const LOOKUP_CONSTANTS_DESCRIPTION: &str = i18n::COMMAND_SEARCH_CONSTANTS_DESCRIPTION;
/// Id of the command that finds functions that resemble a function or a piece of code.
pub const LOOKUP_SIMILAR: &str = "search.similar";
/// Title key of `search.similar`.
pub const LOOKUP_SIMILAR_TITLE: &str = i18n::COMMAND_SEARCH_SIMILAR_TITLE;
/// Description key of `search.similar`.
pub const LOOKUP_SIMILAR_DESCRIPTION: &str = i18n::COMMAND_SEARCH_SIMILAR_DESCRIPTION;
/// Id of the command that lists the room of the tables and indexes of the file of a project
/// (ADR 0125).
pub const DATABASE_SIZES: &str = "projects.database_sizes";
/// Title key of `projects.database_sizes`.
pub const DATABASE_SIZES_TITLE: &str = i18n::COMMAND_PROJECTS_DATABASE_SIZES_TITLE;
/// Description key of `projects.database_sizes`.
pub const DATABASE_SIZES_DESCRIPTION: &str = i18n::COMMAND_PROJECTS_DATABASE_SIZES_DESCRIPTION;
/// Id of the command that reads how many scans a project keeps (ADR 0133).
pub const RETENTION_GET: &str = "retention.get";
/// Title key of `retention.get`.
pub const RETENTION_GET_TITLE: &str = i18n::COMMAND_RETENTION_GET_TITLE;
/// Description key of `retention.get`.
pub const RETENTION_GET_DESCRIPTION: &str = i18n::COMMAND_RETENTION_GET_DESCRIPTION;
/// Id of the command that sets how many scans a project keeps (ADR 0133).
pub const RETENTION_SET: &str = "retention.set";
/// Title key of `retention.set`.
pub const RETENTION_SET_TITLE: &str = i18n::COMMAND_RETENTION_SET_TITLE;
/// Description key of `retention.set`.
pub const RETENTION_SET_DESCRIPTION: &str = i18n::COMMAND_RETENTION_SET_DESCRIPTION;
/// Id of the command that sets how many last scans a project lists (ADR 0155).
pub const RETENTION_SET_RECENT: &str = "retention.set_recent";
/// Title key of `retention.set_recent`.
pub const RETENTION_SET_RECENT_TITLE: &str = i18n::COMMAND_RETENTION_SET_RECENT_TITLE;
/// Description key of `retention.set_recent`.
pub const RETENTION_SET_RECENT_DESCRIPTION: &str = i18n::COMMAND_RETENTION_SET_RECENT_DESCRIPTION;
/// Id of the command that shrinks the database file of a project (ADR 0133).
pub const COMPACT: &str = "projects.compact";
/// Title key of `projects.compact`.
pub const COMPACT_TITLE: &str = i18n::COMMAND_PROJECTS_COMPACT_TITLE;
/// Description key of `projects.compact`.
pub const COMPACT_DESCRIPTION: &str = i18n::COMMAND_PROJECTS_COMPACT_DESCRIPTION;
/// Id of the command that lists the files of the newest scan with syntax errors (ADR 0122).
pub const SYNTAX_ERRORS: &str = "scans.syntax_errors";
/// Title key of `scans.syntax_errors`.
pub const SYNTAX_ERRORS_TITLE: &str = i18n::COMMAND_SCANS_SYNTAX_ERRORS_TITLE;
/// Description key of `scans.syntax_errors`.
pub const SYNTAX_ERRORS_DESCRIPTION: &str = i18n::COMMAND_SCANS_SYNTAX_ERRORS_DESCRIPTION;
/// Id of the command that finds design patterns in the newest scan (ADR 0152).
pub const PATTERNS_FIND: &str = "patterns.find";
/// Title key of `patterns.find`.
pub const PATTERNS_FIND_TITLE: &str = i18n::COMMAND_PATTERNS_FIND_TITLE;
/// Description key of `patterns.find`.
pub const PATTERNS_FIND_DESCRIPTION: &str = i18n::COMMAND_PATTERNS_FIND_DESCRIPTION;
/// Id of the command that compares two scans of a project (ADR 0097).
pub const SCANS_COMPARE: &str = "scans.compare";
/// Title key of `scans.compare`.
pub const SCANS_COMPARE_TITLE: &str = i18n::COMMAND_SCANS_COMPARE_TITLE;
/// Description key of `scans.compare`.
pub const SCANS_COMPARE_DESCRIPTION: &str = i18n::COMMAND_SCANS_COMPARE_DESCRIPTION;
/// Id of the command that lists what the difference of two scans hits (ADR 0097).
pub const SCANS_IMPACT: &str = "scans.impact";
/// Title key of `scans.impact`.
pub const SCANS_IMPACT_TITLE: &str = i18n::COMMAND_SCANS_IMPACT_TITLE;
/// Description key of `scans.impact`.
pub const SCANS_IMPACT_DESCRIPTION: &str = i18n::COMMAND_SCANS_IMPACT_DESCRIPTION;
/// Id of the command that lists which objects got worse or better by their metrics (ADR 0114).
pub const SCANS_METRICS: &str = "scans.metrics";
/// Title key of `scans.metrics`.
pub const SCANS_METRICS_TITLE: &str = i18n::COMMAND_SCANS_METRICS_TITLE;
/// Description key of `scans.metrics`.
pub const SCANS_METRICS_DESCRIPTION: &str = i18n::COMMAND_SCANS_METRICS_DESCRIPTION;
/// Id of the command that returns the metric changes as the Markdown of `compare --metrics --markdown`.
pub const SCANS_METRICS_MARKDOWN: &str = "scans.metrics_markdown";
/// Title key of `scans.metrics_markdown`.
pub const SCANS_METRICS_MARKDOWN_TITLE: &str = i18n::COMMAND_SCANS_METRICS_MARKDOWN_TITLE;
/// Description key of `scans.metrics_markdown`.
pub const SCANS_METRICS_MARKDOWN_DESCRIPTION: &str =
    i18n::COMMAND_SCANS_METRICS_MARKDOWN_DESCRIPTION;
/// Id of the command that returns the impact as the Markdown of `change --markdown`.
pub const SCANS_IMPACT_MARKDOWN: &str = "scans.impact_markdown";
/// Title key of `scans.impact_markdown`.
pub const SCANS_IMPACT_MARKDOWN_TITLE: &str = i18n::COMMAND_SCANS_IMPACT_MARKDOWN_TITLE;
/// Description key of `scans.impact_markdown`.
pub const SCANS_IMPACT_MARKDOWN_DESCRIPTION: &str = i18n::COMMAND_SCANS_IMPACT_MARKDOWN_DESCRIPTION;
/// Id of the command that summarises a project for the statistics screen (ADR 0081).
pub const STATS_OVERVIEW: &str = "stats.overview";
/// Title key of `stats.overview`.
pub const STATS_OVERVIEW_TITLE: &str = i18n::COMMAND_STATS_OVERVIEW_TITLE;
/// Description key of `stats.overview`.
pub const STATS_OVERVIEW_DESCRIPTION: &str = i18n::COMMAND_STATS_OVERVIEW_DESCRIPTION;
/// Id of the command that ranks the symbols of a project (ADR 0081).
pub const STATS_RANKING: &str = "stats.ranking";
/// Title key of `stats.ranking`.
pub const STATS_RANKING_TITLE: &str = i18n::COMMAND_STATS_RANKING_TITLE;
/// Description key of `stats.ranking`.
pub const STATS_RANKING_DESCRIPTION: &str = i18n::COMMAND_STATS_RANKING_DESCRIPTION;
/// Id of the command that lists the files by changes and complexity (ADR 0194).
pub const STATS_HOTSPOTS: &str = "stats.hotspots";
/// Title key of `stats.hotspots`.
pub const STATS_HOTSPOTS_TITLE: &str = i18n::COMMAND_STATS_HOTSPOTS_TITLE;
/// Description key of `stats.hotspots`.
pub const STATS_HOTSPOTS_DESCRIPTION: &str = i18n::COMMAND_STATS_HOTSPOTS_DESCRIPTION;
/// Id of the command that lists the code no test reaches (ADR 0218).
pub const TESTS_UNTESTED: &str = "tests.untested";
/// Title key of `tests.untested`.
pub const TESTS_UNTESTED_TITLE: &str = i18n::COMMAND_TESTS_UNTESTED_TITLE;
/// Description key of `tests.untested`.
pub const TESTS_UNTESTED_DESCRIPTION: &str = i18n::COMMAND_TESTS_UNTESTED_DESCRIPTION;
/// Id of the command that lists the tests that reach one symbol (ADR 0218).
pub const TESTS_FOR_SYMBOL: &str = "tests.for_symbol";
/// Title key of `tests.for_symbol`.
pub const TESTS_FOR_SYMBOL_TITLE: &str = i18n::COMMAND_TESTS_FOR_SYMBOL_TITLE;
/// Description key of `tests.for_symbol`.
pub const TESTS_FOR_SYMBOL_DESCRIPTION: &str = i18n::COMMAND_TESTS_FOR_SYMBOL_DESCRIPTION;
/// Rows of the list of `tests.untested` and tests of `tests.for_symbol` if the caller names no limit.
pub const TESTS_LIMIT: u32 = 100;
/// The most rows `tests.untested` and `tests.for_symbol` give.
pub const TESTS_LIMIT_MAX: u32 = 1000;
/// Id of the command that gives the series of one file over the scans (ADR 0194).
pub const HOTSPOT_SERIES: &str = "stats.hotspot_series";
/// Title key of `stats.hotspot_series`.
pub const HOTSPOT_SERIES_TITLE: &str = i18n::COMMAND_STATS_HOTSPOT_SERIES_TITLE;
/// Description key of `stats.hotspot_series`.
pub const HOTSPOT_SERIES_DESCRIPTION: &str = i18n::COMMAND_STATS_HOTSPOT_SERIES_DESCRIPTION;
/// Id of the command that gives the files of the code map (ADR 0195).
pub const STATS_CODE_MAP: &str = "stats.code_map";
/// Title key of `stats.code_map`.
pub const STATS_CODE_MAP_TITLE: &str = i18n::COMMAND_STATS_CODE_MAP_TITLE;
/// Description key of `stats.code_map`.
pub const STATS_CODE_MAP_DESCRIPTION: &str = i18n::COMMAND_STATS_CODE_MAP_DESCRIPTION;
/// Files of the code map if the caller names no limit, and the most it ever holds.
pub const CODE_MAP_LIMIT: u32 = 2000;
/// How many folders of a path make the group of a file in the code map.
pub const CODE_MAP_GROUP_DEPTH: usize = 2;
/// The group of a file that lies in no folder.
pub const CODE_MAP_ROOT_GROUP: &str = ".";
/// The separator of the parts of a path.
pub const CODE_MAP_PATH_SEPARATOR: char = '/';
/// Scans the hotspots count over if the caller names no window.
pub const HOTSPOT_WINDOW: u32 = 30;
/// Most scans of the window, whatever the caller asks for.
pub const HOTSPOT_WINDOW_MAX: u32 = 100;
/// Files of the hotspot view if the caller names no limit.
pub const HOTSPOT_LIMIT: u32 = 300;
/// Most files of the hotspot view, whatever the caller asks for.
pub const HOTSPOT_LIMIT_MAX: u32 = 1000;
/// Fewer scans with a history than this give no picture, only a hint.
pub const HOTSPOT_MIN_SCANS: u32 = 5;
/// The whole in percent.
pub const PERCENT: u32 = 100;
/// A file counts as often changed from this share of the scans of the window, in percent.
pub const HOTSPOT_CHANGE_SHARE_PERCENT: u32 = 20;
/// The complexity of a file is higher than at the start of the window.
pub const TREND_WORSE: &str = "worse";
/// The complexity of a file is lower than at the start of the window.
pub const TREND_BETTER: &str = "better";
/// The complexity of a file is the same as at the start of the window.
pub const TREND_SAME: &str = "same";
/// Rows of a ranking if the caller names no limit.
pub const STATS_LIMIT: u32 = 100;
/// Most rows of a ranking, whatever the caller asks for.
pub const STATS_LIMIT_MAX: u32 = 500;
/// The rows a sorted ranking reads before it cuts to the limit: all of them (ADR 0205).
pub const STATS_SORT_READ_ALL: usize = usize::MAX;
/// Rows of each card of the overview.
pub const STATS_TOP: u32 = 5;

/// The separator between the namespace and the name in the qualified name of a type that the tree
/// leaves out of its answer (the reader puts it together again).
pub(super) const QUALIFIED_SEPARATOR: &str = ".";

/// Id of the command that shows the settings in effect with their origin.
pub const SETTINGS_EFFECTIVE: &str = "settings.effective";
/// Title key of `settings.effective`.
pub const SETTINGS_EFFECTIVE_TITLE: &str = i18n::COMMAND_SETTINGS_EFFECTIVE_TITLE;
/// Description key of `settings.effective`.
pub const SETTINGS_EFFECTIVE_DESCRIPTION: &str = i18n::COMMAND_SETTINGS_EFFECTIVE_DESCRIPTION;
/// Id of the command that shows which files the entries of a list setting match.
pub const SETTINGS_LIST_PREVIEW: &str = "settings.list_preview";
/// Title key of `settings.list_preview`.
pub const SETTINGS_LIST_PREVIEW_TITLE: &str = i18n::COMMAND_SETTINGS_LIST_PREVIEW_TITLE;
/// Description key of `settings.list_preview`.
pub const SETTINGS_LIST_PREVIEW_DESCRIPTION: &str = i18n::COMMAND_SETTINGS_LIST_PREVIEW_DESCRIPTION;
/// Key of the list setting of folder names that the preview understands.
pub const PREVIEW_KEY_FOLDERS: &str = "conventions.test_folders";
/// Key of the list setting of globs that the preview understands.
pub const PREVIEW_KEY_PATTERNS: &str = "conventions.test_patterns";
/// How many example files the preview names per entry.
pub const PREVIEW_SAMPLES: usize = 5;
/// Origin name of a value from `config/default.toml`.
pub const ORIGIN_DEFAULT: &str = "default";
/// Origin name of a value from the user configuration file.
pub const ORIGIN_USER: &str = "user";
/// Origin name of a value from the `.codeskimr.toml` of a project.
pub const ORIGIN_PROJECT: &str = "project";
/// Origin of a value the UI saved (ADR 0103).
pub const ORIGIN_UI: &str = "ui";
/// Origin name of a value from a command line flag (`--set`).
pub const ORIGIN_CLI: &str = "cli";
/// Joins key and value in the text of a command line override.
pub const OVERRIDE_JOIN: char = '=';

/// Id of the command that shows what a project covers and what it leaves out.
pub const SCOPE_GET: &str = "scope.get";
/// Title key of `scope.get`.
pub const SCOPE_GET_TITLE: &str = i18n::COMMAND_SCOPE_GET_TITLE;
/// Description key of `scope.get`.
pub const SCOPE_GET_DESCRIPTION: &str = i18n::COMMAND_SCOPE_GET_DESCRIPTION;
/// Id of the command that inspects a folder for abapGit before it becomes a project.
pub const SCOPE_INSPECT: &str = "scope.inspect";
/// Title key of `scope.inspect`.
pub const SCOPE_INSPECT_TITLE: &str = i18n::COMMAND_SCOPE_INSPECT_TITLE;
/// Description key of `scope.inspect`.
pub const SCOPE_INSPECT_DESCRIPTION: &str = i18n::COMMAND_SCOPE_INSPECT_DESCRIPTION;
/// Id of the command that stores what a project leaves out.
pub const SCOPE_SET: &str = "scope.set";
/// Title key of `scope.set`.
pub const SCOPE_SET_TITLE: &str = i18n::COMMAND_SCOPE_SET_TITLE;
/// Description key of `scope.set`.
pub const SCOPE_SET_DESCRIPTION: &str = i18n::COMMAND_SCOPE_SET_DESCRIPTION;

/// Id of the command that previews a rename.
pub const RENAME_PREVIEW: &str = "rename.preview";
/// Title key of `rename.preview`.
pub const RENAME_PREVIEW_TITLE: &str = i18n::COMMAND_RENAME_PREVIEW_TITLE;
/// Description key of `rename.preview`.
pub const RENAME_PREVIEW_DESCRIPTION: &str = i18n::COMMAND_RENAME_PREVIEW_DESCRIPTION;
/// Most places and text lines `rename.preview` lists; the counts stay whole.
pub const RENAME_PREVIEW_LIMIT: usize = 500;

/// The bits of a Unix file mode that make a file executable (owner, group, other).
#[cfg(unix)]
pub(super) const EXECUTE_BITS: u32 = 0o111;

/// Id of the command `log.status`.
pub const LOG_STATUS: &str = "log.status";
/// Title key of `log.status`.
pub const LOG_STATUS_TITLE: &str = i18n::COMMAND_LOG_STATUS_TITLE;
/// Description key of `log.status`.
pub const LOG_STATUS_DESCRIPTION: &str = i18n::COMMAND_LOG_STATUS_DESCRIPTION;
/// Id of the command `log.set_level`.
pub const LOG_SET_LEVEL: &str = "log.set_level";
/// Title key of `log.set_level`.
pub const LOG_SET_LEVEL_TITLE: &str = i18n::COMMAND_LOG_SET_LEVEL_TITLE;
/// Description key of `log.set_level`.
pub const LOG_SET_LEVEL_DESCRIPTION: &str = i18n::COMMAND_LOG_SET_LEVEL_DESCRIPTION;
/// Id of the command `log.tail`.
pub const LOG_TAIL: &str = "log.tail";
/// Title key of `log.tail`.
pub const LOG_TAIL_TITLE: &str = i18n::COMMAND_LOG_TAIL_TITLE;
/// Description key of `log.tail`.
pub const LOG_TAIL_DESCRIPTION: &str = i18n::COMMAND_LOG_TAIL_DESCRIPTION;
/// Id of the command `log.clear`.
pub const LOG_CLEAR: &str = "log.clear";
/// Title key of `log.clear`.
pub const LOG_CLEAR_TITLE: &str = i18n::COMMAND_LOG_CLEAR_TITLE;
/// Description key of `log.clear`.
pub const LOG_CLEAR_DESCRIPTION: &str = i18n::COMMAND_LOG_CLEAR_DESCRIPTION;
/// Id of the command `log.open_folder`.
pub const LOG_OPEN_FOLDER: &str = "log.open_folder";
/// Title key of `log.open_folder`.
pub const LOG_OPEN_FOLDER_TITLE: &str = i18n::COMMAND_LOG_OPEN_FOLDER_TITLE;
/// Description key of `log.open_folder`.
pub const LOG_OPEN_FOLDER_DESCRIPTION: &str = i18n::COMMAND_LOG_OPEN_FOLDER_DESCRIPTION;

/// Id of the command that colours short pieces of code, such as signatures.
pub const CODE_HIGHLIGHT: &str = "code.highlight";
/// Title key of `code.highlight`.
pub const HIGHLIGHT_TITLE: &str = i18n::COMMAND_CODE_HIGHLIGHT_TITLE;
/// Description key of `code.highlight`.
pub const HIGHLIGHT_DESCRIPTION: &str = i18n::COMMAND_CODE_HIGHLIGHT_DESCRIPTION;
/// Most pieces one call of `code.highlight` colours; the rest comes back plain.
pub const HIGHLIGHT_MAX_PIECES: usize = 200;
/// Most characters of one piece that `code.highlight` colours; a longer piece comes back plain.
pub const HIGHLIGHT_MAX_CHARS: usize = 600;

/// Id of the command that checks the code of a folder project against the code rules.
pub const CONVENTIONS_CHECK: &str = "conventions.check";
/// Title key of `conventions.check`.
pub const CONVENTIONS_CHECK_TITLE: &str = i18n::COMMAND_CONVENTIONS_CHECK_TITLE;
/// Description key of `conventions.check`.
pub const CONVENTIONS_CHECK_DESCRIPTION: &str = i18n::COMMAND_CONVENTIONS_CHECK_DESCRIPTION;
/// Id of the command that gives the convention check as Markdown (ADR 0159).
pub const CONVENTIONS_MARKDOWN: &str = "conventions.markdown";
/// Title key of `conventions.markdown`.
pub const CONVENTIONS_MARKDOWN_TITLE: &str = i18n::COMMAND_CONVENTIONS_MARKDOWN_TITLE;
/// Description key of `conventions.markdown`.
pub const CONVENTIONS_MARKDOWN_DESCRIPTION: &str = i18n::COMMAND_CONVENTIONS_MARKDOWN_DESCRIPTION;
/// Id of the command that gives the convention check as SARIF (ADR 0159).
pub const CONVENTIONS_SARIF: &str = "conventions.sarif";
/// Title key of `conventions.sarif`.
pub const CONVENTIONS_SARIF_TITLE: &str = i18n::COMMAND_CONVENTIONS_SARIF_TITLE;
/// Description key of `conventions.sarif`.
pub const CONVENTIONS_SARIF_DESCRIPTION: &str = i18n::COMMAND_CONVENTIONS_SARIF_DESCRIPTION;
/// Member of the answer of `conventions.check` that holds the findings.
pub const CONVENTIONS_FINDINGS: &str = "findings";
/// Member of a finding that holds the qualified name of its function.
pub const CONVENTIONS_SYMBOL: &str = "symbol";
/// Member that `conventions.check` adds to a finding: the symbol of the newest scan, or `null`.
pub const CONVENTIONS_SYMBOL_REF: &str = "symbol_ref";
/// The most bytes one character takes in UTF-8; a text longer than the limit in characters times this
/// is refused before its characters are counted.
pub const UTF8_MAX_BYTES: usize = 4;

/// Id of the command that lists the jobs of the job register (ADR 0120).
pub const JOBS_LIST: &str = "jobs.list";
/// Title key of `jobs.list`.
pub const JOBS_LIST_TITLE: &str = i18n::COMMAND_JOBS_LIST_TITLE;
/// Description key of `jobs.list`.
pub const JOBS_LIST_DESCRIPTION: &str = i18n::COMMAND_JOBS_LIST_DESCRIPTION;
/// Id of the command that asks a scan of another process to stop (ADR 0120).
pub const JOBS_CANCEL: &str = "jobs.cancel";
/// Title key of `jobs.cancel`.
pub const JOBS_CANCEL_TITLE: &str = i18n::COMMAND_JOBS_CANCEL_TITLE;
/// Description key of `jobs.cancel`.
pub const JOBS_CANCEL_DESCRIPTION: &str = i18n::COMMAND_JOBS_CANCEL_DESCRIPTION;
/// Id of the command that forgets the closed jobs of the list (ADR 0123).
pub const JOBS_CLEAR: &str = "jobs.clear";
/// Title key of `jobs.clear`.
pub const JOBS_CLEAR_TITLE: &str = i18n::COMMAND_JOBS_CLEAR_TITLE;
/// Description key of `jobs.clear`.
pub const JOBS_CLEAR_DESCRIPTION: &str = i18n::COMMAND_JOBS_CLEAR_DESCRIPTION;
/// How many closed jobs `jobs.list` shows at most (ADR 0123).
pub const JOBS_ENDED_SHOWN: usize = 20;
/// The schema number of the answer of `jobs.list`.
pub const JOBS_SCHEMA: u32 = 2;

/// The steps of the statistics overview that are reported to the list of jobs.
pub const OVERVIEW_STEPS: usize = 4;
/// Steps done after the unused symbols.
pub const OVERVIEW_UNUSED_DONE: usize = 1;
/// Steps done after the sums.
pub const OVERVIEW_SUMMARY_DONE: usize = 2;
/// Steps done after the top lists.
pub const OVERVIEW_TOP_DONE: usize = 3;
/// Id of the command that shows the bridge rules of a project and what they link.
pub const BRIDGES_SHOW: &str = "bridges.show";
/// Title key of `bridges.show`.
pub const BRIDGES_SHOW_TITLE: &str = i18n::COMMAND_BRIDGES_SHOW_TITLE;
/// Description key of `bridges.show`.
pub const BRIDGES_SHOW_DESCRIPTION: &str = i18n::COMMAND_BRIDGES_SHOW_DESCRIPTION;
/// Id of the command that suggests bridge rules from the `OpenAPI` files of a project.
pub const BRIDGES_SUGGEST: &str = "bridges.suggest";
/// Title key of `bridges.suggest`.
pub const BRIDGES_SUGGEST_TITLE: &str = i18n::COMMAND_BRIDGES_SUGGEST_TITLE;
/// Description key of `bridges.suggest`.
pub const BRIDGES_SUGGEST_DESCRIPTION: &str = i18n::COMMAND_BRIDGES_SUGGEST_DESCRIPTION;
/// Id of the command that writes the bridge rules into the project file.
pub const BRIDGES_SET: &str = "bridges.set";
/// Title key of `bridges.set`.
pub const BRIDGES_SET_TITLE: &str = i18n::COMMAND_BRIDGES_SET_TITLE;
/// Description key of `bridges.set`.
pub const BRIDGES_SET_DESCRIPTION: &str = i18n::COMMAND_BRIDGES_SET_DESCRIPTION;
/// Id of the command that shows what wanted bridge rules would link, without writing them.
pub const BRIDGES_PREVIEW: &str = "bridges.preview";
/// Title key of `bridges.preview`.
pub const BRIDGES_PREVIEW_TITLE: &str = i18n::COMMAND_BRIDGES_PREVIEW_TITLE;
/// Description key of `bridges.preview`.
pub const BRIDGES_PREVIEW_DESCRIPTION: &str = i18n::COMMAND_BRIDGES_PREVIEW_DESCRIPTION;

/// Id of the command that lists the calls of the MCP log (ADR 0131).
pub const MCP_LOG_LIST: &str = "mcp_log.list";
/// Title key of `mcp_log.list`.
pub const MCP_LOG_LIST_TITLE: &str = i18n::COMMAND_MCP_LOG_LIST_TITLE;
/// Description key of `mcp_log.list`.
pub const MCP_LOG_LIST_DESCRIPTION: &str = i18n::COMMAND_MCP_LOG_LIST_DESCRIPTION;
/// Id of the command that empties the MCP log.
pub const MCP_LOG_CLEAR: &str = "mcp_log.clear";
/// Title key of `mcp_log.clear`.
pub const MCP_LOG_CLEAR_TITLE: &str = i18n::COMMAND_MCP_LOG_CLEAR_TITLE;
/// Description key of `mcp_log.clear`.
pub const MCP_LOG_CLEAR_DESCRIPTION: &str = i18n::COMMAND_MCP_LOG_CLEAR_DESCRIPTION;
/// Id of the command that shows the MCP switch and the log settings.
pub const MCP_LOG_SETTINGS: &str = "mcp_log.settings";
/// Title key of `mcp_log.settings`.
pub const MCP_LOG_SETTINGS_TITLE: &str = i18n::COMMAND_MCP_LOG_SETTINGS_TITLE;
/// Description key of `mcp_log.settings`.
pub const MCP_LOG_SETTINGS_DESCRIPTION: &str = i18n::COMMAND_MCP_LOG_SETTINGS_DESCRIPTION;
/// Id of the command that returns the whole MCP log for saving.
pub const MCP_LOG_EXPORT: &str = "mcp_log.export";
/// Title key of `mcp_log.export`.
pub const MCP_LOG_EXPORT_TITLE: &str = i18n::COMMAND_MCP_LOG_EXPORT_TITLE;
/// Description key of `mcp_log.export`.
pub const MCP_LOG_EXPORT_DESCRIPTION: &str = i18n::COMMAND_MCP_LOG_EXPORT_DESCRIPTION;
/// Id of the command that changes the MCP switch or the log level.
pub const MCP_LOG_SETTINGS_SET: &str = "mcp_log.settings_set";
/// Title key of `mcp_log.settings_set`.
pub const MCP_LOG_SETTINGS_SET_TITLE: &str = i18n::COMMAND_MCP_LOG_SETTINGS_SET_TITLE;
/// Description key of `mcp_log.settings_set`.
pub const MCP_LOG_SETTINGS_SET_DESCRIPTION: &str = i18n::COMMAND_MCP_LOG_SETTINGS_SET_DESCRIPTION;
/// The version of the answers of the MCP log commands.
pub const MCP_LOG_SCHEMA: u32 = 1;
/// How many calls `mcp_log.list` answers when the input names no limit.
pub const MCP_LOG_LIST_DEFAULT: u32 = 200;
/// The most calls `mcp_log.list` answers.
pub const MCP_LOG_LIST_MAX: u32 = 1_000;

/// The levels of the MCP log, in the order of the settings (ADR 0131).
pub const MCP_LOG_LEVELS: [McpLogLevel; 4] = [
    McpLogLevel::Off,
    McpLogLevel::Metadata,
    McpLogLevel::ParamsShort,
    McpLogLevel::ParamsFull,
];
/// Id of the command that shows the convention rules with their limits and switches (ADR 0134).
pub const CONVENTIONS_RULES: &str = "conventions.rules";
/// Title key of `conventions.rules`.
pub const CONVENTIONS_RULES_TITLE: &str = i18n::COMMAND_CONVENTIONS_RULES_TITLE;
/// Description key of `conventions.rules`.
pub const CONVENTIONS_RULES_DESCRIPTION: &str = i18n::COMMAND_CONVENTIONS_RULES_DESCRIPTION;
/// Id of the command that writes the baseline of known convention findings (ADR 0142).
pub const CONVENTIONS_BASELINE: &str = "conventions.baseline";
/// Title key of `conventions.baseline`.
pub const CONVENTIONS_BASELINE_TITLE: &str = i18n::COMMAND_CONVENTIONS_BASELINE_TITLE;
/// Description key of `conventions.baseline`.
pub const CONVENTIONS_BASELINE_DESCRIPTION: &str = i18n::COMMAND_CONVENTIONS_BASELINE_DESCRIPTION;
/// Id of the command that lists the entries of the baseline of known findings (ADR 0176).
pub const CONVENTIONS_BASELINE_ENTRIES: &str = "conventions.baseline_entries";
/// Title key of `conventions.baseline_entries`.
pub const CONVENTIONS_BASELINE_ENTRIES_TITLE: &str =
    i18n::COMMAND_CONVENTIONS_BASELINE_ENTRIES_TITLE;
/// Description key of `conventions.baseline_entries`.
pub const CONVENTIONS_BASELINE_ENTRIES_DESCRIPTION: &str =
    i18n::COMMAND_CONVENTIONS_BASELINE_ENTRIES_DESCRIPTION;
/// Id of the command that removes entries of the baseline and sets their notes (ADR 0176).
pub const CONVENTIONS_BASELINE_EDIT: &str = "conventions.baseline_edit";
/// Title key of `conventions.baseline_edit`.
pub const CONVENTIONS_BASELINE_EDIT_TITLE: &str = i18n::COMMAND_CONVENTIONS_BASELINE_EDIT_TITLE;
/// Description key of `conventions.baseline_edit`.
pub const CONVENTIONS_BASELINE_EDIT_DESCRIPTION: &str =
    i18n::COMMAND_CONVENTIONS_BASELINE_EDIT_DESCRIPTION;
/// How many entries one call of `conventions.baseline_edit` may remove or annotate.
pub const MAX_BASELINE_EDITS: usize = 10_000;
/// How long the note of an entry may be, in characters.
pub const MAX_BASELINE_NOTE_CHARS: usize = 500;
/// Id of the command that switches convention rules and changes their limits.
pub const CONVENTIONS_SET: &str = "conventions.set";
/// Title key of `conventions.set`.
pub const CONVENTIONS_SET_TITLE: &str = i18n::COMMAND_CONVENTIONS_SET_TITLE;
/// Description key of `conventions.set`.
pub const CONVENTIONS_SET_DESCRIPTION: &str = i18n::COMMAND_CONVENTIONS_SET_DESCRIPTION;
/// Id of the command that counts the findings a changed limit would give.
pub const CONVENTIONS_PREVIEW: &str = "conventions.preview";
/// Title key of `conventions.preview`.
pub const CONVENTIONS_PREVIEW_TITLE: &str = i18n::COMMAND_CONVENTIONS_PREVIEW_TITLE;
/// Description key of `conventions.preview`.
pub const CONVENTIONS_PREVIEW_DESCRIPTION: &str = i18n::COMMAND_CONVENTIONS_PREVIEW_DESCRIPTION;
/// Most rules one call of `conventions.set` changes.
pub const CONVENTIONS_MAX_RULES_PER_CALL: usize = 16;

/// What the limit of a convention rule counts, as the screen names it (`conventions.rules`).
pub const LIMIT_UNIT_NONE: &str = "none";
/// The limit counts code lines.
pub const LIMIT_UNIT_LINES: &str = "lines";
/// The limit is a share in percent.
pub const LIMIT_UNIT_PERCENT: &str = "percent";
/// The limit counts things, such as parameters or points of complexity.
pub const LIMIT_UNIT_COUNT: &str = "count";
/// Key of the list of switched-off rules in the table `conventions` of the project file.
pub const CONVENTIONS_DISABLED_KEY: &str = "disabled_rules";
/// Key of the list of rules whose findings are warnings, in the table `conventions` (ADR 0161).
pub const CONVENTIONS_WARNING_KEY: &str = "warning_rules";
/// Key of the list of rules whose findings are notes, in the table `conventions` (ADR 0161).
pub const CONVENTIONS_INFO_KEY: &str = "info_rules";
/// Key of the similarity limit in the table `conventions`.
pub const CONVENTIONS_KEY_SIMILARITY: &str = "duplicate_similarity_percent";
/// Key of the limit of code lines of a function.
pub const CONVENTIONS_KEY_LINES: &str = "max_function_lines";
/// Key of the limit of cognitive complexity.
pub const CONVENTIONS_KEY_COMPLEXITY: &str = "max_cognitive_complexity";
/// Key of the limit of parameters.
pub const CONVENTIONS_KEY_PARAMETERS: &str = "max_parameters";
/// Key of the limit of parameters of a constructor (ADR 0159).
pub const CONVENTIONS_KEY_CONSTRUCTOR: &str = "max_constructor_parameters";
/// Id of the row of the constructor limit in the table; its rule is `CHK-106`.
pub const CONVENTIONS_ROW_CONSTRUCTOR: &str = "CHK-106.constructor";
/// Largest similarity the screen offers, in percent.
pub const CONVENTIONS_MAX_SIMILARITY: u32 = 100;
/// Largest limit of code lines the screen offers.
pub const CONVENTIONS_MAX_LINES: u32 = 1000;
/// Largest limit of cognitive complexity the screen offers.
pub const CONVENTIONS_MAX_COMPLEXITY: u32 = 200;
/// Largest limit of parameters the screen offers.
pub const CONVENTIONS_MAX_PARAMETERS: u32 = 50;
/// Smallest limit a convention rule can be given.
pub const CONVENTIONS_MIN_LIMIT: u32 = 1;

/// The version of the answers of the commands of the instructions.
pub const INSTRUCTIONS_SCHEMA: u32 = 1;
/// The author name of a write that gives no proof of the UI and says no client (REST): an agent
/// under a fixed name, never one a caller can choose, so it cannot pass for another agent.
pub const INSTRUCTIONS_REST_AUTHOR: &str = "rest";
/// What `instructions.write` returns when it stored a document.
pub const INSTRUCTIONS_SAVED: &str = "saved";
/// What `instructions.write` returns when the text became a proposal.
pub const INSTRUCTIONS_PROPOSED: &str = "proposed";
/// Id of the command `instructions.list`.
pub const INSTRUCTIONS_LIST: &str = "instructions.list";
/// Title key of `instructions.list`.
pub const INSTRUCTIONS_LIST_TITLE: &str = i18n::COMMAND_INSTRUCTIONS_LIST_TITLE;
/// Description key of `instructions.list`.
pub const INSTRUCTIONS_LIST_DESCRIPTION: &str = i18n::COMMAND_INSTRUCTIONS_LIST_DESCRIPTION;
/// Id of the command `instructions.get`.
pub const INSTRUCTIONS_GET: &str = "instructions.get";
/// Title key of `instructions.get`.
pub const INSTRUCTIONS_GET_TITLE: &str = i18n::COMMAND_INSTRUCTIONS_GET_TITLE;
/// Description key of `instructions.get`.
pub const INSTRUCTIONS_GET_DESCRIPTION: &str = i18n::COMMAND_INSTRUCTIONS_GET_DESCRIPTION;
/// Id of the command `instructions.write`.
pub const INSTRUCTIONS_WRITE: &str = "instructions.write";
/// Title key of `instructions.write`.
pub const INSTRUCTIONS_WRITE_TITLE: &str = i18n::COMMAND_INSTRUCTIONS_WRITE_TITLE;
/// Description key of `instructions.write`.
pub const INSTRUCTIONS_WRITE_DESCRIPTION: &str = i18n::COMMAND_INSTRUCTIONS_WRITE_DESCRIPTION;
/// Id of the command `instructions.approve`.
pub const INSTRUCTIONS_APPROVE: &str = "instructions.approve";
/// Title key of `instructions.approve`.
pub const INSTRUCTIONS_APPROVE_TITLE: &str = i18n::COMMAND_INSTRUCTIONS_APPROVE_TITLE;
/// Description key of `instructions.approve`.
pub const INSTRUCTIONS_APPROVE_DESCRIPTION: &str = i18n::COMMAND_INSTRUCTIONS_APPROVE_DESCRIPTION;
/// Id of the command `instructions.reject`.
pub const INSTRUCTIONS_REJECT: &str = "instructions.reject";
/// Title key of `instructions.reject`.
pub const INSTRUCTIONS_REJECT_TITLE: &str = i18n::COMMAND_INSTRUCTIONS_REJECT_TITLE;
/// Description key of `instructions.reject`.
pub const INSTRUCTIONS_REJECT_DESCRIPTION: &str = i18n::COMMAND_INSTRUCTIONS_REJECT_DESCRIPTION;
/// Id of the command `instructions.delete`.
pub const INSTRUCTIONS_DELETE: &str = "instructions.delete";
/// Title key of `instructions.delete`.
pub const INSTRUCTIONS_DELETE_TITLE: &str = i18n::COMMAND_INSTRUCTIONS_DELETE_TITLE;
/// Description key of `instructions.delete`.
pub const INSTRUCTIONS_DELETE_DESCRIPTION: &str = i18n::COMMAND_INSTRUCTIONS_DELETE_DESCRIPTION;
/// Id of the command `instructions.settings_get`.
pub const INSTRUCTIONS_SETTINGS_GET: &str = "instructions.settings_get";
/// Title key of `instructions.settings_get`.
pub const INSTRUCTIONS_SETTINGS_GET_TITLE: &str = i18n::COMMAND_INSTRUCTIONS_SETTINGS_GET_TITLE;
/// Description key of `instructions.settings_get`.
pub const INSTRUCTIONS_SETTINGS_GET_DESCRIPTION: &str =
    i18n::COMMAND_INSTRUCTIONS_SETTINGS_GET_DESCRIPTION;
/// Id of the command `instructions.settings_set`.
pub const INSTRUCTIONS_SETTINGS_SET: &str = "instructions.settings_set";
/// Title key of `instructions.settings_set`.
pub const INSTRUCTIONS_SETTINGS_SET_TITLE: &str = i18n::COMMAND_INSTRUCTIONS_SETTINGS_SET_TITLE;
/// Description key of `instructions.settings_set`.
pub const INSTRUCTIONS_SETTINGS_SET_DESCRIPTION: &str =
    i18n::COMMAND_INSTRUCTIONS_SETTINGS_SET_DESCRIPTION;

/// Id of the command `instructions.for_place`.
pub const INSTRUCTIONS_FOR_PLACE: &str = "instructions.for_place";
/// Title key of `instructions.for_place`.
pub const INSTRUCTIONS_FOR_PLACE_TITLE: &str = i18n::COMMAND_INSTRUCTIONS_FOR_PLACE_TITLE;
/// Description key of `instructions.for_place`.
pub const INSTRUCTIONS_FOR_PLACE_DESCRIPTION: &str =
    i18n::COMMAND_INSTRUCTIONS_FOR_PLACE_DESCRIPTION;
/// Id of the command `instructions.limits`.
pub const INSTRUCTIONS_LIMITS: &str = "instructions.limits";
/// Title key of `instructions.limits`.
pub const INSTRUCTIONS_LIMITS_TITLE: &str = i18n::COMMAND_INSTRUCTIONS_LIMITS_TITLE;
/// Description key of `instructions.limits`.
pub const INSTRUCTIONS_LIMITS_DESCRIPTION: &str = i18n::COMMAND_INSTRUCTIONS_LIMITS_DESCRIPTION;
/// Id of the command `instructions.files`.
pub const INSTRUCTIONS_FILES: &str = "instructions.files";
/// Title key of `instructions.files`.
pub const INSTRUCTIONS_FILES_TITLE: &str = i18n::COMMAND_INSTRUCTIONS_FILES_TITLE;
/// Description key of `instructions.files`.
pub const INSTRUCTIONS_FILES_DESCRIPTION: &str = i18n::COMMAND_INSTRUCTIONS_FILES_DESCRIPTION;
/// Id of the command `instructions.import`.
pub const INSTRUCTIONS_IMPORT: &str = "instructions.import";
/// Title key of `instructions.import`.
pub const INSTRUCTIONS_IMPORT_TITLE: &str = i18n::COMMAND_INSTRUCTIONS_IMPORT_TITLE;
/// Description key of `instructions.import`.
pub const INSTRUCTIONS_IMPORT_DESCRIPTION: &str = i18n::COMMAND_INSTRUCTIONS_IMPORT_DESCRIPTION;
/// Id of the command `instructions.export`.
pub const INSTRUCTIONS_EXPORT: &str = "instructions.export";
/// Title key of `instructions.export`.
pub const INSTRUCTIONS_EXPORT_TITLE: &str = i18n::COMMAND_INSTRUCTIONS_EXPORT_TITLE;
/// Description key of `instructions.export`.
pub const INSTRUCTIONS_EXPORT_DESCRIPTION: &str = i18n::COMMAND_INSTRUCTIONS_EXPORT_DESCRIPTION;
/// The files at the root of the project folder that the dialog of the import offers (ADR 0153).
pub const INSTRUCTION_IMPORT_CANDIDATES: [&str; 4] =
    ["CLAUDE.md", "AGENTS.md", "BLUEPRINT.md", "README.md"];
/// The extensions (lower case) of a file that can be imported: text that people write as Markdown.
pub const INSTRUCTION_IMPORT_EXTENSIONS: [&str; 3] = ["md", "markdown", "txt"];
/// The only files that an export writes, at the root of the project folder. Other tools read
/// them as instructions, so no other name is ever written (blueprint 12, S-07).
pub const INSTRUCTION_EXPORT_FILES: [&str; 2] = ["CLAUDE.md", "AGENTS.md"];
/// Most characters of the path of a file to import.
pub const INSTRUCTION_IMPORT_PATH_MAX: usize = 260;
/// Most folders between the project folder and a file to import.
pub const INSTRUCTION_IMPORT_DEPTH_MAX: usize = 8;
/// The mode of a file that is created by an export on Unix: readable by all, written by its owner.
#[cfg(unix)]
pub const INSTRUCTION_EXPORT_MODE: u32 = 0o644;
/// What stands between the parts of the path of an imported file.
pub const INSTRUCTION_PATH_JOIN: &str = "/";

/// Lines are stored from 0, the screen counts from 1 (one value for every crate, issue #784).
pub use codeskimr_domain::LINE_OFFSET;

/// Id of the command that tells how the AI explanation is set up (ADR 0187).
pub const EXPLAIN_AI_STATUS: &str = "explain_ai.status";
/// Title key of `explain_ai.status`.
pub const EXPLAIN_AI_STATUS_TITLE: &str = i18n::COMMAND_EXPLAIN_AI_STATUS_TITLE;
/// Description key of `explain_ai.status`.
pub const EXPLAIN_AI_STATUS_DESCRIPTION: &str = i18n::COMMAND_EXPLAIN_AI_STATUS_DESCRIPTION;
/// Id of the command that saves the choices of the AI explanation.
pub const EXPLAIN_AI_SAVE: &str = "explain_ai.save";
/// Title key of `explain_ai.save`.
pub const EXPLAIN_AI_SAVE_TITLE: &str = i18n::COMMAND_EXPLAIN_AI_SAVE_TITLE;
/// Description key of `explain_ai.save`.
pub const EXPLAIN_AI_SAVE_DESCRIPTION: &str = i18n::COMMAND_EXPLAIN_AI_SAVE_DESCRIPTION;
/// Id of the command that stores the API key of the AI provider.
pub const EXPLAIN_AI_KEY_SET: &str = "explain_ai.key_set";
/// Title key of `explain_ai.key_set`.
pub const EXPLAIN_AI_KEY_SET_TITLE: &str = i18n::COMMAND_EXPLAIN_AI_KEY_SET_TITLE;
/// Description key of `explain_ai.key_set`.
pub const EXPLAIN_AI_KEY_SET_DESCRIPTION: &str = i18n::COMMAND_EXPLAIN_AI_KEY_SET_DESCRIPTION;
/// Id of the command that removes the API key of the AI provider.
pub const EXPLAIN_AI_KEY_DELETE: &str = "explain_ai.key_delete";
/// Title key of `explain_ai.key_delete`.
pub const EXPLAIN_AI_KEY_DELETE_TITLE: &str = i18n::COMMAND_EXPLAIN_AI_KEY_DELETE_TITLE;
/// Description key of `explain_ai.key_delete`.
pub const EXPLAIN_AI_KEY_DELETE_DESCRIPTION: &str = i18n::COMMAND_EXPLAIN_AI_KEY_DELETE_DESCRIPTION;
/// File in the data folder that holds what the user chose for the AI explanation.
pub const EXPLAIN_AI_FILE: &str = "explain-ai.json";
/// Largest such file that is read; anything bigger is ignored.
pub const EXPLAIN_AI_FILE_MAX_BYTES: u64 = 8192;
/// Longest model name that is stored.
pub const EXPLAIN_AI_MODEL_MAX_CHARS: usize = 100;
/// Longest address of a local endpoint that is stored.
pub const EXPLAIN_AI_ENDPOINT_MAX_CHARS: usize = 200;
/// Shortest wait for the answer of the AI provider that can be saved, in seconds.
pub const EXPLAIN_AI_TIMEOUT_MIN_SECONDS: u32 = 5;
/// Longest wait for the answer of the AI provider that can be saved, in seconds (one hour).
pub const EXPLAIN_AI_TIMEOUT_MAX_SECONDS: u32 = 3600;
/// Most requests to the AI provider that run at the same time; a further one is refused (ADR 0199).
pub const EXPLAIN_AI_MAX_PARALLEL: usize = 2;
/// Most bytes of the text so far of a request that runs that are handed to the screen (ADR 0200).
pub const EXPLAIN_AI_PARTIAL_MAX_BYTES: usize = 262_144;
/// Fewest tokens an answer of the AI provider may be given, as saved.
pub const EXPLAIN_AI_TOKENS_MIN: u32 = 256;
/// Most tokens an answer of the AI provider may be given, as saved.
pub const EXPLAIN_AI_TOKENS_MAX: u32 = 32000;
/// Longest API key that is stored.
pub const EXPLAIN_AI_KEY_MAX_CHARS: usize = 400;
/// The user name stored next to the API key; the credential holds a name and a secret.
pub const EXPLAIN_AI_KEY_USER: &str = "api-key";
/// Id of the command that forgets the kept answers of the AI explanation (ADR 0190).
pub const EXPLAIN_AI_CACHE_CLEAR: &str = "explain_ai.cache_clear";
/// Title key of `explain_ai.cache_clear`.
pub const EXPLAIN_AI_CACHE_CLEAR_TITLE: &str = i18n::COMMAND_EXPLAIN_AI_CACHE_CLEAR_TITLE;
/// Description key of `explain_ai.cache_clear`.
pub const EXPLAIN_AI_CACHE_CLEAR_DESCRIPTION: &str =
    i18n::COMMAND_EXPLAIN_AI_CACHE_CLEAR_DESCRIPTION;
/// File in the data folder that holds the kept answers of the AI explanation.
pub const EXPLAIN_AI_CACHE_FILE: &str = "explain-ai-cache.json";
/// Largest such file that is read; a bigger one counts as empty (4 MiB).
pub const EXPLAIN_AI_CACHE_FILE_MAX_BYTES: u64 = 4 * 1024 * 1024;
/// Most answers that are kept; the oldest make room.
pub const EXPLAIN_AI_CACHE_MAX_ENTRIES: usize = 100;
/// Longest answer that is kept, in characters.
pub const EXPLAIN_AI_CACHE_ANSWER_MAX_CHARS: usize = 20_000;
/// Id of the command that lists the calls of a symbol in the order of the code (ADR 0197).
pub const SYMBOLS_SEQUENCE: &str = "symbols.sequence";
/// Title key of `symbols.sequence`.
pub const SYMBOLS_SEQUENCE_TITLE: &str = i18n::COMMAND_SYMBOLS_SEQUENCE_TITLE;
/// Description key of `symbols.sequence`.
pub const SYMBOLS_SEQUENCE_DESCRIPTION: &str = i18n::COMMAND_SYMBOLS_SEQUENCE_DESCRIPTION;
/// How many steps deep the sequence goes if the caller does not say.
pub const SEQUENCE_DEFAULT_DEPTH: u32 = 3;
/// The most steps deep the sequence goes, whatever the caller asks.
pub const SEQUENCE_MAX_DEPTH: u32 = 6;
/// The most calls one sequence lists; the rest is counted as cut.
pub const SEQUENCE_MAX_CALLS: usize = 200;

/// How near the tests reach a symbol: in a few steps (`tests.untested`).
pub const REACH_DIRECT: &str = "direct";
/// How near the tests reach a symbol: over many steps.
pub const REACH_INDIRECT: &str = "indirect";
/// How near the tests reach a symbol: not at all.
pub const REACH_NOT_REACHED: &str = "not_reached";
/// The word the answer names the output "explanation" by.
pub const OUTPUT_EXPLANATION: &str = "explanation";
/// The word the answer names the output "pseudocode" by.
pub const OUTPUT_PSEUDOCODE: &str = "pseudocode";
/// What stands between the number of a line and the line in the text that is sent as pseudocode
/// input.
pub const NUMBER_SEPARATOR: &str = ": ";
/// The mark of a code fence.
pub const FENCE_MARK: &str = "```";
/// Most entries a pseudocode answer may have; more is not an answer to take.
pub const PSEUDOCODE_MAX_ENTRIES: usize = 2000;
/// Most characters one sentence of a pseudocode answer may have.
pub const PSEUDOCODE_MAX_TEXT_CHARS: usize = 1000;
