import { I18N_KEYS } from "../../shared/i18n/keys";

/** The command of the view (crates/app/src/ui_commands/consts.rs). */
export const COMMAND = "symbols.sequence";

/** The depths the choice offers; the server keeps them within its own maximum. */
export const DEPTHS = [1, 2, 3, 4, 5, 6] as const;
export const DEFAULT_DEPTH = 3;

/** What the choice "Show" can be: checked and presumed calls, or the checked ones only. */
export const SHOW = { all: "all", checked: "checked" } as const;
export type Show = (typeof SHOW)[keyof typeof SHOW];
export const SHOW_OPTIONS = [
  { value: SHOW.all, label: I18N_KEYS.SEQUENCE_SHOW_ALL },
  { value: SHOW.checked, label: I18N_KEYS.SEQUENCE_SHOW_CHECKED },
] as const;

/** How the server names the confidence of a call. */
export const PROBABLE = "probable";

/** Layout units of the diagram. */
export const GEOMETRY = {
  margin: 24,
  columnStep: 176,
  headWidth: 140,
  headHeight: 44,
  firstRow: 104,
  rowStep: 48,
  barWidth: 10,
  badge: 10,
  nest: 6,
  loopWidth: 36,
  loopHeight: 22,
  headLength: 9,
  headHalf: 5,
  labelWidth: 220,
  labelHeight: 20,
  tail: 32,
  framePad: 72,
  frameLevels: 3,
  frameTab: 36,
  frameChar: 6.5,
} as const;

/** The two kinds of row of the diagram. */
export const STEP = { call: "call", back: "back" } as const;

/** The kinds of frame around calls: a loop, the way of a branch whose condition holds, the other
 * way. */
export const FRAME = { loop: "loop", then: "if", otherwise: "else" } as const;
/** The words in the corner of a frame. */
export const FRAME_LABEL = {
  [FRAME.loop]: I18N_KEYS.SEQUENCE_FRAME_LOOP,
  [FRAME.then]: I18N_KEYS.SEQUENCE_FRAME_IF,
  [FRAME.otherwise]: I18N_KEYS.SEQUENCE_FRAME_ELSE,
} as const;
/** How many functions of a picture are read for their frames. */
export const FRAME_FUNCTIONS = 24;
/** The two ways out of a decision or a loop in a flow. */
export const WAY = { yes: "yes", no: "no", back: "back" } as const;
/** The kinds of node of a flow that open a frame. */
export const KIND = { loop: "loop", decision: "decision" } as const;
/** The code of the refusal when the right to read source is missing. */
export const DENIED = "AUTH-401";
/** The index that no node has. */
export const NONE = -1;

/** Two, for halves. */
export const TWICE = 2;
/** The separator of the segments of a qualified name. */
export const NAME_SEPARATORS = /::|\./;
/** The roles and keys of the parts that can be pressed. */
export const ROLE_BUTTON = "button";
export const KEYS_PRESS = ["Enter", " "] as const;
export const TAB_STOP = 0;
/** The suffix after a called name in a label. */
export const CALL_MARK = "()";
export const VIEW_BOX_SEPARATOR = " ";
/** The commands of the path of a loop arrow: start, move across, move down. */
export const LOOP = { start: "M", across: "h", down: "v" } as const;
export const POINT_SEPARATOR = ",";

/** The words of the Mermaid text. */
export const MERMAID = {
  head: "sequenceDiagram",
  participant: "participant",
  as: "as",
  solid: "->>",
  presumed: "--)",
  back: "-->>",
  backText: "return",
  close: "end",
  block: { loop: "loop repeat", if: "opt if", else: "opt else" },
  indent: "  ",
  colon: ": ",
  lineEnd: "\n",
  id: "P",
} as const;

/** How many characters of a module path and of a name fit into the head of a column. */
export const HEAD_CHARS = { module: 24, name: 18 } as const;
/** The mark that shows a text was cut. */
export const CUT_MARK = "…";
/** Joins a module path and a name into the full name of a column. */
export const CALL_SEPARATOR = ".";

/** How many places the way back remembers; older ones are dropped. */
export const TRAIL_LIMIT = 50;
