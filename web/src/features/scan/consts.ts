import { I18N_KEYS } from "../../shared/i18n/keys";
import type { MessageKey } from "../../shared/i18n/i18n";

/** The stages of the pipeline in the order they run, as the event stream names them
 * (`StageKind::label` in crates/application/src/stage.rs). */
export const STAGES = ["fetch", "discover", "analyze", "resolve", "measure", "persist"] as const;

/** The stage whose write reports its steps. */
export const STEP_STAGE = "persist";
/** The channel of the console (`ScanOrigin::Terminal`): its scan runs level 2 after level 1 as a rule (unless level 2 is switched off). */
export const ORIGIN_TERMINAL = "terminal";
/** The kind of a job that is a scan (`JobKind::Scan`). */
export const JOB_KIND_SCAN = "scan";
/** How often the time of a step is renewed while it runs, in milliseconds. */
export const STEP_TICK_MS = 1000;
/** Seconds in a minute, for the time of a step as "4:12". */
export const SECONDS_PER_MINUTE = 60;
/** The width of the seconds of a time as "4:12". */
export const CLOCK_SECONDS_WIDTH = 2;

/** The names of the steps of writing a snapshot (`PersistStep` in crates/application). */
export const STEP_TEXT: Record<string, MessageKey> = {
  header: I18N_KEYS.SCAN_STEP_HEADER,
  // No longer written (ADR 0179); scans stored by older versions still carry the step.
  prune_before_load: I18N_KEYS.SCAN_STEP_PRUNE_BEFORE_LOAD,
  facts: I18N_KEYS.SCAN_STEP_FACTS,
  references: I18N_KEYS.SCAN_STEP_REFERENCES,
  reference_indexes: I18N_KEYS.SCAN_STEP_REFERENCE_INDEXES,
  fingerprints: I18N_KEYS.SCAN_STEP_FINGERPRINTS,
  details: I18N_KEYS.SCAN_STEP_DETAILS,
  integrity: I18N_KEYS.SCAN_STEP_INTEGRITY,
  read_models: I18N_KEYS.SCAN_STEP_READ_MODELS,
  prune: I18N_KEYS.SCAN_STEP_PRUNE,
  commit: I18N_KEYS.SCAN_STEP_COMMIT,
};

/** The stage whose units are files: its progress is the progress of the whole scan. */
export const FILE_STAGE = "analyze";
/** The stage that compares every file with the newest snapshot. */
export const CHECK_STAGE = "discover";

/** The kinds of events on the stream (`WireEvent` in crates/server/src/events.rs). */
export const EVENT = {
  progressed: "scan_progressed",
  created: "snapshot_created",
  stopped: "scan_stopped",
  changed: "files_changed",
} as const;

/** The event that tells a scan of another program started, ended or was lost (ADR 0120). The
 * progress of such a scan is an ordinary `scan_progressed`. */
export const JOB_EVENT = "job_changed";
/** The type of the event that carries the progress of a job of the server (ADR 0123). */
export const JOB_PROGRESS_EVENT = "job_progressed";

/** Id of the command that lists the jobs of other programs (ADR 0120). */
export const COMMAND_JOBS_LIST = "jobs.list";

/** The command that asks a scan of another program to stop (ADR 0120). */
export const COMMAND_JOBS_CANCEL = "jobs.cancel";

/** The channel of an agent: its scans have no way to be stopped from the register. */
export const ORIGIN_MCP = "mcp";

/** The channel of the scans of this program; every other channel runs in another program. */
export const ORIGIN_BROWSER = "browser";

/** What the channel of a scan of another program is called (`ScanOrigin` in the domain crate). */
export const ORIGIN_TEXT: Record<string, MessageKey> = {
  browser: I18N_KEYS.SCAN_ORIGIN_BROWSER,
  terminal: I18N_KEYS.SCAN_ORIGIN_TERMINAL,
  watch: I18N_KEYS.SCAN_ORIGIN_WATCH,
  mcp: I18N_KEYS.SCAN_ORIGIN_MCP,
};

/** The states of a job of the register (`JobStatus` in the domain crate). */
export const JOB_STATUS = {
  waiting: "waiting",
  running: "running",
  finished: "finished",
  failed: "failed",
  cancelled: "cancelled",
  lost: "lost",
  skipped: "skipped",
} as const;

/** What a state of a job is called. */
export const JOB_STATUS_TEXT: Record<string, MessageKey> = {
  waiting: I18N_KEYS.JOBS_STATE_WAITING,
  running: I18N_KEYS.SCAN_JOBS_STATUS_RUNNING,
  finished: I18N_KEYS.SCAN_JOBS_STATUS_FINISHED,
  failed: I18N_KEYS.SCAN_JOBS_STATUS_FAILED,
  cancelled: I18N_KEYS.SCAN_JOBS_STATUS_CANCELLED,
  lost: I18N_KEYS.SCAN_JOBS_STATUS_LOST,
  skipped: I18N_KEYS.SCAN_JOBS_STATUS_SKIPPED,
};

/** The columns of the table of the jobs by id, with their head texts, and the key the widths are
 * kept under. */
export const JOBS_TABLE_KEY = "scan-jobs";
/** The ids of the columns of that table. */
export const JOB_COLUMN = {
  started: "started",
  origin: "origin",
  mode: "mode",
  status: "status",
  progress: "progress",
  duration: "duration",
} as const;
export const JOB_COLUMNS = [
  { id: JOB_COLUMN.started, label: I18N_KEYS.SCAN_JOBS_COLUMN_STARTED, number: false },
  { id: JOB_COLUMN.origin, label: I18N_KEYS.SCAN_JOBS_COLUMN_ORIGIN, number: false },
  { id: JOB_COLUMN.mode, label: I18N_KEYS.SCAN_JOBS_COLUMN_MODE, number: false },
  { id: JOB_COLUMN.status, label: I18N_KEYS.SCAN_JOBS_COLUMN_STATUS, number: false },
  { id: JOB_COLUMN.progress, label: I18N_KEYS.SCAN_JOBS_COLUMN_PROGRESS, number: false },
  { id: JOB_COLUMN.duration, label: I18N_KEYS.SCAN_JOBS_COLUMN_DURATION, number: true },
] as const;
/** The newest job first until a column is pressed. */
export const JOBS_DEFAULT_SORT = { column: JOB_COLUMN.started, direction: "descending" } as const;

/** The events of a level 2 pass (ADR 0072, decision 6). */
export const LEVEL2_EVENT = {
  progressed: "level2_progressed",
  finished: "level2_finished",
} as const;

/** Why a scan stopped without a snapshot. */
export const STOP = { cancelled: "cancelled", failed: "failed" } as const;

/** How a scan ends. */
export const STATE = {
  running: "running",
  done: "done",
  cancelled: "cancelled",
  failed: "failed",
} as const;

/** Names and details of the stages. */
export const STAGE_TEXT: Record<(typeof STAGES)[number], { name: MessageKey; detail: MessageKey }> =
  {
    fetch: { name: I18N_KEYS.SCAN_STAGE_FETCH, detail: I18N_KEYS.SCAN_STAGE_FETCH_DETAIL },
    discover: {
      name: I18N_KEYS.SCAN_STAGE_DISCOVER,
      detail: I18N_KEYS.SCAN_STAGE_DISCOVER_DETAIL,
    },
    analyze: { name: I18N_KEYS.SCAN_STAGE_ANALYZE, detail: I18N_KEYS.SCAN_STAGE_ANALYZE_DETAIL },
    resolve: { name: I18N_KEYS.SCAN_STAGE_RESOLVE, detail: I18N_KEYS.SCAN_STAGE_RESOLVE_DETAIL },
    measure: { name: I18N_KEYS.SCAN_STAGE_MEASURE, detail: I18N_KEYS.SCAN_STAGE_MEASURE_DETAIL },
    persist: { name: I18N_KEYS.SCAN_STAGE_PERSIST, detail: I18N_KEYS.SCAN_STAGE_PERSIST_DETAIL },
  };

/** The time budgets shown on the screen, in the order of the mock: the key in the output of
 * `status.info` and the name of the budget. */
export const BUDGET_ROWS = [
  { key: "cold_start", name: I18N_KEYS.SCAN_BUDGET_COLD_START },
  { key: "search_keystroke", name: I18N_KEYS.SCAN_BUDGET_SEARCH_KEYSTROKE },
  { key: "explorer_switch", name: I18N_KEYS.SCAN_BUDGET_EXPLORER_SWITCH },
  { key: "usages_query", name: I18N_KEYS.SCAN_BUDGET_USAGES_QUERY },
  { key: "graph_layout", name: I18N_KEYS.SCAN_BUDGET_GRAPH_LAYOUT },
  { key: "full_scan_100k_loc", name: I18N_KEYS.SCAN_BUDGET_FULL_SCAN },
  { key: "incremental_rescan", name: I18N_KEYS.SCAN_BUDGET_INCREMENTAL },
] as const;

/** The command that cancels a running scan, and the key that triggers it. */
export const CANCEL_COMMAND = "projects.cancel";
/** The route of the event stream. */
export const EVENTS_PATH = "/api/v1/events";
/** Schemes of the stream for a page loaded over `http:` and over `https:`. */
export const SOCKET_SCHEME: Record<string, string> = { "http:": "ws:", "https:": "wss:" };
/** Scheme used when the page has none of the two. */
export const SOCKET_SCHEME_DEFAULT = "ws:";
/** Separates the scheme from the host. */
export const SCHEME_SEPARATOR = "//";
/** Wait before the stream is opened again after it was lost, in milliseconds. */
export const RECONNECT_MS = 2000;
/** While a scan runs, the page asks the list of projects this often whether it still does, so that
 * a lost event does not leave a run open for good. */
export const RESYNC_MS = 10_000;
/** A run younger than this is not closed by the list: the server may not have marked it yet. */
export const SETTLE_GRACE_MS = 5000;
/** Runs that are remembered, newest last. */
export const MAX_RUNS = 20;

/** Percent of a whole. */
export const PERCENT = 100;
/** Milliseconds in a second. */
export const MS_PER_SECOND = 1000;
/** Fewest files a rate needs before the remaining time is estimated. */
export const MIN_FILES_FOR_ESTIMATE = 20;

/** How many recent scans are listed. */
export const RECENT_LIMIT = 6;

/** Unit of the width of the progress bar. */
export const PERCENT_SIGN = "%";
/** Range of the progress bar for assistive technology. */
export const PROGRESS_MIN = 0;
export const PROGRESS_MAX = PERCENT;

/** How a stage of a run stands. */
export const STAGE_STATE = {
  waiting: "waiting",
  running: "running",
  done: "done",
  stopped: "stopped",
} as const;

/** The mark in front of a stage: a check once done, a dot while it runs, a bang when stopped. */
export const STAGE_MARKS = {
  waiting: "",
  running: "•",
  done: "✓",
  stopped: "!",
} as const;

/** The state of a run that counts as good, for the colour of a measured budget. */
export const GOOD = "good";
/** Attribute that carries the state of a row for the styles. */
export const STATE_ATTRIBUTE = "data-state";

/** Index of a run that is not in the list. */
export const NOT_FOUND = -1;

/** The budget that is defined for a project of a given size, and that size in lines of code. */
export const FULL_SCAN_BUDGET = "full_scan_100k_loc";
export const FULL_SCAN_LOC = 100_000;

/** Joins branch and commit in the header of the screen, and how many characters of the commit
 * are shown. */
export const BRANCH_COMMIT_JOIN = " @ ";
export const SHORT_COMMIT_LENGTH = 7;

/** The state of a screen that has no run to show. */
export const IDLE = "idle";

/** The most a scan that still runs says of itself: the stages after the files are not counted. */
export const LAST_RUNNING_PERCENT = 99;

/** Start of the id of the note under a stage that cannot say how far it has come. */
export const NOTE_ID_PREFIX = "scan-stage-note-";

/** Id of the command that lists the last scans of a project (ADR 0097). */
export const COMMAND_SCANS_LIST = "scans.list";

/** Id of the command that lists the kept snapshots of a project (ADR 0155). */
export const COMMAND_SNAPSHOTS_LIST = "snapshots.list";
/** Bytes in one megabyte, the unit of `snapshots.warn_size_mb`. */
export const BYTES_PER_MB = 1024 * 1024;
/** The command that deletes chosen snapshots of a project (ADR 0272). */
export const COMMAND_SNAPSHOTS_DELETE = "snapshots.delete";

/** Id of the command that finds the snapshot of a tag, commit or branch (ADR 0263). */
export const COMMAND_RESOLVE_BASE = "snapshots.resolve_base";

/** Ids of the commands that scan the base of a comparison and delete the base scans (ADR 0305). */
export const COMMAND_SCAN_BASE = "snapshots.scan_base";
export const COMMAND_DELETE_BASE = "snapshots.delete_base";
/** The error code that says a base was never scanned. */
export const BASE_NEVER_SCANNED = "CMP-403";

/** The two failures of "Change since" that have no error code. */
export const SINCE_NOTE = { current: "current", other: "other" } as const;

/** What the base of "change since" can name; the values are those of `BaseKind`. */
export const BASE_KIND = { tag: "tag", commit: "commit", branch: "branch" } as const;
export type BaseKind = (typeof BASE_KIND)[keyof typeof BASE_KIND];

/** The columns of the table of the last scans by id, with their head texts, and the key the widths
 * are kept under. */
export const RECENT_TABLE_KEY = "scan-recent";
export const RECENT_COLUMN_ID = {
  time: "time",
  mode: "mode",
  duration: "duration",
  changed: "changed",
  result: "result",
  version: "version",
  origin: "origin",
} as const;

export const RECENT_COLUMNS = [
  { id: RECENT_COLUMN_ID.time, label: I18N_KEYS.SCAN_HISTORY_COLUMN_TIME, number: false },
  { id: RECENT_COLUMN_ID.mode, label: I18N_KEYS.SCAN_HISTORY_COLUMN_MODE, number: false },
  { id: RECENT_COLUMN_ID.duration, label: I18N_KEYS.SCAN_HISTORY_COLUMN_DURATION, number: false },
  { id: RECENT_COLUMN_ID.changed, label: I18N_KEYS.SCAN_HISTORY_COLUMN_CHANGED, number: false },
  { id: RECENT_COLUMN_ID.result, label: I18N_KEYS.SCAN_RECENT_COLUMN_RESULT, number: false },
  { id: RECENT_COLUMN_ID.version, label: I18N_KEYS.SCAN_RECENT_COLUMN_VERSION, number: false },
  { id: RECENT_COLUMN_ID.origin, label: I18N_KEYS.SCAN_RECENT_COLUMN_ORIGIN, number: false },
] as const;

/** The columns of the table of the stored snapshots and the key their widths are kept under. */
export const SNAPSHOT_TABLE_KEY = "scan-snapshots";
export const SNAPSHOT_COLUMN_ID = {
  time: "time",
  branch: "branch",
  commit: "commit",
  tag: "tag",
  changed: "changed",
  files: "files",
  symbols: "symbols",
  scans: "scans",
} as const;
/** Width of the column with the button "compare with current" after the resizable columns of the
 * list of snapshots (the button and the padding of its cell). */
export const SNAPSHOT_ACTION_PX = 340;

export const SNAPSHOT_COLUMNS = [
  { id: SNAPSHOT_COLUMN_ID.time, label: I18N_KEYS.SCAN_HISTORY_COLUMN_TIME, number: false },
  { id: SNAPSHOT_COLUMN_ID.branch, label: I18N_KEYS.SCAN_SNAPSHOTS_COLUMN_BRANCH, number: false },
  { id: SNAPSHOT_COLUMN_ID.commit, label: I18N_KEYS.SCAN_SNAPSHOTS_COLUMN_COMMIT, number: false },
  { id: SNAPSHOT_COLUMN_ID.tag, label: I18N_KEYS.SCAN_SNAPSHOTS_COLUMN_TAG, number: false },
  { id: SNAPSHOT_COLUMN_ID.changed, label: I18N_KEYS.SCAN_HISTORY_COLUMN_CHANGED, number: false },
  { id: SNAPSHOT_COLUMN_ID.files, label: I18N_KEYS.SCAN_HISTORY_COLUMN_FILES, number: false },
  { id: SNAPSHOT_COLUMN_ID.symbols, label: I18N_KEYS.SCAN_COLUMN_SYMBOLS, number: false },
  { id: SNAPSHOT_COLUMN_ID.scans, label: I18N_KEYS.SCAN_SNAPSHOTS_COLUMN_SCANS, number: false },
] as const;
/** The number of columns the open row of a snapshot spans: the columns of the table, the button. */
export const SNAPSHOT_SPAN = SNAPSHOT_COLUMNS.length + 1;
/** The number of values the counter of a project takes in a snapshot id: the id carries the project
 * number above it (ADR 0095), so `id % SNAPSHOT_COUNTER_SPAN` is the number of the snapshot within
 * its project, the one the screen shows. */
export const SNAPSHOT_COUNTER_SPAN = 2 ** 33;
/** Between the facts over the details of a snapshot. */
export const FACT_SEPARATOR = " · ";
/** How many snapshots the comparison of two takes. */
export const COMPARE_PICKS = 2;

/** How the day and the time of a scan are written in the list of the last scans. */
export const HISTORY_MOMENT: Intl.DateTimeFormatOptions = {
  dateStyle: "short",
  timeStyle: "short",
};

/** Between the parts of the note under a figure. */
export const NOTE_SEPARATOR = " · ";

/** Id of the command that lists the files of the newest scan with syntax errors (ADR 0122). */
export const COMMAND_SYNTAX_ERRORS = "scans.syntax_errors";

/** The columns of the table of files with syntax errors by id, with their head texts, and the key
 * the widths are kept under. */
export const SYNTAX_TABLE_KEY = "scan-syntax-errors";
export const SYNTAX_COLUMN = {
  path: "path",
  language: "language",
  lines: "lines",
  symbol: "symbol",
  line: "line",
  problem: "problem",
  code: "code",
} as const;
export const SYNTAX_COLUMNS = [
  { id: SYNTAX_COLUMN.symbol, label: I18N_KEYS.SCAN_SYNTAX_COLUMN_SYMBOL, number: false },
  { id: SYNTAX_COLUMN.path, label: I18N_KEYS.SCAN_SYNTAX_COLUMN_PATH, number: false },
  { id: SYNTAX_COLUMN.language, label: I18N_KEYS.SCAN_SYNTAX_COLUMN_LANGUAGE, number: false },
  { id: SYNTAX_COLUMN.lines, label: I18N_KEYS.SCAN_SYNTAX_COLUMN_LINES, number: true },
  { id: SYNTAX_COLUMN.line, label: I18N_KEYS.SCAN_SYNTAX_COLUMN_LINE, number: true },
  { id: SYNTAX_COLUMN.problem, label: I18N_KEYS.SCAN_SYNTAX_COLUMN_PROBLEM, number: false },
  { id: SYNTAX_COLUMN.code, label: I18N_KEYS.SCAN_SYNTAX_COLUMN_CODE, number: false },
] as const;
/** How many columns of the table (symbol, path, language, lines) a further problem of a file leaves
 * empty before its own cells. */
export const SYNTAX_PLACE_COLUMNS = 4;
/** The kind of a syntax problem in which a token is missing. */
export const PROBLEM_MISSING = "missing";
/** Whether the list of files with syntax errors starts without the files of test folders: a fixture
 * that is broken on purpose is no finding. */
export const HIDE_TESTS_BY_DEFAULT = true;
/** The code of the warning that a scan found files with syntax errors. */
export const SYNTAX_WARNING = "PRS-103";

/** Id of the command that reads how many scans a project keeps (ADR 0133). */
export const COMMAND_RETENTION_GET = "retention.get";
/** Id of the command that sets how many last scans a project lists (ADR 0155). */
export const COMMAND_RETENTION_SET_RECENT = "retention.set_recent";
/** The ARIA role of an entry of the menu "New scan". */
export const MENU_ITEM_ROLE = "menuitem";
/** The kind of popup that the button "New scan" opens. */
export const MENU_POPUP = "menu";
/** The id of the head of the settings dialog, which names the dialog. */
export const SETTINGS_DIALOG_TITLE_ID = "scan-settings-title";

/** Id of the command that lists the places that match several symbols (`RES-301`). */
export const COMMAND_AMBIGUOUS_PLACES = "scans.ambiguous_places";
/** The code of the warning that a scan found places that match several symbols. */
export const AMBIGUOUS_WARNING = "RES-301";
/** Id of the title of the dialog with the places, for `aria-labelledby`. */
export const AMBIGUOUS_DIALOG_TITLE_ID = "ambiguous-places-title";
/** Between the possible targets of a place. */
export const CANDIDATES_SEPARATOR = ", ";
/** The columns of the table of ambiguous places by id, with their head texts, and the key the
 * widths are kept under. */
export const AMBIGUOUS_TABLE_KEY = "scan-ambiguous-places";
export const AMBIGUOUS_COLUMN = {
  path: "path",
  line: "line",
  symbol: "symbol",
  candidates: "candidates",
} as const;
export const AMBIGUOUS_COLUMNS = [
  { id: AMBIGUOUS_COLUMN.path, label: I18N_KEYS.SCAN_AMBIGUOUS_COLUMN_PATH, number: false },
  { id: AMBIGUOUS_COLUMN.line, label: I18N_KEYS.SCAN_AMBIGUOUS_COLUMN_LINE, number: true },
  { id: AMBIGUOUS_COLUMN.symbol, label: I18N_KEYS.SCAN_AMBIGUOUS_COLUMN_SYMBOL, number: false },
  {
    id: AMBIGUOUS_COLUMN.candidates,
    label: I18N_KEYS.SCAN_AMBIGUOUS_COLUMN_CANDIDATES,
    number: false,
  },
] as const;

/** Joins the parts of the tie key of two places, so that "a.rs" + 10 and "a.rs1" + 0 differ. */
export const TIE_SEPARATOR = "\n";

/** The commands of the releases (ADR 0290). */
export const COMMAND_RELEASES_LIST = "releases.list";
export const COMMAND_RELEASES_SUGGEST = "releases.suggest_name";
export const COMMAND_RELEASES_NAME = "releases.name";
export const COMMAND_RELEASES_CLEAR = "releases.clear";
export const COMMAND_RELEASES_DELETE = "releases.delete";
/** The longest name and note of a release, as the server checks them (`PRJ-130`). */
export const RELEASE_NAME_MAX = 64;
export const RELEASE_NOTE_MAX = 200;
/** The codes the check of a name answers with, as the server does: not valid, or taken. */
export const RELEASE_ERROR = { invalid: "PRJ-130", taken: "PRJ-131" } as const;
/** The key in a field of a dialog of the releases that sends it. */
export const RELEASE_SUBMIT_KEY = "Enter";
/** The mark in front of the name of a release. */
export const RELEASE_FLAG = "\u2691";
/** The space between the flag and the name of a release. */
export const RELEASE_FLAG_GAP = " ";
/** The mode of a snapshot that a scan read only in part. */
export const SNAPSHOT_MODE_INCREMENTAL = "incremental";
/** The ways to create a release: a new full scan, or a snapshot that exists. */
export const RELEASE_MODE = { scan: "scan", adopt: "adopt" } as const;
export type ReleaseMode = (typeof RELEASE_MODE)[keyof typeof RELEASE_MODE];
export const RELEASE_DIALOG_TITLE_ID = "release-dialog-title";
export const RELEASE_DELETE_TITLE_ID = "release-delete-title";
export const SNAPSHOT_DELETE_TITLE_ID = "snapshot-delete-title";
export const RELEASE_MODE_GROUP = "release-mode";
/** The columns of the list of releases and the key their widths are kept under. */
export const RELEASE_TABLE_KEY = "scan-releases";
export const RELEASE_COLUMN_ID = {
  name: "name",
  created: "created",
  origin: "origin",
  scope: "scope",
} as const;
/** Width of the column of buttons after the resizable columns of the list of releases. */
export const RELEASE_ACTION_PX = 300;
export const RELEASE_COLUMNS = [
  { id: RELEASE_COLUMN_ID.name, label: I18N_KEYS.RELEASE_COLUMN_NAME, number: false },
  { id: RELEASE_COLUMN_ID.created, label: I18N_KEYS.RELEASE_COLUMN_CREATED, number: false },
  { id: RELEASE_COLUMN_ID.origin, label: I18N_KEYS.RELEASE_COLUMN_ORIGIN, number: false },
  { id: RELEASE_COLUMN_ID.scope, label: I18N_KEYS.RELEASE_COLUMN_SCOPE, number: false },
] as const;
