import { I18N_KEYS } from "../../shared/i18n/keys";
import type { MessageKey } from "../../shared/i18n/i18n";

/** The command of the view (crates/screens/src/symbol_path.rs, ADR 0217). */
export const COMMAND = "symbols.path";

/** The command that lists the symbols a path can start from or lead to (ADR 0217). */
export const REACH_COMMAND = "symbols.path_reach";
/** The way the list is read: from the start forwards, or from the target backwards. */
export const REACH_WAY = { forward: "forward", backward: "backward" } as const;
export type ReachWay = (typeof REACH_WAY)[keyof typeof REACH_WAY];

/** The depths the choice offers; the server keeps them within its own maximum of 12. */
export const DEPTHS = [4, 6, 8, 10, 12] as const;
export const DEFAULT_DEPTH = 8;
/** How many paths the choice offers; the server lists at most five. */
export const PATH_COUNTS = [1, 2, 3, 4, 5] as const;
export const DEFAULT_PATHS = 3;

/** How the server names the confidence of a step and of a path. */
export const CERTAIN = "certain";
export const PROBABLE = "probable";

/** The way the paths are shown: as a list of steps or as the sequence diagram of the chosen path. */
export const SHOWN = { list: "list", sequence: "sequence", flow: "flow" } as const;
export type Shown = (typeof SHOWN)[keyof typeof SHOWN];
/** What the page shows when nothing else is chosen: the flow diagram (mock 96). */
export const DEFAULT_SHOWN: Shown = SHOWN.flow;

/** The two ends of a path. */
export const END = { from: "from", to: "to" } as const;
export type End = (typeof END)[keyof typeof END];

/** The separators of the segments of a qualified name, as the sequence view cuts them. */
export const OWNER_SEPARATORS = ["::", "."] as const;
/** The index of the first path: the one that is chosen when a search ends. */
export const FIRST = 0;
/** The number of the first call of a diagram. */
export const FIRST_CALL = 1;
/** The text between the layers a path crosses. */
export const LAYER_ARROW = " → ";
/** The text between the caller and the callee of a step. */
export const CALL_ARROW = " → ";
/** The text between the file and the line of a call. */
export const PLACE_JOIN = ":";

/** The kinds of a step as the server names them, and the texts that say them. */
export const KIND_TEXT: Record<string, MessageKey> = {
  call: I18N_KEYS.CALLPATH_KIND_CALL,
  read: I18N_KEYS.CALLPATH_KIND_READ,
  write: I18N_KEYS.CALLPATH_KIND_WRITE,
  type_use: I18N_KEYS.CALLPATH_KIND_TYPE_USE,
};

/** The icon of the button that picks an end of the path (the quick search). */
export const ICON_PICK = "search";
/** The icon of the button that swaps the start and the target. */
export const ICON_SWAP = "swap";
/** The icon of the button that empties one end. */
export const ICON_CLEAR = "cross";

/** The index of "no path is open": the steps of every path are shut. */
export const NO_ROUTE = -1;

/** The parts of the address of the page (ADR 0157): both ends and the limits. */
export const PATH_ADDRESS = {
  from: "from",
  to: "to",
  depth: "depth",
  count: "paths",
  tests: "tests",
  shown: "shown",
} as const;
/** Separates the id of an end from its name in the address. */
export const END_TEXT_SEPARATOR = ":";

/** The geometry of the flow diagram: the layers are lanes, each symbol of the path a box, each step
 * an arrow from one box to the next (mock 96). */
export const FLOW = {
  laneHeight: 124,
  top: 8,
  laneLabelX: 10,
  laneLabelY: 18,
  left: 70,
  right: 24,
  boxWidth: 170,
  boxHeight: 52,
  /** Inside a box: the middle of the name and of the chip from its top, and the size of the chip. */
  nameY: 18,
  chipY: 38,
  chipHeight: 16,
  chipRound: 8,
  stepWidth: 290,
  curve: 36,
  headLength: 8,
  headHalf: 5,
  labelLift: 8,
  ghostGap: 10,
  ghostHeight: 22,
  boxRound: 9,
  bottom: 24,
  /** The width of a character of an arrow word at 11 px, rounded up, and the air on each side. */
  labelChar: 7,
  labelPad: 6,
} as const;
/** How many characters of a name fit a box of the flow diagram. */
export const FLOW_NAME_CHARS = 22;
/** The lane of symbols whose layer is not known. */
export const NO_LAYER = "";

/** Width of the lane bands and the diagram: the whole width of the area, never less than the content. */
export const FLOW_FULL = "100%";
/** The style that keeps the diagram from getting narrower than its content, and its unit. */
export const FLOW_MIN = { property: "min-width", unit: "px" } as const;

/** The commands of an SVG path of the flow diagram and the separators of its text. */
export const PATH_DATA = { move: "M", curve: "C", line: "L", space: " ", newline: "\n" } as const;
