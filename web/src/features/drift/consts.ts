import { I18N_KEYS } from "../../shared/i18n/keys";
import type { Figure, Grouping, MarkerChoice, Verdict } from "./types";

/** The command that reads the drift of a project. */
export const COMMAND_DRIFT = "stats.drift";
/** The id of the table, under which it keeps the widths of its columns. */
export const DRIFT_TABLE_KEY = "drift.figures";
/** The time spans the charts show: a number of days, or all scans. */
export type WindowChoice = "30" | "90" | "180" | "365" | "all";
export const WINDOW_ALL = "all";
/** The names of the figures in the answer. */
export const FIGURE = {
  layerNew: "layer_violations_new",
  layerOld: "layer_violations_old",
  cycles: "module_cycles",
  coupling: "coupling_ce",
} as const;
/** The last value of a list. */
export const LAST = -1;
export const WINDOW_DEFAULT: WindowChoice = "180";
export const GROUPING_DEFAULT: Grouping = "scan";
export const MARKERS_DEFAULT: MarkerChoice = "all";

export const WINDOW_OPTIONS = [
  { id: "30", text: I18N_KEYS.DRIFT_WINDOW_30 },
  { id: "90", text: I18N_KEYS.DRIFT_WINDOW_90 },
  { id: "180", text: I18N_KEYS.DRIFT_WINDOW_180 },
  { id: "365", text: I18N_KEYS.DRIFT_WINDOW_365 },
  { id: "all", text: I18N_KEYS.DRIFT_WINDOW_ALL },
] as const;
export const GROUP_OPTIONS = [
  { id: "scan", text: I18N_KEYS.DRIFT_GROUP_SCAN },
  { id: "day", text: I18N_KEYS.DRIFT_GROUP_DAY },
  { id: "week", text: I18N_KEYS.DRIFT_GROUP_WEEK },
] as const;
export const MARKER_OPTIONS = [
  { id: "all", text: I18N_KEYS.DRIFT_MARKERS_ALL },
  { id: "version", text: I18N_KEYS.DRIFT_MARKERS_VERSION },
  { id: "rules", text: I18N_KEYS.DRIFT_MARKERS_RULES },
  { id: "none", text: I18N_KEYS.DRIFT_MARKERS_NONE },
] as const;

/** The names of the figures in the table. */
export const FIGURE_NAME: Record<Figure, string> = {
  layer_violations_new: I18N_KEYS.DRIFT_FIGURE_LAYER_NEW,
  layer_violations_old: I18N_KEYS.DRIFT_FIGURE_LAYER_OLD,
  module_cycles: I18N_KEYS.DRIFT_FIGURE_CYCLES,
  coupling_ce: I18N_KEYS.DRIFT_FIGURE_COUPLING,
};
/** The verdict as the text and the tone of its pill. */
export const VERDICT_PILL: Record<Verdict, { text: string; tone: string }> = {
  better: { text: I18N_KEYS.DRIFT_VERDICT_BETTER, tone: "good" },
  worse: { text: I18N_KEYS.DRIFT_VERDICT_WORSE, tone: "bad" },
  same: { text: I18N_KEYS.DRIFT_VERDICT_SAME, tone: "neutral" },
  unknown: { text: I18N_KEYS.DRIFT_VERDICT_UNKNOWN, tone: "neutral" },
};

/** The columns of the table. */
export const COLUMN = {
  figure: "figure",
  now: "now",
  month: "month",
  half: "half",
  verdict: "verdict",
} as const;
export const COLUMNS = [
  { id: COLUMN.figure, label: I18N_KEYS.DRIFT_COL_FIGURE, number: false },
  { id: COLUMN.now, label: I18N_KEYS.DRIFT_COL_NOW, number: true },
  { id: COLUMN.month, label: I18N_KEYS.DRIFT_COL_MONTH, number: true },
  { id: COLUMN.half, label: I18N_KEYS.DRIFT_COL_HALF, number: true },
  { id: COLUMN.verdict, label: I18N_KEYS.DRIFT_COL_VERDICT, number: false },
] as const;

/** The charts: layer violations (new, and apart the old burdens), cycles, coupling. */
export const CHART = {
  layer: "layer",
  cycles: "cycles",
  coupling: "coupling",
} as const;
export const CHART_TITLE = {
  layer: I18N_KEYS.DRIFT_CHART_LAYER,
  cycles: I18N_KEYS.DRIFT_CHART_CYCLES,
  coupling: I18N_KEYS.DRIFT_CHART_COUPLING,
} as const;
/** The classes of the colours of the lines; the legend and the lines share them. */
export const LINE = { first: "first", second: "second" } as const;

/** The drawing: one unit is one pixel; the width is the width of the card. */
export const PLOT = {
  height: 220,
  left: 44,
  right: 16,
  top: 28,
  bottom: 28,
  ticks: 4,
  tickGap: 6,
  labelGap: 4,
  dotRadius: 2.5,
  minWidth: 240,
  markerLabelStep: 14,
  /** Free space between the plot edge and the first and last point, so that dots, the end of the
   * line and the labels stay inside the frame. */
  edgePad: 8,
} as const;
/** The number of ends of the time axis that keep a padding: the first and the last point. */
export const AXIS_ENDS = 2;
/** The zoom of the time axis: 1 shows all, and the largest zoom. */
export const ZOOM = { min: 1, max: 40, step: 1.15, notch: 100 } as const;
export const SECONDS_TO_MS = 1000;
export const ROLE_STATUS = "status";
export const ROLE_IMAGE = "img";
export const TEXT_ANCHOR = { start: "start", end: "end" } as const;
/** The pieces of the path of a line. */
export const PATH = { move: "M", line: "L", space: " ", none: "" } as const;
/** The number of decimals of a place in the drawing. */
export const PLACE_DECIMALS = 1;
/** Most points that get a dot (with the tooltip of their value); more would only blur the line. */
export const DOT_LIMIT = 60;
/** The levels the labels of the markers are staggered on, and the longest label in pixels. */
export const MARKER_LEVELS = 2;
export const MARKER_CHAR_WIDTH = 6;
/** The space between two labels on one level, in pixels. */
export const MARKER_LABEL_GAP = 6;
/** The kind of a marker for changed layers, rules or baseline. */
export const MARKER_RULES = "rules_changed";
/** The kind of a marker for a new program version. */
export const MARKER_VERSION = "program_version";
/** The choices of the markers the charts show. */
export const MARKER_CHOICE = { all: "all", version: "version", rules: "rules" } as const;
/** The event of the wheel, and its options: the page must not scroll while the chart zooms. */
export const WHEEL_EVENT = "wheel";
/** The id of the clip of a chart, built from its title, and the reference to it. */
export const CLIP = { suffix: "-clip", open: "url(#", close: ")" } as const;
