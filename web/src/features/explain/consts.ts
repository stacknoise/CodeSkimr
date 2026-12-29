import type { FlowEdge, FlowNode } from "./types";
import { svgRef } from "../../shared/ui/svgRef";

/** The command of the tab (crates/app/src/ui_commands/consts.rs). */
export const COMMAND = { explain: "symbols.explain", explainAi: "symbols.explain_ai" } as const;

/** The commands that set up the AI explanation (crates/app/src/ui_commands/consts.rs). */
export const AI_COMMAND = {
  status: "explain_ai.status",
  save: "explain_ai.save",
  keySet: "explain_ai.key_set",
  keyDelete: "explain_ai.key_delete",
  cacheClear: "explain_ai.cache_clear",
} as const;

/** Milliseconds between two looks at a request that runs, while the page waits for its answer. */
export const AI_POLL_MS = 2000;
/** Milliseconds between two ticks of the counter of the waiting time. */
export const AI_TICK_MS = 1000;

/** The providers of the AI explanation, as the server names them. */
export const AI_PROVIDER = { none: "none", anthropic: "anthropic", local: "local" } as const;
/** How much the AI explanation says, as the server names it. */
export const AI_LEVEL = { simple: "simple", precise: "precise" } as const;
export type AiLevel = (typeof AI_LEVEL)[keyof typeof AI_LEVEL];
/** What the AI writes, as the server names it (ADR 0187 point 12). */
export const AI_OUTPUT = { explanation: "explanation", pseudocode: "pseudocode" } as const;
/** The form of the text that is sent (ADR 0228): the whole symbol or an outline of a long type. */
export const TEXT_FORM_OUTLINE = "outline";
/** The form of the text for a module or a namespace (ADR 0259): an overview of its children. */
export const TEXT_FORM_OVERVIEW = "overview";
export type AiOutput = (typeof AI_OUTPUT)[keyof typeof AI_OUTPUT];
/** The words that open a line of pseudocode and are drawn like keywords, in the languages of the
 * answer. */
export const PSEUDO_KEYWORDS: readonly string[] = [
  "if",
  "else",
  "for each",
  "for",
  "while",
  "return",
  "throw",
  "try",
  "catch",
  "finally",
  "wenn",
  "sonst",
  "für jedes",
  "für",
  "solange",
  "gib zurück",
  "werfe",
  "versuche",
  "fange",
  "schließlich",
];
export type AiProvider = (typeof AI_PROVIDER)[keyof typeof AI_PROVIDER];

/** The kinds of symbol that have a body to explain (`SymbolKind::is_callable`). */
export const CALLABLE_KINDS: readonly string[] = ["function", "method", "constructor"];

/** The kinds of symbol that the AI explains (`SymbolKind::is_explainable`, ADR 0228, ADR 0259): the
 * callable ones, the types, the declarations without a body, and a module or a namespace. */
export const EXPLAINABLE_KINDS: readonly string[] = [
  ...CALLABLE_KINDS,
  "class",
  "interface",
  "trait",
  "record",
  "struct",
  "enum",
  "union",
  "property",
  "field",
  "constant",
  "event",
  "enum_member",
  "type_alias",
  "css_class",
  "module",
  "namespace",
];

/** The kinds that the AI code review takes: those with a text of their own. A module or a namespace
 * has the code of its files instead, which the review of a unit sends (ADR 0257 point 3). */
export const UNIT_KINDS: readonly string[] = ["module", "namespace"];

/** The error code of a language without a flow diagram (XPL-202). */
export const FLOW_OFF_CODE = "XPL-202";

/** The mode of `symbols.explain` that answers with the code alone. */
export const MODE_CODE = "code";

/** The views of the tab: the flow diagram and the AI explanation (ADR 0158). */
export const VIEW = { flow: "flow", ai: "ai" } as const;
export type View = (typeof VIEW)[keyof typeof VIEW];

/** The parts of the explorer's detail pane for a callable member. */
export const PART = {
  source: "source",
  explain: "explain",
  sequence: "sequence",
  review: "review",
} as const;
export type Part = (typeof PART)[keyof typeof PART];

/** The size of the boxes and the spaces of the diagram, in layout units. */
export const GEOMETRY = {
  boxWidth: 170,
  decisionWidth: 196,
  boxHeight: 34,
  endWidth: 130,
  columnGap: 30,
  rowGap: 38,
  margin: 24,
  loopLane: 22,
  labelDx: 8,
  labelAt: 0.3,
  labelStep: 14,
  laneWidth: 14,
  arrivalGap: 14,
  arrivalMargin: 14,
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
export const LABEL_CHARS = 18;
/** The outline of the arrow head. */
export const ARROW_HEAD = "M0 0L10 5L0 10z";

/** The arrow keys of the options and how far each moves the focus. */
export const MOVE_KEYS: Record<string, number | undefined> = {
  ArrowDown: 1,
  ArrowRight: 1,
  ArrowUp: -1,
  ArrowLeft: -1,
};
/** The options that can be chosen. */
export const RADIO_SELECTOR = "[role='radio']:not([aria-disabled='true'])";

/** The key and bounds of the width of the column "Source" next to the diagram. */
export const EXPLAIN_PANE_KEY = "explain.source";
export const EXPLAIN_PANE_BOUNDS = { initial: 300, min: 200, max: 1200 } as const;
/** The custom property that carries the pane width into the style sheet. */
export const PANE_WIDTH_VAR = "--pane-width";

/** The sides of a label word and the text anchors that go with them. */
export const LABEL_SIDE = 1;
export const ANCHOR = { start: "start", end: "end" } as const;

/** The sides of a node among its siblings: the way out of a loop stands before its body. */
export const BIAS = { before: -1, none: 0 } as const;

/** The nodes that open a branch which can be folded, the kind of the placeholder of a folded
 * branch and the kind of an edge that only goes on. */
export const FOLDABLE_KINDS: ReadonlySet<FlowNode["kind"]> = new Set(["decision", "loop", "guard"]);
export const FOLDED_KIND = "folded";

/** The kinds of a node of the flow graph, as the answer names them. */
export const NODE = {
  start: "start",
  step: "step",
  decision: "decision",
  loop: "loop",
  guard: "guard",
  return: "return",
  throw: "throw",
  end: "end",
  folded: "folded",
} as const satisfies Record<FlowNode["kind"], FlowNode["kind"]>;

/** The kinds of an edge of the flow graph, as the answer names them. */
export const WAY = {
  next: "next",
  yes: "yes",
  no: "no",
  case: "case",
  handler: "handler",
  back: "back",
} as const satisfies Record<FlowEdge["kind"], FlowEdge["kind"]>;
export const NEXT_KIND = "next";

/** The fewest nodes that a folded branch hides: folding one node would save nothing. */
export const MIN_FOLDED = 2;
/** The role of a view in the dialog "Choose view": one of a group of radio buttons. */
export const RADIO_ROLE = "radio";

/** Where the chosen view is kept in the browser, and the views that can be chosen so far: the others
 * are greyed out in the dialog until they exist (ADR 0158). */
export const VIEW_STORAGE_KEY = "codeskimr.explain.view";
export const CHOOSABLE_VIEWS: readonly View[] = [VIEW.flow, VIEW.ai];

/** The reference to the arrow head marker, as the `marker-end` attribute wants it. */
export const ARROW_URL = svgRef(ARROW_ID);
/** Separates the two coordinates of a point in a `points` attribute. */
export const POINT_SEPARATOR = ",";
/** The role of a node that can be picked. */
export const ROLE_BUTTON = "button";
/** The keys that pick a node. */
export const PICK_KEYS: readonly string[] = ["Enter", " "];
/** The commands of an SVG path. */
export const PATH_COMMAND = { move: "M", line: "L" } as const;
/** What stands between the numbers and the pieces of an SVG path. */
export const PATH_SEPARATOR = " ";
/** The unit of a pane width. */
export const PIXEL_UNIT = "px";

/** The mark that wraps inline code in the answer of the AI. */
export const INLINE_CODE_MARK = "`";

/** Where a way back that leaves a box through its bottom starts, as a share of the width, so that
 * it does not run along the way that goes on from the middle. */
export const BACK_EXIT = 0.75;

/** How far below its box, as a share of the gap between two rows, a way back that leaves through
 * the bottom runs sideways: above the middle of the gap, where the ways that go on turn. */
export const BACK_DROP = 0.3;
