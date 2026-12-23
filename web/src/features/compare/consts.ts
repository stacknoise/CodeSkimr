import { I18N_KEYS } from "../../shared/i18n/keys";
import type { MessageKey } from "../../shared/i18n/i18n";

/** The command of the screen (crates/app/src/ui_commands/consts.rs). */
export const COMMAND = { compare: "symbols.compare", locate: "explorer.locate" } as const;

/** What a row of the answer says about its lines. */
export const ROW = {
  equal: "equal",
  removed: "removed",
  added: "added",
  changed: "changed",
} as const;

/** The columns of the table of key figures, and the key the widths are kept under. */
export const FIGURE_TABLE_KEY = "symbol-compare-figures";
export const FIGURE_COLUMN = {
  figure: "figure",
  left: "left",
  right: "right",
  difference: "difference",
} as const;
export const FIGURE_COLUMNS = [
  { id: FIGURE_COLUMN.figure, number: false },
  { id: FIGURE_COLUMN.left, number: true },
  { id: FIGURE_COLUMN.right, number: true },
  { id: FIGURE_COLUMN.difference, number: true },
] as const;

/** The texts of the metrics by their ids in the answer, in the order the table lists them; a
 * metric that is not here is listed after them under its id. */
export const METRIC_LABEL: Readonly<Record<string, MessageKey>> = {
  loc: I18N_KEYS.SYMBOLCOMPARE_METRIC_LOC,
  cc: I18N_KEYS.SYMBOLCOMPARE_METRIC_CC,
  cc_max: I18N_KEYS.SYMBOLCOMPARE_METRIC_CC_MAX,
  mi: I18N_KEYS.SYMBOLCOMPARE_METRIC_MI,
  ce: I18N_KEYS.SYMBOLCOMPARE_METRIC_CE,
  ca: I18N_KEYS.SYMBOLCOMPARE_METRIC_CA,
  instability: I18N_KEYS.SYMBOLCOMPARE_METRIC_INSTABILITY,
};

/** Decimals of a figure that is not whole (the maintainability index). */
export const FIGURE_DECIMALS = 1;

/** Signs of a difference. */
export const SIGN = { plus: "+", minus: "−" } as const;

/** Separates a path from its first line. */
export const PLACE_SEPARATOR = ":";
/** Separates the first from the last line of a place. */
export const RANGE_SEPARATOR = "–";

/** The width of the left pane in percent, its limits and the step of a key. */
export const SPLIT = { initial: 50, min: 15, max: 85, step: 2 } as const;
/** The percent a pointer position is turned into. */
export const PERCENT = 100;

/** Name of the attribute that numbers the rows of the code for the jump to a difference. */
export const ROW_ATTRIBUTE = "data-row";
/** The start and the end of the selector of the row with a number. */
export const ROW_SELECTOR = { start: `[${ROW_ATTRIBUTE}="`, end: '"]' } as const;
/** What the screen scrolls to: the row sits in the middle of the pane. */
export const SCROLL_TO = { block: "center" } as const;

/** Keys of the divider. */
export const KEY = { left: "ArrowLeft", right: "ArrowRight" } as const;
/** The role of the divider and the orientation it has. */
export const SEPARATOR = { role: "separator", orientation: "vertical" } as const;
/** The role of the overview of the differences. */
export const GROUP_ROLE = "group";
/** The CSS variable that holds the width of the left side. */
export const SPLIT_VARIABLE = "--split";
/** Between the names of the two sides in the title. */
export const TITLE_SEPARATOR = " ⇄ ";

/** The parts of the address of the screen (ADR 0157): the two sides, the newest snapshot the
 * symbols were read from, white space and the marks. */
export const ADDRESS = {
  left: "a",
  right: "b",
  snapshot: "scan",
  ignore: "ws",
  plain: "plain",
} as const;
/** The value of a switch that is on in the address. */
export const ADDRESS_ON = "1";
/** Between the first and the last line of a place in the address. */
export const ADDRESS_RANGE = "-";

/** The key that tells a side given by a symbol from one given by a place. */
export const SYMBOL_KEY = "symbol";

/** The parts of the key of a mark: they are joined by `KEY_PART`, a figure's key starts with
 * `FIGURE_PART`. */
export const KEY_PART = ":";
export const FIGURE_PART = "figure";
