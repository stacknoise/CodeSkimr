import { I18N_KEYS } from "../../../shared/i18n/keys";

/** Ids of the commands the picture reads (crates/app/src/ui_commands/consts.rs). */
export const COMMAND = {
  modules: "graph.modules",
  rules: "rules.show",
  layers: "layers.get",
} as const;

/** The two kinds of arrow; a violation is one that a layer rule or a `forbid` rule forbids. */
export const ARROW = { allowed: "allowed", violation: "violation", loose: "loose" } as const;
export type ArrowKind = (typeof ARROW)[keyof typeof ARROW];

/** What the choice "Show" can be. */
export const SHOW = { all: "all", violations: "violations" } as const;
export type Show = (typeof SHOW)[keyof typeof SHOW];
export const SHOW_OPTIONS = [
  { value: SHOW.all, label: I18N_KEYS.LAYERS_PICTURE_SHOW_ALL },
  { value: SHOW.violations, label: I18N_KEYS.LAYERS_PICTURE_SHOW_VIOLATIONS },
] as const;

/** What a chip inside a band says. */
export const CHIP = { cycle: "cycle", rule: "rule" } as const;
export type ChipKind = (typeof CHIP)[keyof typeof CHIP];

/** The kinds of rule `rules.show` answers with that the picture reads. */
export const RULE_KIND = { layers: "layers", forbid: "forbid", edges: "edges" } as const;

/** The key under which the width of the side panel is kept. */
export const PANEL_PANE_KEY = "layers.picture.panel";

/** Separates the segments of a qualified name, as the project file writes a prefix. */
export const NAME_SEPARATORS = /::|\./;

/** The marks in the picture. */
export const MARK = { arrow: "→", both: "↔", times: "×" } as const;

/** Layout units of the picture (the SVG scales with its box). */
export const GEOMETRY = {
  bandX: 40,
  bandWidth: 800,
  bandPad: 16,
  headHeight: 36,
  cellWidth: 150,
  cellHeight: 46,
  cellGap: 12,
  chipHeight: 24,
  chipGap: 8,
  gapHeight: 72,
  /** The space between two layers of one row (ADR 0280): wide enough for the number of an arrow. */
  rowGap: 56,
  /** The space between the rows and the side lane, and the width of the side lane. */
  sideGap: 56,
  sideWidth: 200,
  laneWidth: 56,
  laneStart: 80,
  skipEdge: 34,
  /** The free strip above the first row, and how far above a band the line of an arrow runs that
   * goes round the layers between two bands of a row. */
  topLane: 28,
  detour: 14,
  /** How far right of the bands the first lane stands of the arrows that skip rows. */
  laneOut: 30,
  skipStep: 48,
  skipLanes: 3,
  pillWidth: 44,
  pillHeight: 22,
  /** The air between two numbers that were moved apart. */
  pillGap: 4,
  looseGap: 48,
  looseWidth: 220,
  looseCellHeight: 64,
  headLength: 12,
  headHalf: 7,
  charWidth: 7,
  chipPad: 20,
  margin: 16,
} as const;

/** How many characters of a module name fit into a box before it is cut. */
export const NAME_LIMIT = 18;
/** The mark that shows a name was cut. */
export const CUT_MARK = "…";

/** Joins the parts of an id of an arrow, a group or a chip. */
export const ARROW_ID_SEPARATOR = "|";

/** Pieces of the text of an SVG path or point list. */
export const PATH = { move: "M", line: "L", curve: "C", space: " ", comma: "," } as const;

/** Roles and keys of the parts of the picture that can be pressed. */
export const ROLE_BUTTON = "button";
export const KEYS_PRESS = ["Enter", " "] as const;

/** A group of violations has no place in the address; this is the value of "nothing selected". */
export const NO_GROUP = "";

/** The tab index of a part of the picture that can be pressed. */
export const TAB_STOP = 0;

/** The role of a part that holds others, the separator of a list of layers, and of a view box. */
export const ROLE_GROUP = "group";
export const LIST_SEPARATOR = ", ";

/** Two, for halves and doubles of a size. */
export const TWICE = 2;
/** The direction of a curve: to the left, to the right. */
export const SIGN = { left: -1, right: 1 } as const;
/** The links between a module without a layer and a layer, by direction. */
export const LINK = { uses: "uses", usedBy: "usedBy" } as const;
/** The inset of the text of a chip. */
export const TEXT_AT = { chip: 12 } as const;

/** The row of a band in the side lane: it stands in none. */
export const NO_ROW = -1;

/** How many stretches a line is cut into to see whether it runs through a box. */
export const SAMPLES = 24;

/** The steps (in sizes of a number) by which a number slides along its line to get free, nearest first. */
export const PILL_SLIDES = [0, 1, -1, 2, -2, 3, -3, 4, -4] as const;
/** How far off a line a point may be and still stand on it. */
export const ON_LINE = 1;
