/** The command of the tab (crates/app/src/ui_commands/consts.rs). */
export const COMMAND = { explain: "symbols.explain" } as const;

/** The kinds of symbol that have a body to explain (`SymbolKind::is_callable`). */
export const CALLABLE_KINDS: readonly string[] = ["function", "method", "constructor"];

/** The views of the tab; only the flow diagram exists so far (ADR 0158). */
export const VIEW = { flow: "flow", pseudo: "pseudo", ai: "ai" } as const;
export type View = (typeof VIEW)[keyof typeof VIEW];

/** The parts of the explorer's detail pane for a callable member. */
export const PART = { source: "source", explain: "explain" } as const;
export type Part = (typeof PART)[keyof typeof PART];

/** The size of the boxes and the spaces of the diagram, in layout units. */
export const GEOMETRY = {
  boxWidth: 200,
  decisionWidth: 230,
  boxHeight: 34,
  endWidth: 130,
  columnGap: 30,
  rowGap: 38,
  margin: 24,
  loopLane: 22,
  labelDx: 6,
  labelDy: 14,
} as const;

/** The most relaxation rounds when the layers are found: one per node is enough for any graph
 * the builder produces, the cap only guards against a cycle without a `back` edge. */
export const MAX_ROUNDS_FACTOR = 1;

/** The data attributes that link a box and a line. */
export const ATTRIBUTE = { node: "data-node", line: "data-line" } as const;

/** The id of the head of the dialog "Choose view". */
export const TITLE_ID = "explain-dialog-title";

/** Prefix of the ids of the tab buttons "Source" and "Explanation". */
export const PART_ID_PREFIX = "explain-part-";

/** Halving: the middle of a length. */
export const HALF = 2;
/** The corner radius of a plain box. */
export const CORNER = 6;
/** The kind of a node whose kind is unknown. */
export const FALLBACK_KIND = "step";
/** The id of the arrow head of the edges. */
export const ARROW_ID = "explain-arrow";
/** The size of the arrow head (view box, anchor and marker, in units). */
export const ARROW = { box: 10, refX: 9, refY: 5, size: 7 } as const;
/** The longest text of a box before it is cut (the full line is the tooltip). */
export const LABEL_CHARS = 22;
/** The outline of the arrow head. */
export const ARROW_HEAD = "M0 0L10 5L0 10z";

/** The key that closes the dialog. */
export const CLOSE_KEY = "Escape";
/** The arrow keys of the options and how far each moves the focus. */
export const MOVE_KEYS: Record<string, number | undefined> = {
  ArrowDown: 1,
  ArrowRight: 1,
  ArrowUp: -1,
  ArrowLeft: -1,
};
/** The options that can be chosen. */
export const RADIO_SELECTOR = "[role='radio']:not([aria-disabled='true'])";
