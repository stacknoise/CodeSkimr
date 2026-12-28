import { I18N_KEYS } from "../../shared/i18n/keys";
import type { MessageKey } from "../../shared/i18n/i18n";
import type { ErrorCode } from "../../shared/api/error-codes.generated";

/** Id of the command that places the layers (crates/app/src/ui_commands/consts.rs). */
export const GRAPH_COMMAND = "graph.layers";
/** Id of the command behind the level "modules" (ADR 0108). */
export const MODULES_COMMAND = "graph.modules";
/** How many possible cycles are listed before the rest is only counted. */
export const VISIBLE_POSSIBLE_CYCLES = 10;
/** The command that lists the rings among the modules that only exist over uncertain references. */
export const POSSIBLE_CYCLES_COMMAND = "graph.possible_cycles";
/** Id of the command behind the file level of the matrix and the bundled view (ADR 0193). */
export const FILES_COMMAND = "graph.files";
/** What the rows of the matrix and the leaves of the bundled view stand for. */
export const UNIT = { modules: "modules", files: "files" } as const;
/** The command that lists the places of one dependency between two modules. */
export const PLACES_COMMAND = "graph.module_places";

/** The levels of the map, as the command names them. */
export const LEVEL = {
  layers: "layers",
  namespaces: "namespaces",
  types: "types",
  modules: "modules",
} as const;

/** The depths of the namespace level: how many segments of a name stay (0 keeps them all), with
 * the text of the button. */
export const DEPTHS = [
  { value: 0, label: I18N_KEYS.GRAPH_DEPTH_ALL },
  { value: 1, label: I18N_KEYS.GRAPH_DEPTH_1 },
  { value: 2, label: I18N_KEYS.GRAPH_DEPTH_2 },
] as const;
/** Depth that keeps every namespace. */
export const DEPTH_ALL = 0;

/** The id that the server adds to the name of a box when two types have the same qualified name
 * (crates/app/src/ui_commands/consts.rs, `BOX_ID_SEPARATOR`). */
export const BOX_ID_SUFFIX = / #\d+$/;

/** The look of an edge. */
export const EDGE = {
  out: "out",
  in: "in",
  violation: "violation",
  cycle: "cycle",
  weak: "weak",
} as const;

/** The line type of the dashed lines of dependencies that only probable references show: the legend
 * switches it like the kinds of `EDGE`. */
export const PROBABLE_KIND = "probable";

/** Colour variable, width, dash pattern and opacity of each kind of edge. */
export const EDGE_STYLE = {
  out: { color: "var(--outgoing)", width: 2, dash: "", opacity: 1, marker: "graph-arrow-out" },
  in: { color: "var(--accent)", width: 2, dash: "", opacity: 1, marker: "graph-arrow-in" },
  violation: {
    color: "var(--bad)",
    width: 1.6,
    dash: "5 4",
    opacity: 1,
    marker: "graph-arrow-violation",
  },
  cycle: {
    color: "var(--bad)",
    width: 2.2,
    dash: "",
    opacity: 1,
    marker: "graph-arrow-violation",
  },
  weak: { color: "var(--faint)", width: 1, dash: "", opacity: 0.35, marker: "graph-arrow-weak" },
} as const;

/** The look of a dependency that only probable references show: dashed and in the warning colour, so that it never
 * reads as a certain one (mock 68 A). */
export const PROBABLE_STYLE = {
  color: "var(--warn)",
  width: 1.5,
  dash: "7 5",
  marker: "graph-arrow-probable",
} as const;
/** Colour and arrow head of a probable edge that does not touch the selected box, or while nothing is selected: grey
 * like every other edge then. */
export const PROBABLE_QUIET = {
  color: "var(--faint)",
  width: 1,
  marker: "graph-arrow-weak",
} as const;
/** Scrolls a row into view only as far as needed. */
export const SCROLL_NEAREST: ScrollIntoViewOptions = { block: "nearest" };
/** The sign before the number of places on a probable edge: the count is an approximation. */
export const PROBABLE_SIGN = "≈ ";

/** Ids of the arrow heads in the drawing. */
export const MARKER_IDS = [
  "graph-arrow-out",
  "graph-arrow-in",
  "graph-arrow-violation",
  "graph-arrow-weak",
  "graph-arrow-probable",
] as const;
/** Fill of the arrow head of each marker, as colour variables. */
export const MARKER_FILL: Record<(typeof MARKER_IDS)[number], string> = {
  "graph-arrow-out": "var(--outgoing)",
  "graph-arrow-in": "var(--accent)",
  "graph-arrow-violation": "var(--bad)",
  "graph-arrow-weak": "var(--faint)",
  "graph-arrow-probable": "var(--warn)",
};
/** Wraps an id into the reference an SVG attribute needs. */
export const URL_OPEN = "url(#";
export const URL_CLOSE = ")";

/** The middle weights of a cubic curve: three times the product of the shares before and behind the point. */
export const TRIPLE = 3;
/** When the numbers of two edges lie closer than `x` by `y`, they are moved apart along their curves, each by `step`
 * (a share of the curve) from its neighbour. */
export const LABEL_CLASH = { x: 44, y: 18, step: 0.14 } as const;
/** An edge whose boxes are closer than `gap` carries its number `beside` units to the side of the line, because the
 * number would else hide the whole line and its arrow head. */
export const SHORT_EDGE = { gap: 50, beside: 36 } as const;
/** Half the width a number takes: a number whose middle is closer than this to the right edge of the picture is cut. */
export const LABEL_HALF_WIDTH = 22;
/** The gap between two bands, in layout units (mock 3: bands are 8 px apart): each band gives up half of it on the
 * top and on the bottom, so that the bands do not touch. */
export const BAND_GAP = 8;
/** How far the two directions of a pair of boxes are moved apart sideways, so that their lines and numbers do not lie
 * on each other. It is wider than a number, so the two numbers never touch. */
export const PAIR_SHIFT = 28;
/** Height of the loop a dependency between two boxes of one row draws above them. */
export const LOOP_HEIGHT = 34;
/** Space around the picture when it is fitted to the view. */
export const FIT_PADDING = 32;
/** Smallest and largest zoom. */
export const MIN_SCALE = 0.2;
export const MAX_SCALE = 3;
/** How long after the last wheel step the picture counts as moving, in milliseconds. */
export const MOVING_IDLE_MS = 200;
/** Factor of one wheel notch. */
export const ZOOM_STEP = 1.1;
/** Divides the vertical wheel distance into notches. */
export const WHEEL_NOTCH = 100;

/** Keys of the screen. */
export const KEY = { fit: "f", pan: " ", open: "Enter" } as const;

/** Wheel and pointer values. */
export const BUTTON_MIDDLE = 1;
/** The primary mouse button, and the element a drag must not start on. */
export const BUTTON_PRIMARY = 0;
export const BUTTON_TAG = 'button, [role="button"]';

/** How many colours the layers cycle through (`--layer-1` to `--layer-N`). */
export const LAYER_COLORS = 4;
/** Prefix of the colour variables of the layers. */
export const LAYER_VAR = "var(--layer-";

/** The arrow head of an edge (SVG marker attributes). The marker starts at the end of the path (`refX`
 * 0) and the path stops one head length (`size` times the stroke width) before the box. */
export const ARROW = {
  viewBox: "0 0 10 10",
  refX: 0,
  refY: 5,
  size: 7,
  orient: "auto-start-reverse",
  shape: "M0 0L10 5L0 10z",
} as const;
/** An edge that is not shortened. */
export const NO_INSET = 0;
/** Unit of the sizes of the drawing. */
export const PX = "px";
/** An edge is drawn without fill. */
export const NO_FILL = "none";
/** Border colour of the left edge of a box, as the CSS property name. */
export const BOX_COLOR_PROPERTY = "border-left-color";
/** Parts of the CSS `transform` of the picture. */
export const TRANSLATE = "translate(";
export const SCALE = ") scale(";
export const SEPARATOR = ", ";

export const END = ")";
/** The start of the SVG transform that turns something. */
export const ROTATE = "rotate(";
/** What stands between the numbers of an SVG transform that has no commas. */
export const SEPARATOR_SPACE = " ";
/** The character a line number is padded with. */
export const PLACE_LINE_FILL = "0";
/** The text of a list in the address that has no entries. */
export const EMPTY_LIST = "[]";
/** Moves of an edge path. */
export const PATH_MOVE = "M";
export const PATH_CURVE = " C";
export const SPACE = " ";

/** Half, for centring. */
export const HALF = 0.5;
/** The padding applies on both sides. */
export const PADDING_SIDES = 2;

/** One whole of the stability, which the server gives in thousandths, and the digits it is shown with. */
export const STABILITY_ONE = 1000;
export const STABILITY_DIGITS = 2;
/** The percent of a whole, for the bar of the stability. */
export const PERCENT = 100;
/** The sign between the modules of a cycle. */
export const CYCLE_JOIN = " ⇄ ";

/** The key under which the width of the side panel is remembered. */
export const PANEL_PANE_KEY = "graph.panel";
/** The wider panel of the level "Modules", which holds a table, and the key it is remembered under. */
export const MODULES_PANE_KEY = "graph.modules-panel";
export const MODULES_PANE_BOUNDS = { initial: 540, min: 360, max: 900 } as const;

/** What the stability column shows for a module without any dependency. */
export const NO_STABILITY = "–";
/** Shown in the layer column of a module that belongs to no layer. */
export const NO_LAYER = "–";
/** The ARIA role of a hint in the panel of the modules. */
export const NOTE_ROLE = "note";

/** The columns of the table of modules, by the id that the sort and the width handles use. */
export const MODULE_COLUMN = {
  name: "name",
  layer: "layer",
  incoming: "in",
  outgoing: "out",
  stability: "stability",
  types: "types",
} as const;
export type ModuleColumn = (typeof MODULE_COLUMN)[keyof typeof MODULE_COLUMN];
export const MODULE_COLUMNS: readonly ModuleColumn[] = Object.values(MODULE_COLUMN);
/** The columns of numbers sort the largest first when they are chosen. */
export const MODULE_NUMBER_COLUMNS: readonly ModuleColumn[] = [
  MODULE_COLUMN.incoming,
  MODULE_COLUMN.outgoing,
  MODULE_COLUMN.stability,
  MODULE_COLUMN.types,
];
/** The name under which the widths of the columns of that table are kept. */
export const MODULES_TABLE_KEY = "modules";

/** The table of modules is sorted by name until a column head is pressed. */
export const DEFAULT_MODULE_SORT = { column: MODULE_COLUMN.name, direction: "ascending" } as const;

/** The code of an unknown symbol, which the map gets for a type that a scan removed. */
export const SYMBOL_NOT_FOUND: ErrorCode = "MCP-202";

/** The views of the dependencies page: the map, the matrix, the bundled edges and the picture of the
 * layers (ADR 0192, ADR 0193, ADR 0196). */
export const VIEW = {
  map: "map",
  matrix: "matrix",
  bundled: "bundled",
  picture: "picture",
} as const;
/** The level each view draws, `null` if it draws on every level (the map). */
export const VIEW_LEVEL: Record<string, (typeof LEVEL)[keyof typeof LEVEL] | null> = {
  [VIEW.map]: null,
  [VIEW.matrix]: LEVEL.modules,
  [VIEW.bundled]: LEVEL.modules,
  [VIEW.picture]: LEVEL.layers,
};
/** The steps of the colour ramp of the matrix: a cell with the most uses gets the last one. */
export const MATRIX_STEPS = 5;
/** Added to the rank of a layer of the side lane in the order of the matrix, so that its group comes after all rows. */
export const MATRIX_LANE_ORDER = 1_000_000;
/** The key of a cell in the matrix, written as the data attribute that the keys move along. */
export const MATRIX_CELL_ATTRIBUTE = "data-cell";
/** The cursor keys that move the selected cell of the matrix, with the step along rows and columns. */
export const MATRIX_KEYS = {
  ArrowUp: { row: -1, column: 0 },
  ArrowDown: { row: 1, column: 0 },
  ArrowLeft: { row: 0, column: -1 },
  ArrowRight: { row: 0, column: 1 },
} as const;
/** The pieces of a table in Markdown. */
export const MARKDOWN = {
  bar: " | ",
  edge: "| ",
  end: " |",
  rule: "---",
  newline: "\n",
  empty: "",
} as const;
/** The `scope` of the heads of the matrix. */
export const SCOPE = { column: "col", row: "row", group: "rowgroup" } as const;
/** The corner of the matrix covers the column of the layers and the column of the row heads. */
export const CORNER_SPAN = 3;
/** The CSS variable that carries the share of a cell in the ramp, from 0 to 1. */
export const SHARE_VAR = "--share";
/** From this step on the number in a cell is written in the light colour on the dark cell. */
export const MATRIX_STRONG_FROM = 3;
/** The ways a matrix cell can relate to the rules, in the order the side panel names them. */
export const RELATION = { cycle: "cycle", violation: "violation", plain: "plain" } as const;
/** From this many modules on the layers of the matrix can be collapsed (mock 78). */
export const MATRIX_COLLAPSE_FROM = 60;
/** Radius of the circle of the modules; it grows when many modules would else crowd (see `BUNDLE_LABEL_SPACING`). */
export const BUNDLE_RADIUS = 280;
/** How far outside the circle of the modules the arc of a layer runs. */
export const BUNDLE_ARC_OFFSET = 16;
/** Where the station of a layer lies, as a share of the radius: the strands of a layer pass it. */
export const BUNDLE_STATION = 0.55;
/** Space between two groups of modules, in radians. */
export const BUNDLE_GROUP_GAP = 0.1;
/** The slider of the pull of the strands: 0 is straight, 1 is fully bundled. */
export const BUNDLE_STRENGTH = { initial: 0.85, min: 0, max: 1, step: 0.05 } as const;
/** The longest name written at the circle, in letters; a longer one is cut and its tooltip names it whole. */
export const BUNDLE_LABEL_MAX = 22;
/** The sign that ends a cut name. */
export const BUNDLE_ELLIPSIS = "…";
/** The strand types of the legend of the bundled edges, which it switches on and off (ADR 0172). */
export const BUNDLE_KIND = {
  out: "out",
  in: "in",
  violation: "violation",
  other: "other",
} as const;
export type BundleKind = (typeof BUNDLE_KIND)[keyof typeof BUNDLE_KIND];
/** Distance of the name of a module from the circle. */
export const BUNDLE_LABEL_OFFSET = 34;
/** Radius of the dot of a module. */
export const BUNDLE_DOT = 3.5;
/** The width of a strand: a base and a part for each step of the colour ramp of the matrix. */
export const BUNDLE_WIDTH = { base: 1, perStep: 0.4 } as const;
/** How much of a strand stays visible when another module is chosen. */
export const BUNDLE_FADED_OPACITY = 0.12;
/** How much of a violation stays visible while "all connections weak" is on and it is not the chosen module's. */
export const BUNDLE_VIOLATION_FADED_OPACITY = 0.55;
/** The text anchors of a name on the right and on the left half of the circle. */
export const BUNDLE_ANCHOR = { start: "start", end: "end" } as const;
/** The look of the strands; the colours are variables of the theme. */
export const BUNDLE_COLOR = {
  out: "var(--outgoing)",
  in: "var(--accent)",
  violation: "var(--bad)",
  quiet: "var(--faint)",
} as const;
/** How many relations the side panel lists for a module. */
export const BUNDLE_STRONGEST = 6;
/** The degrees of a half turn. */
export const DEGREES_PER_HALF_TURN = 180;
/** Half a turn in radians. */
export const HALF_TURN = Math.PI;
/** A quarter turn in radians. */
export const QUARTER_TURN = Math.PI / 2;
/** The divisor that takes the middle of two angles or of a step. */
export const HALVES = 2;
/** The letters of an SVG path and the separator of its numbers. */
export const PATH = { move: "M", curve: "C", arc: "A", space: " ", none: "" } as const;
/** A full turn in radians. */
export const FULL_TURN = Math.PI * 2;
/** The numbers of the B-spline segments: the weights of the points in a control point and an end. */
export const SPLINE = { two: 2, three: 3, four: 4, six: 6 } as const;
/** The arc flags of an SVG path: the small or the large arc, drawn clockwise. */
export const ARC_FLAG = { small: 0, large: 1, clockwise: 1 } as const;
/** The width of one letter of a name at the circle, in the units of the picture. */
export const BUNDLE_CHAR_WIDTH = 7;
/** The free margin around the longest name at the circle. */
export const BUNDLE_MARGIN = 20;
/** The space along the circle that one name needs at least, so that two names never run together. */
export const BUNDLE_LABEL_SPACING = 16;
/** The signs that cut a qualified name into its folder (the path) and its own name, the last one wins. */
export const NAME_SEPARATORS = ["::", ".", "/"] as const;
/** The signs that cut the path of a file: the dot in front of the extension is part of the name. */
export const FILE_SEPARATORS = ["/"] as const;
/** From this many modules on the matrix starts with the folders closed (ADR 0198). */
export const MATRIX_FOLD_FROM = 20;
/** A folder needs this many modules of one layer to be folded; one module stands for itself. */
export const FOLDER_MIN = 2;
/** The key of a folder row; a module name never starts with it. */
export const FOLDER_KEY = "folder:";
/** Joins the layer and the path in the key of a folder. */
export const FOLDER_KEY_JOIN = "|";
/** What a row of the matrix stands for: one module, a closed folder, or the head of an open one. */
export const ITEM = { module: "module", folder: "folder", open: "open" } as const;
/** The zoom steps of the grid, in percent; 100 is the size of the CSS. */
export const MATRIX_ZOOMS = [50, 75, 100, 150] as const;
/** The default zoom, in percent. */
export const MATRIX_ZOOM_DEFAULT = 100;
/** The CSS variables that size the grid: the zoom, the width of a character and the lengths of the heads. */
export const MATRIX_VARS = {
  zoom: "--zoom",
  nameChars: "--name-chars",
  pathChars: "--path-chars",
  headChars: "--head-chars",
} as const;
/** The most modules that the focus shows: the module itself and its strongest neighbours. */
export const MATRIX_FOCUS_MAX = 40;
/** The views of the matrix: all modules, or one module with its neighbours. */
export const MATRIX_MODE = { all: "all", focus: "focus" } as const;
/** From this many rows on the overview of the matrix is shown. */
export const MATRIX_OVERVIEW_FROM = 30;
/** The side of the overview in pixels. */
export const MATRIX_OVERVIEW_SIZE = 150;
/** The side of one cell of the overview, in the units of its drawing. */
export const OVERVIEW_CELL = 1;
/** The longest name that gets its own width; a longer name is cut with its full text as the tooltip. */
export const MATRIX_NAME_MAX_CHARS = 48;
/** The longest column head, in characters. */
export const MATRIX_HEAD_MAX_CHARS = 40;
/** The marks in front of a folder head: closed or open. */
export const FOLD_MARK = { closed: "▸", open: "▾" } as const;
/** The most pairs of modules that the side panel lists for a folder cell. */
export const MATRIX_PARTS_MAX = 50;
/** The corner of the drawing of the overview. */
export const OVERVIEW_ORIGIN = 0;
/** The separator of the four numbers of a view box. */
export const VIEW_BOX_SEPARATOR = " ";
/** The HTML tags that the pointer over the grid is looked up by. */
export const GRID_TAG = { cell: "td", head: "th" } as const;
/** No cut found in a name. */
export const NO_CUT = { at: -1, width: 0 } as const;
/** Room for the fold mark, the space and the count that stand beside the name of a head. */
export const HEAD_EXTRA_CHARS = 6;
/** What hides inside a closed folder: a violation of the layers or rules, or a cycle, between its modules. */
export const INNER = { violation: "violation", cycle: "cycle" } as const;
/** The room that the note "violation inside" needs in the name column, in characters. */
export const INNER_CHARS = 20;

/** The ids of the options in the menu "Display" of the map toolbar. */
export const DISPLAY_ID = {
  weak: "weak",
  violations: "violations",
  critical: "critical",
  criticalOnly: "critical-only",
  group: "group",
  fold: "fold",
  onlyUsed: "only-used",
  possible: "possible",
} as const;

/** The table of the places of a dependency: its name in the storage, the part of the address that
 * holds its sort, and its columns (file first, the folder in grey last). */
export const PLACES_TABLE_KEY = "graph-places";
export const PLACES_SORT_KEY = "places-sort";
export const PLACE_COLUMNS: readonly { id: string; label: MessageKey }[] = [
  { id: "file", label: I18N_KEYS.GRAPH_MODULES_PLACES_COL_FILE },
  { id: "from", label: I18N_KEYS.GRAPH_MODULES_PLACES_COL_FROM },
  { id: "to", label: I18N_KEYS.GRAPH_MODULES_PLACES_COL_TO },
  { id: "folder", label: I18N_KEYS.GRAPH_MODULES_PLACES_COL_FOLDER },
];
/** The kind a jump from a place hands over: a place is always a symbol, never a namespace. */
export const PLACE_KIND = "symbol";
/** Width a line number is padded to so that lines sort as numbers. */
export const PLACE_LINE_PAD = 8;

/** The icons of the buttons in the corner that open and close all folders. */
export const FOLD_ICON = { open: "expand", close: "collapse" } as const;
/** Joins the two parts of the line under the heading of the matrix. */
export const SUMMARY_JOIN = " · ";

/** The parts of the query of the address of the dependencies page: the question the user asked
 * (view, level, unit, depth and the middle of the map); a part with its default is left out
 * (ADR 0157). */
export const GRAPH_ADDRESS = {
  view: "view",
  level: "level",
  unit: "unit",
  depth: "depth",
  focus: "focus",
  namespace: "ns",
} as const;

/** The parts of the query that hold the look of the matrix (ADR 0157). */
export const MATRIX_ADDRESS = {
  flat: "flat",
  fold: "fold",
  onlyUsed: "used",
  zoom: "zoom",
  query: "q",
  hidden: "hide",
  module: "module",
} as const;
/** The text of a switch that is on, and of one that is off, in the address. */
export const ADDRESS_ON = "1";
export const ADDRESS_OFF = "0";

/** The name under which the matrix keeps its view (open folders, selected cell, scroll) in the
 * entry of the history (ADR 0157). */
export const MATRIX_VIEW_NAME = "graph.matrix";
/** How many frames the matrix waits for its grid before it gives up putting the scroll back. */
export const MATRIX_RESTORE_FRAMES = 30;

/** The parts of the query of the address that hold the look of the map, the bundled view and the
 * picture of the layers (ADR 0157). */
export const VIEW_ADDRESS = {
  weak: "weak",
  mapViolations: "violations",
  strength: "strength",
  bundledViolations: "bundle_violations",
  bundledWeak: "bundle_weak",
  show: "show",
} as const;
/** The names under which these views keep their state in the entry of the history. */
export const MAP_VIEW_NAME = "graph.map";
export const BUNDLED_VIEW_NAME = "graph.bundled";
export const PICTURE_VIEW_NAME = "graph.picture";
export const PICTURE_GROUP_NAME = "graph.picture.group";
/** The pause after the last change of a zoom or a selection before it is written to the entry of the
 * history, in milliseconds. */
export const VIEW_SAVE_MS = 250;

/** The name under which the open lists of places keep themselves in the entry of the history, and
 * the text that joins the two modules of a dependency into the key of its list (ADR 0157). */
export const PLACES_VIEW_NAME = "graph.places";
export const PLACES_KEY_JOIN = " → ";

/** Separates the names of the layers of one row on its stripe (ADR 0280). */
export const BAND_NAME_SEPARATOR = " · ";

/** The kinds of stripe that `drawnBands` keys apart: a row, shared by its layers, and the side lane. */
export const BAND_KEY = { lane: "lane", row: "row" } as const;

/** The parts of the key of a mark on the map: the kind, then the names, joined by `KEY_JOIN`. */
export const BOX_PART = "box";
export const LINK_PART = "link";
export const KEY_JOIN = "\u0001";
