import { I18N_KEYS } from "../../shared/i18n/keys";
import type { MessageKey } from "../../shared/i18n/i18n";
import { TONE } from "../../shared/ui/consts";
import type { PillTone } from "../../shared/ui/Pill";

/** Ids of the commands of the screen (crates/app/src/ui_commands/consts.rs). */
export const COMMAND = {
  list: "snapshots.list",
  impact: "scans.impact",
  markdown: "scans.impact_markdown",
  metrics: "scans.metrics",
  metricsMarkdown: "scans.metrics_markdown",
  locate: "explorer.locate",
  reviewList: "review.list",
  reviewGet: "review.get",
  reviewCreate: "review.create",
  reviewSetState: "review.set_state",
  reviewDelete: "review.delete",
  reviewLevels: "review.levels",
  reviewCodeDiff: "review.code_diff",
  reviewChangeScope: "review.change_scope",
} as const;

/** The two views of the screen (ADR 0097). */
export const TAB = {
  impact: "impact",
  compare: "compare",
  metrics: "metrics",
  review: "review",
} as const;

/** The tabs in their order, with their texts. */
export const TABS = [
  { id: TAB.impact, label: I18N_KEYS.CHANGE_VIEW_TAB_IMPACT },
  { id: TAB.compare, label: I18N_KEYS.CHANGE_VIEW_TAB_COMPARE },
  { id: TAB.metrics, label: I18N_KEYS.CHANGE_VIEW_TAB_METRICS },
  { id: TAB.review, label: I18N_KEYS.CHANGE_REVIEW_TAB },
] as const;

/** Start of the ids of the tab buttons, and the id of the panel they control. */
export const TAB_ID_PREFIX = "change-tab-";
export const PANEL_ID = "change-panel";
/** The ARIA roles of the tab list. */
export const ROLE = { tablist: "tablist", tab: "tab", tabpanel: "tabpanel", grid: "grid" } as const;
/** The `tabindex` of the selected tab and of the others. */
export const TAB_STOP = { on: 0, off: -1 } as const;

/** What happened to a symbol, as the answer names it. */
export const CAUSE = { removed: "removed", changed: "changed", added: "added" } as const;
/** The cause of a symbol that has the same key in another file. */
export const CAUSE_MOVED = "moved";
/** Why a symbol counts as changed. */
export const REASON = {
  signature: "signature",
  visibility: "visibility",
  content: "content",
  value: "value",
} as const;
/** The status and the confidence of a usage. */
export const STATUS = { adapted: "adapted", notTouched: "not_touched" } as const;
export const CONFIDENCE = { certain: "certain", probable: "probable" } as const;
/** The visibility that counts as public in the table. */
export const PUBLIC_VISIBILITY = "public";

/** The text of a visibility, by the word the answer uses. */
export const VISIBILITY_TEXT: Record<string, MessageKey> = {
  public: I18N_KEYS.CHANGE_VIEW_VISIBILITY_PUBLIC,
  protected: I18N_KEYS.CHANGE_VIEW_VISIBILITY_PROTECTED,
  internal: I18N_KEYS.CHANGE_VIEW_VISIBILITY_INTERNAL,
  private: I18N_KEYS.CHANGE_VIEW_VISIBILITY_PRIVATE,
};

/** A pill of the table: its text and its tone as in the mocks. */
export interface PillSpec {
  label: MessageKey;
  tone: PillTone;
  /** The tooltip that explains what the pill means. */
  hint: MessageKey;
}
/** The pill that names a reason of a change, by the word the answer uses. */
export const REASON_PILL: Record<string, PillSpec> = {
  signature: {
    label: I18N_KEYS.CHANGE_VIEW_KIND_SIGNATURE,
    tone: TONE.warn,
    hint: I18N_KEYS.CHANGE_VIEW_KIND_SIGNATURE_HINT,
  },
  visibility: {
    label: I18N_KEYS.CHANGE_VIEW_KIND_VISIBILITY,
    tone: TONE.warn,
    hint: I18N_KEYS.CHANGE_VIEW_KIND_VISIBILITY_HINT,
  },
  content: {
    label: I18N_KEYS.CHANGE_VIEW_KIND_CONTENT,
    tone: TONE.neutral,
    hint: I18N_KEYS.CHANGE_VIEW_KIND_CONTENT_HINT,
  },
  value: {
    label: I18N_KEYS.CHANGE_VIEW_KIND_VALUE,
    tone: TONE.neutral,
    hint: I18N_KEYS.CHANGE_VIEW_KIND_VALUE_HINT,
  },
};
/** The pill of a symbol that only an older of several chosen target snapshots has (ADR 0278). */
export const IN_BETWEEN_PILL: PillSpec = {
  label: I18N_KEYS.CHANGE_VIEW_KIND_IN_BETWEEN,
  tone: TONE.neutral,
  hint: I18N_KEYS.CHANGE_VIEW_KIND_IN_BETWEEN_HINT,
};
/** The pill of a move that was found by name and shape, not by the key (ADR 0225). */
export const BY_SHAPE_PILL: PillSpec = {
  label: I18N_KEYS.CHANGE_VIEW_KIND_BY_SHAPE,
  tone: TONE.warn,
  hint: I18N_KEYS.CHANGE_VIEW_KIND_BY_SHAPE_HINT,
};
/** The pill that names what happened to a symbol that did not change in place. */
export const CAUSE_PILL: Record<string, PillSpec> = {
  removed: {
    label: I18N_KEYS.CHANGE_VIEW_KIND_REMOVED,
    tone: TONE.bad,
    hint: I18N_KEYS.CHANGE_VIEW_KIND_REMOVED_HINT,
  },
  added: {
    label: I18N_KEYS.CHANGE_VIEW_KIND_ADDED,
    tone: TONE.good,
    hint: I18N_KEYS.CHANGE_VIEW_KIND_ADDED_HINT,
  },
  moved: {
    label: I18N_KEYS.CHANGE_VIEW_KIND_MOVED,
    tone: TONE.neutral,
    hint: I18N_KEYS.CHANGE_VIEW_KIND_MOVED_HINT,
  },
};

/** The mark in front of a row of the table, as in the mock: plus, tilde, minus. */
export const MARK: Record<string, string> = { added: "+", changed: "~", removed: "−", moved: "→" };
/** The sign in front of a line of a changed signature. */
export const SIGN = { before: "−", after: "+" } as const;
/** Joins the parts of a short line, such as the numbers under a figure. */
export const PART_SEPARATOR = " · ";
/** Joins the places of a violation. */
export const EDGE_SEPARATOR = "; ";
/** Joins the old and the new place of a symbol that moved. */
export const MOVE_ARROW = " → ";
/** Separates a file from the line in it. */
export const LINE_SEPARATOR = ":";
/** Joins the parts of the key that makes usages one row; no part can hold it. */
export const LINE_KEY_SEPARATOR = "\u001f";
/** Joins the columns of the usages one row holds. */
export const COLUMN_JOIN = ", ";
/** The sign before the count of usages that one row holds. */
export const TIMES_SIGN = "×";
/** How many characters of a commit the chips show. */
export const SHORT_COMMIT = 7;
/** The arrow between the two scans of a comparison. */
export const SCAN_ARROW = "→";

/** The ids of the columns of the table of the impact (the sort and the widths go by them). */
export const SYMBOL_COLUMN = {
  symbol: "symbol",
  owner: "owner",
  change: "change",
  visibility: "visibility",
  usages: "usages",
  state: "state",
} as const;

/** The columns of the table of the symbols by id, with their head texts, and the key the widths are
 * kept under. */
export const SYMBOL_TABLE_KEY = "change-symbols";
export const SYMBOL_COLUMNS = [
  { id: SYMBOL_COLUMN.change, label: I18N_KEYS.CHANGE_VIEW_COL_CHANGE, number: false },
  { id: SYMBOL_COLUMN.symbol, label: I18N_KEYS.CHANGE_VIEW_COL_SYMBOL, number: false },
  { id: SYMBOL_COLUMN.owner, label: I18N_KEYS.CHANGE_VIEW_COL_OWNER, number: false },
  { id: SYMBOL_COLUMN.visibility, label: I18N_KEYS.CHANGE_VIEW_COL_VISIBILITY, number: false },
  { id: SYMBOL_COLUMN.usages, label: I18N_KEYS.CHANGE_VIEW_COL_USAGES, number: true },
  { id: SYMBOL_COLUMN.state, label: I18N_KEYS.CHANGE_VIEW_COL_STATE, number: true },
] as const;

/** Keys that move the selection of the table, and how far each moves; Home and End go to the ends. */
export const ROW_KEY = {
  next: "ArrowDown",
  previous: "ArrowUp",
  first: "Home",
  last: "End",
} as const;
/** Start of the ids of the rows, so that the table can name the selected one. */
export const ROW_ID_PREFIX = "change-row-";
/** Scrolls a selected row into view without moving the page more than needed. */
export const SCROLL_NEAREST: ScrollIntoViewOptions = { block: "nearest" };

/** The ids of the two selectors of the scans. */
export const BASE_FIELD_ID = "change-base";
export const TARGET_FIELD_ID = "change-target";

/** The word for what a change did to a critical symbol, by the word the answer uses. */
/** What happened to a critical symbol, by the word of the answer. */
export const OUTCOME = { removed: "removed" } as const;
export const OUTCOME_TEXT: Record<string, MessageKey> = {
  removed: I18N_KEYS.CHANGE_VIEW_OUTCOME_REMOVED,
  moved: I18N_KEYS.CHANGE_VIEW_OUTCOME_MOVED,
  changed: I18N_KEYS.CHANGE_VIEW_OUTCOME_CHANGED,
};

/** The fewest scans a comparison needs. */
export const MIN_SCANS = 2;
/** The index `findIndex` answers when nothing matches. */
export const NOT_FOUND = -1;
/** The snapshots of a comparison of two: the base and the target; the timeline needs more. */
export const BASE_AND_TARGET = 2;
/** What a snapshot is in a comparison of several: the base, one in between or the target. */
export const STEP = { base: "base", between: "between", target: "target" } as const;
export type Step = (typeof STEP)[keyof typeof STEP];

/** The visibility the filter "only public" keeps. */
export const VISIBILITY_PUBLIC = "public";
/** The value of a choice of the filter that lets everything pass. */
export const FILTER_ALL = "all";
/** How long the screen waits after the last change of the filter before it asks the server. */
export const FILTER_DELAY_MS = 250;
/** The kinds of change the filter offers, in the order of the table, with their texts. */
export const CAUSE_CHOICES = [
  { id: CAUSE.removed, label: I18N_KEYS.CHANGE_VIEW_FILTER_CAUSE_REMOVED },
  { id: CAUSE.changed, label: I18N_KEYS.CHANGE_VIEW_FILTER_CAUSE_CHANGED },
  { id: CAUSE_MOVED, label: I18N_KEYS.CHANGE_VIEW_FILTER_CAUSE_MOVED },
  { id: CAUSE.added, label: I18N_KEYS.CHANGE_VIEW_FILTER_CAUSE_ADDED },
] as const;
/** Joins the letter of a symbol kind and its name in the choice of the filter. */
export const KIND_JOIN = " · ";
/** The id of the search field of the filter. */
export const FILTER_FIELD_ID = "change-filter-query";

/** The columns of the list of the comparison by id, with their head texts, and the key the widths
 * are kept under. */
export const COMPARE_TABLE_KEY = "change-compare";
export const COMPARE_COLUMN = {
  risk: "risk",
  change: "change",
  symbol: "symbol",
  code: "code",
  path: "path",
  from: "from",
} as const;
export const COMPARE_COLUMNS = [
  { id: COMPARE_COLUMN.risk, label: I18N_KEYS.CHANGE_VIEW_COL_RISK, number: false },
  { id: COMPARE_COLUMN.change, label: I18N_KEYS.CHANGE_VIEW_COL_CHANGE, number: false },
  { id: COMPARE_COLUMN.symbol, label: I18N_KEYS.CHANGE_VIEW_COL_SYMBOL, number: false },
  { id: COMPARE_COLUMN.code, label: I18N_KEYS.CHANGE_VIEW_COL_CODE, number: false },
  { id: COMPARE_COLUMN.path, label: I18N_KEYS.CHANGE_VIEW_COL_PATH, number: false },
] as const;
/** The same list with the column "State from" after "Change": it is there only when the target is made
 * of several snapshots (ADR 0278), and has its own widths and layout. */
export const COMPARE_TABLE_KEY_MANY = "change-compare-many";
export const COMPARE_COLUMNS_MANY = [
  COMPARE_COLUMNS[0],
  COMPARE_COLUMNS[1],
  { id: COMPARE_COLUMN.from, label: I18N_KEYS.CHANGE_VIEW_COL_FROM, number: false },
  ...COMPARE_COLUMNS.slice(2),
] as const;

/** The levels of attention by the word the answer uses (ADR 0291). */
export const RISK_LEVEL = { high: "high", medium: "medium", routine: "routine" } as const;
/** How a level sorts: the higher the level, the higher the number. */
export const RISK_RANK: Record<string, number> = {
  [RISK_LEVEL.routine]: 0,
  [RISK_LEVEL.medium]: 1,
  [RISK_LEVEL.high]: 2,
};
/** The pill of a level: its text, its tone and the tooltip. */
export const RISK_PILL: Record<string, PillSpec> = {
  [RISK_LEVEL.high]: {
    label: I18N_KEYS.CHANGE_VIEW_RISK_HIGH,
    tone: TONE.bad,
    hint: I18N_KEYS.CHANGE_VIEW_RISK_HIGH_HINT,
  },
  [RISK_LEVEL.medium]: {
    label: I18N_KEYS.CHANGE_VIEW_RISK_MEDIUM,
    tone: TONE.warn,
    hint: I18N_KEYS.CHANGE_VIEW_RISK_MEDIUM_HINT,
  },
  [RISK_LEVEL.routine]: {
    label: I18N_KEYS.CHANGE_VIEW_RISK_ROUTINE,
    tone: TONE.neutral,
    hint: I18N_KEYS.CHANGE_VIEW_RISK_ROUTINE_HINT,
  },
};
/** The text of a reason of a level, by the word the answer uses; the text takes `count`. */
export const RISK_REASON_TEXT: Record<string, MessageKey> = {
  critical: I18N_KEYS.CHANGE_VIEW_RISK_REASON_CRITICAL,
  layer_break: I18N_KEYS.CHANGE_VIEW_RISK_REASON_LAYER_BREAK,
  open_usages: I18N_KEYS.CHANGE_VIEW_RISK_REASON_OPEN_USAGES,
  many_callers: I18N_KEYS.CHANGE_VIEW_RISK_REASON_MANY_CALLERS,
  complexity: I18N_KEYS.CHANGE_VIEW_RISK_REASON_COMPLEXITY,
  new_finding: I18N_KEYS.CHANGE_VIEW_RISK_REASON_NEW_FINDING,
  untested: I18N_KEYS.CHANGE_VIEW_RISK_REASON_UNTESTED,
  hotspot: I18N_KEYS.CHANGE_VIEW_RISK_REASON_HOTSPOT,
};
/** What separates the reasons of a level in a line. */
export const RISK_REASON_JOIN = "; ";

/** The levels of the view "Metrics" by the word the answer uses, in the order of the choice, with
 * their texts and the letter of the tag in front of an object. */
export const METRICS_LEVEL = { member: "member", type: "type", module: "module" } as const;
export const METRICS_LEVELS = [
  { id: METRICS_LEVEL.member, label: I18N_KEYS.CHANGE_METRICS_LEVEL_MEMBER, tag: "M" },
  { id: METRICS_LEVEL.type, label: I18N_KEYS.CHANGE_METRICS_LEVEL_TYPE, tag: "T" },
  { id: METRICS_LEVEL.module, label: I18N_KEYS.CHANGE_METRICS_LEVEL_MODULE, tag: "N" },
] as const;
/** The id of the choice of the level. */
export const METRICS_LEVEL_FIELD_ID = "change-metrics-level";

/** The metrics by the word the answer uses (`MetricKind::label`), in the order of the filter. */
export const METRIC = {
  cc: "cc",
  mi: "mi",
  loc: "loc",
  ce: "ce",
  instability: "instability",
} as const;
/** The value of the filter that shows every metric. */
export const METRIC_ALL = "all";
/** The choices of the filter by metric, in the order of the mock, with their texts. */
export const METRIC_CHOICES = [
  { id: METRIC_ALL, label: I18N_KEYS.CHANGE_METRICS_FILTER_ALL },
  { id: METRIC.cc, label: I18N_KEYS.CHANGE_METRICS_METRIC_CC },
  { id: METRIC.mi, label: I18N_KEYS.CHANGE_METRICS_METRIC_MI },
  { id: METRIC.loc, label: I18N_KEYS.CHANGE_METRICS_METRIC_LOC },
  { id: METRIC.ce, label: I18N_KEYS.CHANGE_METRICS_METRIC_CE },
  { id: METRIC.instability, label: I18N_KEYS.CHANGE_METRICS_METRIC_INSTABILITY },
] as const;
/** The name of a metric in a row, by the word the answer uses. */
export const METRIC_TEXT: Record<string, MessageKey> = {
  cc: I18N_KEYS.CHANGE_METRICS_METRIC_CC,
  mi: I18N_KEYS.CHANGE_METRICS_METRIC_MI,
  loc: I18N_KEYS.CHANGE_METRICS_METRIC_LOC,
  ce: I18N_KEYS.CHANGE_METRICS_METRIC_CE,
  instability: I18N_KEYS.CHANGE_METRICS_METRIC_INSTABILITY,
};
/** The tone of the pill of a move, by what the move did as the answer names it. */
export const DIRECTION_TONE: Record<string, PillTone> = {
  worse: TONE.bad,
  better: TONE.good,
  grew: TONE.warn,
};
/** How a move crossed the bound of the rating, as the answer names it, and its text. */
export const CROSSING_TEXT: Record<string, MessageKey> = {
  into_poor: I18N_KEYS.CHANGE_METRICS_CROSSING_INTO,
  out_of_poor: I18N_KEYS.CHANGE_METRICS_CROSSING_OUT,
};
/** The sign of a change, shown in front of its size. */
export const DELTA_SIGN = { up: "+", down: "−" } as const;
/** Values are shown with at most this many decimals. */
export const METRIC_DECIMALS = 2;
/** The id of the box of the list of what got worse and of what got better. */
export const METRICS_LIST = { worse: "worse", better: "better" } as const;
/** The input field with the sort of each of the two lists of the metrics. */
export const METRICS_SORT_FIELD = { worse: "sort_worse", better: "sort_better" } as const;
/** The prefix of the key under which the widths of the columns of a list are kept. */
export const METRICS_TABLE_KEY = "change-metrics-";
/** The columns of the two lists of the view "Metrics", by id. */
export const METRICS_COLUMN = {
  object: "object",
  owner: "owner",
  file: "file",
  metric: "metric",
  values: "values",
  change: "change",
} as const;
export const METRICS_COLUMNS = [
  { id: METRICS_COLUMN.object, label: I18N_KEYS.CHANGE_METRICS_COL_OBJECT, number: false },
  { id: METRICS_COLUMN.owner, label: I18N_KEYS.CHANGE_VIEW_COL_OWNER, number: false },
  { id: METRICS_COLUMN.file, label: I18N_KEYS.CHANGE_VIEW_COL_FILE, number: false },
  { id: METRICS_COLUMN.metric, label: I18N_KEYS.CHANGE_METRICS_FILTER_LABEL, number: false },
  { id: METRICS_COLUMN.values, label: I18N_KEYS.CHANGE_METRICS_COL_VALUES, number: true },
  { id: METRICS_COLUMN.change, label: I18N_KEYS.CHANGE_VIEW_COL_CHANGE, number: true },
] as const;
/** The metrics that a level does not have (ADR 0114): members have no coupling and no stability. */
export const METRICS_NOT_AT_MEMBER: readonly string[] = [METRIC.ce, METRIC.instability];
/** Joins the parts of the key that tells one object from another. */
export const OBJECT_KEY_JOIN = "\u0000";
/** What a figure shows when its number is not known. */
export const UNKNOWN_FIGURE = "–";
/** The tag of an object whose level the screen does not know. */
export const NO_TAG = "";

/** The width of the table of the view "Impact" next to the panel of the usages, and of the list
 * "Worse" next to the list "Better" in the view "Metrics", which the user can change. */
export const IMPACT_PANE_KEY = "change.impact";
export const IMPACT_PANE_BOUNDS = { initial: 700, min: 360, max: 1400 } as const;
export const REVIEW_PANE_KEY = "change.review";
export const REVIEW_PANE_BOUNDS = { initial: 360, min: 240, max: 800 } as const;
export const METRICS_PANE_KEY = "change.metrics";
export const METRICS_PANE_BOUNDS = { initial: 520, min: 320, max: 1400 } as const;
/** The custom property that carries a pane width into the style sheet of the view. */
export const PANE_WIDTH_VAR = "--pane-width";
/** The unit of the width of a pane. */
export const PANE_UNIT = "px";

/** Joins the open places of the scan and the open places over a bridge rule in one pill. */
export const OPEN_JOIN = " · ";

/** The parts of the query of the address of the screen (ADR 0157); a part that has its default
 * value is left out. */
export const ADDRESS = {
  project: "project",
  tab: "tab",
  query: "q",
  cause: "cause",
  kind: "kind",
  onlyPublic: "public",
  onlyOpen: "open",
  inBetween: "between",
  onlyHigh: "high",
  from: "from",
  base: "base",
  target: "target",
  more: "more",
  impactSort: "isort",
  compareSort: "csort",
} as const;

/** Separates the scans of a target made of several snapshots in the address. */
export const MORE_SEPARATOR = ",";
/** The text of a switch that is on in the address. */
export const ADDRESS_ON = "1";
/** The name under which the screen keeps its view state in the entry of the history. */
export const VIEW_NAME = "change";
/** The keys of the boxes that scroll; the position of each is kept. */
export const SCROLL_KEY = { symbols: "symbols", compare: "compare" } as const;

/** The two choices of the filter of the usages list: the places still open and all. */
export const OPEN_FILTER = { open: "open", all: "all" } as const;

/** The most characters of a name of a review (the field of the new review). */
export const REVIEW_NAME_MAX = 80;
/** The percentage of a whole. */
export const PERCENT = 100;

/** The place of a level in the Markdown of a review: the highest first; no level comes last. */
export const LEVEL_ORDER: Readonly<Record<string, number>> = { high: 0, medium: 1, routine: 2 };
/** The place of an item whose level is not known. */
export const LEVEL_UNKNOWN_ORDER = 3;

/** The code of a comparison whose snapshots used different naming rules (`CMP-301`). */
export const NAMING_RULES_DIFFER = "CMP-301";
