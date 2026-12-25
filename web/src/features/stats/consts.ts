import { I18N_KEYS } from "../../shared/i18n/keys";

/** Ids of the commands of the statistics (crates/app/src/ui_commands/consts.rs). */
export const COMMAND = {
  overview: "stats.overview",
  ranking: "stats.ranking",
  hotspots: "stats.hotspots",
  hotspotSeries: "stats.hotspot_series",
  gitHotspots: "git_history.hotspots",
  changeCoupling: "stats.change_coupling",
  gitCoupling: "git_history.coupling",
  knowledge: "git_history.knowledge",
  knowledgeRead: "git_history.knowledge_read",
  codeMap: "stats.code_map",
  keep: "unused.keep",
  lift: "unused.lift",
} as const;

/** The locale whose short date is `2026-11-26`: the local date of today as the reason gets it. */
export const DATE_LOCALE = "sv-SE";

/** The views of the screen: the overview and one tab per ranking (ADR 0081). */
export const TAB = {
  overview: "overview",
  mostUsed: "most_used",
  unused: "unused",
  complexity: "complexity",
  size: "size",
  coupling: "coupling",
  codeMap: "code_map",
  hotspots: "hotspots",
  changeCoupling: "change_coupling",
  knowledge: "knowledge",
} as const;

/** The tabs in their order, with their texts. */
export const TABS = [
  { id: TAB.overview, label: I18N_KEYS.STATS_TAB_OVERVIEW },
  { id: TAB.mostUsed, label: I18N_KEYS.STATS_TAB_MOST_USED },
  { id: TAB.unused, label: I18N_KEYS.STATS_TAB_UNUSED },
  { id: TAB.complexity, label: I18N_KEYS.STATS_TAB_COMPLEXITY },
  { id: TAB.size, label: I18N_KEYS.STATS_TAB_SIZE },
  { id: TAB.coupling, label: I18N_KEYS.STATS_TAB_COUPLING },
  { id: TAB.codeMap, label: I18N_KEYS.STATS_TAB_CODE_MAP },
  { id: TAB.hotspots, label: I18N_KEYS.STATS_TAB_HOTSPOTS },
  { id: TAB.changeCoupling, label: I18N_KEYS.STATS_TAB_CHANGE_COUPLING },
  { id: TAB.knowledge, label: I18N_KEYS.STATS_TAB_KNOWLEDGE },
] as const;

/** The kinds of symbols a ranking holds, as the command names them. */
export const KINDS = [
  { id: "all", label: I18N_KEYS.STATS_KINDS_ALL },
  { id: "types", label: I18N_KEYS.STATS_KINDS_TYPES },
  { id: "functions", label: I18N_KEYS.STATS_KINDS_FUNCTIONS },
] as const;
export const KINDS_ALL = "all";
export const KINDS_TYPES = "types";

/** Scrolls a selected row into view without moving the page more than needed. */
export const SCROLL_NEAREST: ScrollIntoViewOptions = { block: "nearest" };

/** Which count the most used symbols are sorted by. */
export const ORDERS = [
  { id: "certain", label: I18N_KEYS.STATS_ORDER_CERTAIN },
  { id: "all", label: I18N_KEYS.STATS_ORDER_ALL },
] as const;
export const ORDER_CERTAIN = "certain";

/** The assessments of a symbol without usages, with their texts and the tone of their pill. */
export const ASSESSMENTS = [
  {
    id: "likely",
    label: I18N_KEYS.STATS_ASSESSMENT_LIKELY,
    short: I18N_KEYS.STATS_ASSESSMENT_LIKELY_SHORT,
    tone: "good",
  },
  {
    id: "public",
    label: I18N_KEYS.STATS_ASSESSMENT_PUBLIC,
    short: I18N_KEYS.STATS_ASSESSMENT_PUBLIC_SHORT,
    tone: "warn",
  },
  {
    id: "approximate",
    label: I18N_KEYS.STATS_ASSESSMENT_APPROXIMATE,
    short: I18N_KEYS.STATS_ASSESSMENT_APPROXIMATE_SHORT,
    tone: "bad",
  },
] as const;

/** The choices of the filter of the unused symbols, in the order of the list. `assessment` and
 * `reason` name the field of the request that carries the choice: "very likely unused" is an
 * assessment, "private" and "internal" are the reasons inside it. */
export const FILTER_FIELD = { assessment: "assessment", reason: "reason" } as const;

export const UNUSED_FILTERS = [
  { id: "likely", field: FILTER_FIELD.assessment, label: I18N_KEYS.STATS_ASSESSMENT_LIKELY },
  { id: "private", field: FILTER_FIELD.reason, label: I18N_KEYS.STATS_FILTER_PRIVATE },
  { id: "internal", field: FILTER_FIELD.reason, label: I18N_KEYS.STATS_FILTER_INTERNAL },
  { id: "public", field: FILTER_FIELD.assessment, label: I18N_KEYS.STATS_ASSESSMENT_PUBLIC },
  { id: "tested_only", field: FILTER_FIELD.reason, label: I18N_KEYS.STATS_FILTER_TESTED_ONLY },
  {
    id: "approximate",
    field: FILTER_FIELD.assessment,
    label: I18N_KEYS.STATS_ASSESSMENT_APPROXIMATE,
  },
] as const;

/** The text of each reason of a symbol without usages. */
export const REASON_TEXT = {
  private: I18N_KEYS.STATS_REASON_PRIVATE,
  internal: I18N_KEYS.STATS_REASON_INTERNAL,
  public: I18N_KEYS.STATS_REASON_PUBLIC,
  approximate: I18N_KEYS.STATS_REASON_APPROXIMATE,
  tested_only: I18N_KEYS.STATS_REASON_TESTED_ONLY,
} as const;

/** Joins the patterns of an entry of the exception list. */
export const LIST_JOIN = ", ";

/** Rows a ranking asks for. */
export const ROW_LIMIT = 200;

/** Rating of a complexity above the limit (crates/app/src/ui_commands/consts.rs). */
export const RATING_POOR = "poor";

/** Keys of the screen: open the selected row in the explorer, show its usages, move. */
export const KEY = {
  open: "Enter",
  space: " ",
  usages: "u",
  up: "ArrowUp",
  down: "ArrowDown",
} as const;
/** The tab stop of an element that is reached with the keyboard. */
export const FOCUSABLE = 0;
/** The text of the keys on the buttons. */
export const KEY_TEXT = { open: "Enter", usages: "U" } as const;

/** ARIA roles and values the screen sets. */
export const ROLE = {
  tablist: "tablist",
  tab: "tab",
  tabpanel: "tabpanel",
  button: "button",
  group: "group",
  img: "img",
  status: "status",
} as const;
/** Id of the panel the tabs control. */
export const PANEL_ID = "stats-panel";

/** Separates the parts of a line of details. */
/** Separator of the parts of a path; a row shows the last two. */
export const PATH_SEPARATOR = "/";
export const PATH_TAIL = 2;

/** The bar of the usages of a row, in the units of its drawing. */
export const USAGE_BAR = { width: 150, height: 8, radius: 4, viewBox: "0 0 150 8" } as const;
/** Id of the hatch pattern of the probable part of a bar, and its drawing. */
export const HATCH = {
  id: "stats-hatch",
  fill: "url(#stats-hatch)",
  size: 5,
  units: "userSpaceOnUse",
  turn: "rotate(45)",
  line: 2,
} as const;

/** The histogram of the complexity, in the units of its drawing. */
export const HISTOGRAM = {
  width: 520,
  height: 160,
  viewBox: "0 0 520 160",
  top: 18,
  bottom: 22,
  gap: 4,
  minBar: 3,
  radius: 2,
  labelGap: 4,
  axisGap: 14,
} as const;

/** Lower limits of the complexity classes of the histogram; the class above the limit of the
 * project starts at its own value so that a bar never mixes functions above and below it. */
export const COMPLEXITY_CLASS_STARTS = [1, 2, 5, 10, 20, 50, 100] as const;
/** The dash of a class range ("5–9") and the plus of the open last class ("100+"). */
export const RANGE_TEXT = { dash: "–", open: "+" } as const;

/** The picture of the hotspots, in the units of its drawing. */
export const HOTSPOTS = {
  width: 520,
  height: 180,
  viewBox: "0 0 520 180",
  left: 44,
  right: 12,
  top: 28,
  bottom: 34,
  axisTitle: 10,
  dot: 4.5,
  dotSelected: 7,
  tickGap: 14,
  labelGap: 6,
  titleGap: 30,
  minMaxX: 10,
  minMaxY: 10,
  whisker: 2,
  selectedStroke: 2,
} as const;
/** Base of the scale of the usages, and its steps on the axis. */
export const LOG_BASE = 10;
export const TEXT_ANCHOR = { start: "start", end: "end", middle: "middle" } as const;
/** Dash pattern of the line of the limit. */
export const LIMIT_DASH = "4 3";
/** Prefix of the ids of the tab buttons. */
export const TAB_ID_PREFIX = "stats-tab-";
/** How far the arrow keys move the selection. */
export const STEP = { up: -1, down: 1 } as const;
/** Value of the language field that stands for all languages. */
export const LANGUAGE_ALL = "";

/** Divides a width into its two halves. */
export const HALVES = 2;

/** The tab stop of the tab that is shown and of the others (roving tabindex). */
export const TAB_STOP = { on: 0, off: -1 } as const;

/** The tones of the counters above the unused symbols; each names a class of the screen. */
export const COUNTER_TONE = { good: "good", warn: "warn", bad: "bad", plain: "plain" } as const;

/** The columns of a ranking by id: the position, the symbol, its file, the values that depend on
 * the ranking and the cell with a button. */
export const STATS_COLUMN = {
  rank: "rank",
  name: "name",
  file: "file",
  usages: "usages",
  assessment: "assessment",
  reason: "reason",
  complexity: "complexity",
  lines: "lines",
  efferent: "efferent",
  afferent: "afferent",
  keep: "keep",
} as const;

/** The key the widths of the columns of a ranking are kept under: one per ranking. */
export const STATS_TABLE_KEY_PREFIX = "stats-";

/** The columns that sort: the symbol and its file, and the values of each ranking. */
export const RANKING_COLUMNS = {
  most_used: [
    { id: STATS_COLUMN.name, label: I18N_KEYS.STATS_COLUMN_NAME, number: false },
    { id: STATS_COLUMN.file, label: I18N_KEYS.STATS_COLUMN_FILE, number: false },
    { id: STATS_COLUMN.usages, label: I18N_KEYS.STATS_COLUMN_USAGES, number: true },
  ],
  unused: [
    { id: STATS_COLUMN.name, label: I18N_KEYS.STATS_COLUMN_NAME, number: false },
    { id: STATS_COLUMN.file, label: I18N_KEYS.STATS_COLUMN_FILE, number: false },
    { id: STATS_COLUMN.assessment, label: I18N_KEYS.STATS_COLUMN_ASSESSMENT, number: false },
    { id: STATS_COLUMN.reason, label: I18N_KEYS.STATS_COLUMN_REASON, number: false },
  ],
  complexity: [
    { id: STATS_COLUMN.name, label: I18N_KEYS.STATS_COLUMN_NAME, number: false },
    { id: STATS_COLUMN.file, label: I18N_KEYS.STATS_COLUMN_FILE, number: false },
    { id: STATS_COLUMN.complexity, label: I18N_KEYS.STATS_COLUMN_COMPLEXITY, number: true },
    { id: STATS_COLUMN.lines, label: I18N_KEYS.STATS_COLUMN_LINES, number: true },
  ],
  size: [
    { id: STATS_COLUMN.name, label: I18N_KEYS.STATS_COLUMN_NAME, number: false },
    { id: STATS_COLUMN.file, label: I18N_KEYS.STATS_COLUMN_FILE, number: false },
    { id: STATS_COLUMN.lines, label: I18N_KEYS.STATS_COLUMN_LINES, number: true },
    { id: STATS_COLUMN.complexity, label: I18N_KEYS.STATS_COLUMN_COMPLEXITY, number: true },
  ],
  coupling: [
    { id: STATS_COLUMN.name, label: I18N_KEYS.STATS_COLUMN_NAME, number: false },
    { id: STATS_COLUMN.file, label: I18N_KEYS.STATS_COLUMN_FILE, number: false },
    { id: STATS_COLUMN.efferent, label: I18N_KEYS.STATS_COLUMN_EFFERENT, number: true },
    { id: STATS_COLUMN.afferent, label: I18N_KEYS.STATS_COLUMN_AFFERENT, number: true },
  ],
} as const;

/** The parts of the query of the address of the screen (ADR 0157); a part that has its default
 * value is left out. */
export const ADDRESS = {
  tab: "tab",
  tests: "tests",
  kinds: "kinds",
  language: "language",
  order: "order",
  filter: "filter",
  sort: "sort",
  leftOut: "left_out",
  window: "window",
  view: "view",
  ccWindow: "cc_window",
  ccMin: "cc_min",
  ccHidden: "cc_hidden",
  folder: "folder",
} as const;
/** The text of a switch that is on in the address. */
export const ADDRESS_ON = "1";

/** The key under which the width of the side panel is remembered. */
export const PANEL_PANE_KEY = "stats.panel";

/** The icons of the buttons in the rows of the unused symbols. */
export const ROW_ICON = { keep: "pin", rule: "eye", lift: "undo" } as const;
/** The columns of the table of a ranking beside the ones of the ranking itself: rank and actions. */
export const FRAME_COLUMNS = 2;

/** The windows of the hotspot view in scans, and the one it starts with (ADR 0194). */
export const HOT_WINDOWS = [10, 30, 100] as const;
export const HOT_WINDOW_DEFAULT = 30;
/** The sources of the hotspots: the commits of the Git history or the changes between scans. */
export const HOT_SOURCE = { git: "git", scan: "scan" } as const;
export const HOT_SOURCE_OPTIONS = [
  { id: HOT_SOURCE.git, label: I18N_KEYS.STATS_HOT_SOURCE_GIT },
  { id: HOT_SOURCE.scan, label: I18N_KEYS.STATS_HOT_SOURCE_SCAN },
] as const;
/** The periods of the Git source in months of 30 days, and the one it starts with (ADR 0263). */
export const HOT_MONTHS = [1, 3, 6, 12] as const;
export const HOT_MONTHS_DEFAULT = 3;
/** The two ways to show the hotspots. */
/** What stands between the points of a polyline. */
export const POINT_SEPARATOR = " ";
export const HOT_VIEW = { map: "map", table: "table" } as const;
export const HOT_VIEW_OPTIONS = [
  { id: HOT_VIEW.map, label: I18N_KEYS.STATS_HOT_VIEW_MAP },
  { id: HOT_VIEW.table, label: I18N_KEYS.STATS_HOT_VIEW_TABLE },
] as const;
/** The trend of a file against the start of the window, with the text of its chip and its tone. */
export const HOT_TRENDS = {
  worse: { label: I18N_KEYS.STATS_HOT_TREND_WORSE, tone: "bad" },
  better: { label: I18N_KEYS.STATS_HOT_TREND_BETTER, tone: "good" },
  same: { label: I18N_KEYS.STATS_HOT_TREND_SAME, tone: "neutral" },
} as const;
/** Columns of the table of the hotspots. */
export const HOT_COLUMN = {
  rank: "rank",
  file: "file",
  changes: "changes",
  complexity: "complexity",
  before: "before",
  lines: "lines",
  trend: "trend",
} as const;
export const HOT_COLUMNS = [
  { id: HOT_COLUMN.rank, label: I18N_KEYS.STATS_HOT_COL_RANK, number: true },
  { id: HOT_COLUMN.file, label: I18N_KEYS.STATS_HOT_COL_FILE, number: false },
  { id: HOT_COLUMN.changes, label: I18N_KEYS.STATS_HOT_COL_CHANGES, number: true },
  { id: HOT_COLUMN.complexity, label: I18N_KEYS.STATS_HOT_COL_COMPLEXITY, number: true },
  { id: HOT_COLUMN.before, label: I18N_KEYS.STATS_HOT_COL_BEFORE, number: true },
  { id: HOT_COLUMN.lines, label: I18N_KEYS.STATS_HOT_COL_LINES, number: true },
  { id: HOT_COLUMN.trend, label: I18N_KEYS.STATS_HOT_COL_TREND, number: false },
] as const;
export const HOT_TABLE_KEY = "stats.hotspots";
/** Most files the picture labels with their name, the first ones by rank. */
export const HOT_LABELS = 6;
/** The picture of the hotspots: one unit is about one pixel; the bubbles grow with the lines. */
export const HOT_CHART = {
  width: 640,
  height: 360,
  viewBox: "0 0 640 360",
  left: 44,
  right: 16,
  top: 16,
  bottom: 40,
  tickGap: 14,
  labelGap: 6,
  titleGap: 32,
  radiusMin: 4,
  radiusMax: 16,
  headroom: 1.25,
  ticks: 4,
  zoneLabelGap: 6,
  nameGap: 4,
  /** Room between the axes and the plot, so that a bubble never covers a number of an axis. */
  plotPad: 22,
  /** Both sides of the plot carry the padding. */
  padSides: 2,
  /** Free space between two bubbles that were pushed apart, in units of the drawing. */
  swarmGap: 1,
  /** How far a bubble may leave its column, as a share of the width of a column (one change to either side). */
  swarmReach: 1,
  /** Steps per side that the search for a free place takes inside the reach. */
  swarmSteps: 12,
} as const;
/** The small chart of the series of one file in the side panel. */
export const HOT_SERIES = {
  width: 220,
  height: 130,
  viewBox: "0 0 220 130",
  left: 38,
  right: 12,
  top: 18,
  bottom: 28,
  dotRadius: 3.5,
  labelGap: 7,
  tickGap: 14,
  titleGap: 16,
  /** Up to this many scans every dot carries its value; beyond it only the changed ones do. */
  valueLabelsMax: 12,
  /** Seconds to milliseconds, for the time of a scan. */
  msPerSecond: 1000,
  /** The short date under the ends of the x axis. */
  dayOptions: { day: "2-digit", month: "2-digit" },
} as const;

/** The picture of the code map (ADR 0195): its size in layout units, the header of a group, the
 * gap between areas and what an area needs to carry its name. */
export const CODE_MAP = {
  width: 1000,
  height: 560,
  viewBox: "0 0 1000 560",
  groupHeader: 16,
  groupGap: 3,
  groupInset: 6,
  fileGap: 1,
  textPadX: 4,
  textPadding: 8,
  textBaseline: 12,
  minNameWidth: 56,
  minNameHeight: 18,
  charWidth: 6.2,
  /** An area below this size is not drawn alone: the small ones of a folder are bundled. */
  minTileWidth: 34,
  minTileHeight: 16,
  /** A folder frame below this size has no heading (its tooltip names it). */
  minGroupWidth: 84,
  minGroupHeight: 40,
  /** The height of one text line inside a folder tile of the overview. */
  lineHeight: 14,
  /** The size under which a folder tile of the overview is bundled with the small ones. */
  minFolderWidth: 60,
  minFolderHeight: 34,
  hatchId: "code-map-hatch",
  restStepId: "code-map-rest",
  hatchFill: "url(#code-map-hatch)",
  hatchStep: 6,
  hatchTurn: "rotate(45)",
} as const;
/** The view of the map that shows all folders; any other view is a folder path. */
export const MAP_ROOT = "";
/** The group of the files that lie in the root of the project. */
export const MAP_TOP_GROUP = ".";
/** The bands of the colour: a file is in the first band whose share of the complexity limit it
 * does not exceed; above the last share it is in the last band. */
export const CODE_MAP_BANDS = [0.25, 0.5, 0.75, 1, 1.5] as const;
export const CODE_MAP_BAND_CLASSES = [
  "band0",
  "band1",
  "band2",
  "band3",
  "band4",
  "band5",
] as const;

/** What a name that is cut ends with. */
export const NAME_CUT = "…";
/** The only choices of the area and of the colour of the code map so far. */
export const MAP_AREA_LINES = "lines";
export const MAP_COLOR = { complexity: "complexity", violations: "violations" } as const;
/** What `findIndex` answers when nothing matches. */
export const NOT_FOUND = -1;

/** The windows of the change coupling in scans, and the one it starts with (ADR 0220). */
export const CC_WINDOWS = [30, 100, 300] as const;
export const CC_WINDOW_DEFAULT = 100;
/** The minimum of shared scans a pair can need, and the one it starts with. */
export const CC_MINS = [3, 5, 10, 20] as const;
export const CC_MIN_DEFAULT = 5;
/** Scans with more changed files than this are left out (the same as the command's default). */
export const CC_MAX_FILES = 30;
/** The months of the Git history the coupling can be read over. */
export const CC_MONTHS = [3, 6, 12, 24] as const;
export const CC_MONTHS_DEFAULT = 12;
/** Columns of the table of the change coupling. */
export const CC_COLUMN = {
  a: "a",
  b: "b",
  shared: "shared",
  coupling: "coupling",
  link: "link",
  last: "last",
} as const;
export const CC_COLUMNS = [
  { id: CC_COLUMN.a, label: I18N_KEYS.STATS_CC_COL_A, number: false },
  { id: CC_COLUMN.b, label: I18N_KEYS.STATS_CC_COL_B, number: false },
  { id: CC_COLUMN.shared, label: I18N_KEYS.STATS_CC_COL_SHARED, number: true },
  { id: CC_COLUMN.coupling, label: I18N_KEYS.STATS_CC_COL_COUPLING, number: true },
  { id: CC_COLUMN.link, label: I18N_KEYS.STATS_CC_COL_LINK, number: false },
  { id: CC_COLUMN.last, label: I18N_KEYS.STATS_CC_COL_LAST, number: true },
] as const;
export const CC_TABLE_KEY = "stats.change_coupling";
/** Milliseconds in a second, for the time of a scan. */
export const MS_PER_SECOND = 1000;
/** The sign after a coupling in percent. */
export const CC_PERCENT_SIGN = " %";
/** The tone of the chip of a pair: hidden pairs stand out. */
export const CC_TONE = { hidden: "bad", linked: "neutral" } as const;
/** The unit of the width of the bar of a coupling. */
export const CC_PERCENT_UNIT = "%";
/** What stands between the two files of a pair in a title. */
export const CC_PAIR_ARROW = " ↔ ";
/** What stands between the two paths of the key of a pair. */
export const CC_KEY_SEPARATOR = "\n";
/** The key that goes one folder back on the code map. */
export const ESCAPE_KEY = "Escape";
/** The step from the last folder of a way to the one before it. */
export const PARENT_STEP = 2;
/** The field that only a bundle of small areas has. */
export const REST_FIELD = "count";

/** The field that only a folder has (a file of the map has none): its files. */
export const GROUP_FIELD = "files";

/** The kind of the background process that reads the knowledge distribution. */
export const KNOWLEDGE_JOB = "git_knowledge";
/** The hints of a module, as the answer names them. */
export const KNOWLEDGE_HINT = {
  onlyOne: "only_one",
  tight: "tight",
  historyTooShort: "history_too_short",
} as const;
/** The state of the stored reading, as the answer names it. */
export const KNOWLEDGE_STATE = { none: "none", ready: "ready" } as const;
/** The parts of the bar of a module: the persons by rank, the rest, and the lines of nobody. */
export const KNOWLEDGE_PART = {
  first: "first",
  second: "second",
  third: "third",
  rest: "rest",
  nobody: "nobody",
} as const;
/** The parts a person gets by rank; every later person is part of the rest. */
export const KNOWLEDGE_RANKS = [
  KNOWLEDGE_PART.first,
  KNOWLEDGE_PART.second,
  KNOWLEDGE_PART.third,
] as const;
/** The bus factor from which a module counts as well spread. */
export const KNOWLEDGE_BUS_GOOD = 3;
/** The columns of the table of the knowledge distribution. */
export const KNOWLEDGE_COLUMNS = [
  { id: "module", label: I18N_KEYS.STATS_KN_COL_MODULE },
  { id: "lines", label: I18N_KEYS.STATS_KN_COL_LINES },
  { id: "spread", label: I18N_KEYS.STATS_KN_COL_SPREAD },
  { id: "main", label: I18N_KEYS.STATS_KN_COL_MAIN },
  { id: "bus", label: I18N_KEYS.STATS_KN_COL_BUS },
  { id: "hint", label: I18N_KEYS.STATS_KN_COL_HINT },
] as const;
/** The key of the table of the knowledge distribution, for the widths the user chose. */
export const KNOWLEDGE_TABLE_KEY = "stats.knowledge";

/** What stands between the shares of a bar when they are read out. */
export const KNOWLEDGE_LIST_SEPARATOR = ", ";
