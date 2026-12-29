import { TONE } from "../../shared/ui/consts";
import type { MessageKey } from "../../shared/i18n/i18n";
import { I18N_KEYS } from "../../shared/i18n/keys";

/** The commands of the screen (crates/app/src/ui_commands/consts.rs). */
export const COMMAND = {
  trace: "symbols.trace",
  source: "explorer.source",
  snapshots: "snapshots.list",
  usages: "usages.query",
  tests: "tests.for_symbol",
  history: "git_history.symbols",
  blame: "git_history.blame",
  symbol: "explorer.symbol",
} as const;

/** What the report says about a frame (crates/application/src/stack_trace_report.rs). */
export const STATUS = {
  sure: "sure",
  probable: "probable",
  choice: "choice",
  notFound: "not_found",
  outside: "outside",
} as const;

/** The languages the user can ask for; the empty text lets the server recognise it. */
export const LANGUAGE = { auto: "", csharp: "csharp", java: "java" } as const;
export type TraceLanguage = (typeof LANGUAGE)[keyof typeof LANGUAGE];

/** The text of a language of the report, by its label. */
export const LANGUAGE_TEXT: Record<string, MessageKey> = {
  [LANGUAGE.csharp]: I18N_KEYS.TRACE_LANGUAGE_CSHARP,
  [LANGUAGE.java]: I18N_KEYS.TRACE_LANGUAGE_JAVA,
};

/** The text of a status and the tone of its pill. */
export const STATUS_LOOK = {
  [STATUS.sure]: { text: I18N_KEYS.TRACE_STATUS_SURE, tone: TONE.good },
  [STATUS.probable]: { text: I18N_KEYS.TRACE_STATUS_PROBABLE, tone: TONE.warn },
  [STATUS.choice]: { text: I18N_KEYS.TRACE_STATUS_CHOICE, tone: TONE.warn },
  [STATUS.notFound]: { text: I18N_KEYS.TRACE_STATUS_NOT_FOUND, tone: TONE.bad },
  [STATUS.outside]: { text: I18N_KEYS.TRACE_STATUS_OUTSIDE, tone: TONE.neutral },
} as const;

/** The text that says what a frame was found by. */
export const BASIS_TEXT: Record<string, MessageKey> = {
  line: I18N_KEYS.TRACE_BASIS_LINE,
  name: I18N_KEYS.TRACE_BASIS_NAME,
  bridge: I18N_KEYS.TRACE_BASIS_BRIDGE,
};

/** The keys that move the selection in the list of frames, and the step each one takes. */
export const KEY_STEP: Record<string, number> = { ArrowUp: -1, ArrowDown: 1 };

/** The choice of the newest scan in the version dropdown, and the milliseconds in a second. */
export const NEWEST = "newest";
export const MILLISECONDS = 1000;

/** The marker of the number of a line that is not in the declaration. */
export const NO_LINE = null;

/** The fewest symbols that make a choice. */
export const MIN_CANDIDATES = 2;

/** The status of a settled call that came to a value. */
export const SETTLED_OK = "fulfilled";
export const SETTLED_FAILED = "rejected";

/** The views of the result: the list (mock 155a) and the diagram by layer (mock 155b). */
export const VIEW = { list: "list", diagram: "diagram" } as const;
export type TraceView = (typeof VIEW)[keyof typeof VIEW];

/** How many frames of the way get a layer read for the diagram; a trace holds up to 200. */
export const DIAGRAM_FRAME_LIMIT = 40;
/** How many reads of the screen run at the same time. */
export const CALLS_IN_FLIGHT = 6;
/** With more candidates of a frame than this, the caller is not used to choose one: a call for each
 * would flood the server, and so large a set is not a hint anyway. */
export const PRESELECT_LIMIT = 30;

/** The key of the column for frames that no layer owns, and for those outside the project. */
export const COLUMN = { none: "none", outside: "outside", missing: "missing" } as const;

/** The rows above the steps of the diagram: the headings of the columns (the grid counts from 1). */
export const HEADING_ROWS = 2;

/** Between the layers the way crosses. */
export const LAYER_ARROW = " → ";
