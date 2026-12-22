import type { MessageKey } from "../../shared/i18n/i18n";
import { I18N_KEYS } from "../../shared/i18n/keys";

/** Ids of the commands of the screen (crates/app/src/ui_commands/consts.rs). */
export const COMMAND = {
  show: "bridges.show",
  suggest: "bridges.suggest",
  set: "bridges.set",
  preview: "bridges.preview",
} as const;

/** The kinds of contract a rule can have, with the text the dropdown shows. */
export const KINDS: readonly { id: string; label: MessageKey }[] = [
  { id: "command", label: I18N_KEYS.BRIDGES_KIND_COMMAND },
  { id: "key", label: I18N_KEYS.BRIDGES_KIND_KEY },
  { id: "name", label: I18N_KEYS.BRIDGES_KIND_NAME },
  { id: "route", label: I18N_KEYS.BRIDGES_KIND_ROUTE },
];
/** The kind a new rule starts with. */
export const DEFAULT_KIND = "route";

/** The tabs of the screen; the diagram only for a main project. */
export const TAB = { diagram: "diagram", rules: "rules", links: "links" } as const;
/** One of the tabs. */
export type Tab = (typeof TAB)[keyof typeof TAB];
/** Id prefix of the tab buttons. */
export const TAB_ID_PREFIX = "bridges-tab-";

/** The code of a rule that was too wide and so linked nothing. */
export const TOO_WIDE_CODE = "CFG-107";

/** How long after the last key the preview of a rule is asked for, in milliseconds. */
export const PREVIEW_DELAY_MS = 350;
/** Separates the lines of a list of globs in its field. */
export const LINE_BREAK = "\n";
/** Separates the parts of a side in its summary: the language and the globs. */
export const SIDE_JOIN = " · ";
/** Separates the globs of a side in its summary. */
export const GLOB_JOIN = ", ";
/** The mark in front of an empty choice of language. */
export const NO_LANGUAGE = "";
/** The name that stands for all sub projects in a rule of a main project. */
export const ALL_PROJECTS = "*";
/** The value of the project dropdown before a sub project is chosen. */
export const NO_PROJECT = "";
/** The id of the title of the dialog, for `aria-labelledby`. */
export const DIALOG_TITLE_ID = "bridge-dialog-title";
/** How many lines the fields for the globs of a side show. */
export const GLOB_ROWS = 2;

/** The table of the links: its name in the storage and its columns. */
export const LINKS_TABLE_KEY = "bridge-links";
export const LINK_COLUMNS: readonly { id: string; label: MessageKey }[] = [
  { id: "rule", label: I18N_KEYS.BRIDGES_COL_RULE },
  { id: "kind", label: I18N_KEYS.BRIDGES_COL_KIND },
  { id: "consumer", label: I18N_KEYS.BRIDGES_COL_CONSUMER },
  { id: "consumerPath", label: I18N_KEYS.BRIDGES_COL_CONSUMER_PATH },
  { id: "provider", label: I18N_KEYS.BRIDGES_COL_PROVIDER },
  { id: "providerPath", label: I18N_KEYS.BRIDGES_COL_PROVIDER_PATH },
];
/** The table of the suggestions: its name in the storage and its columns. */
export const SUGGEST_TABLE_KEY = "bridge-suggestions";
export const SUGGEST_COLUMNS: readonly { id: string; label: MessageKey }[] = [
  { id: "name", label: I18N_KEYS.BRIDGES_COL_RULE },
  { id: "contract", label: I18N_KEYS.BRIDGES_COL_CONTRACT },
  { id: "source", label: I18N_KEYS.BRIDGES_COL_SOURCE },
];

/** The part of the address that holds the sort of the table of links (ADR 0157). */
export const SORT_KEY = "sort";
/** The part of the address that holds the tab of the screen (ADR 0157). */
export const TAB_KEY = "tab";

/** The diagram of a main project (mock 109 B). The width of a box of a sub project, its height. */
export const NODE_WIDTH = 200;
export const NODE_HEIGHT = 84;
/** The width of the drawing; its height is `VIEW_HEIGHT`, twice as much for more than two boxes. */
export const VIEW_WIDTH = 760;
export const VIEW_HEIGHT = 260;
/** The number of boxes up to which the drawing keeps its height. */
export const FEW_NODES = 2;
/** How far an arrow bends away from the straight line, so that two arrows that run in opposite
 * directions between the same two boxes do not lie on each other. */
export const BEND = 36;
/** Every arrow is equally slim, the chosen one a little stronger; the number of links shows in the
 * opacity, from `MIN_OPACITY` (almost no links) to full (the arrow with the most links). The least
 * opacity keeps the weakest arrow readable in all three themes. */
export const ARROW_STROKE = 2;
export const CHOSEN_STROKE = 3;
export const MIN_OPACITY = 0.4;
/** The width of a character of a label and the padding and height of the chip behind it. */
export const CHAR_WIDTH = 7;
export const CHIP_PADDING = 10;
export const CHIP_HEIGHT = 22;
/** Two: the middle of a length, the two halves of a curve. */
export const HALF = 2;
/** The distance of the boxes from the edge of the drawing. */
export const MARGIN = 16;
/** A full turn, in radians. */
export const FULL_TURN = 2 * Math.PI;
/** Separates the two ends of the key of an arrow. */
export const PAIR_JOIN = ">";
/** The keys that select an arrow. */
export const SELECT_KEYS: readonly string[] = ["Enter", " "];
/** The marker of the head of an arrow. */
export const ARROW_MARKER_ID = "bridge-arrow";
export const ARROW_MARKER_REF = `url(#${ARROW_MARKER_ID})`;
export const ARROW_MARKER = {
  viewBox: "0 0 10 10",
  refX: 9,
  refY: 5,
  size: 4,
  orient: "auto-start-reverse",
  shape: "M0,0 L10,5 L0,10 z",
} as const;
/** The drawing of a box of a sub project: corner radius, left edge of the texts and their lines. */
export const NODE_TEXT = { radius: 10, x: 16, nameY: 32, infoY: 58 } as const;
/** The distance of a label from its baseline, to centre it in its chip. */
export const LABEL_DY = 4;
/** The roles and the tab order of the arrows. */
export const ARROW_ROLE = "button";
export const GROUP_ROLE = "group";
export const TAB_STOP = "0";
/** The text anchor of a label. */
export const ANCHOR_MIDDLE = "middle";
/** The parts of the path of an arrow. */
export const MOVE = "M";
export const CURVE = "Q";
export const COMMA = ",";
export const SPACE = " ";
