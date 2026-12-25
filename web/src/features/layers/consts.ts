/** Ids of the commands of the layer editor (crates/app/src/ui_commands/consts.rs). */
export const COMMAND = {
  get: "layers.get",
  set: "layers.set",
  suggest: "layers.suggest",
} as const;

/** Ids of the columns of the table of a suggestion; the widths are kept under `SUGGEST_TABLE_KEY`. */
export const SUGGEST_COLUMN = {
  layer: "layer",
  namespaces: "namespaces",
  mayUse: "mayUse",
  certainty: "certainty",
} as const;
/** The name under which the column widths of that table are stored. */
export const SUGGEST_TABLE_KEY = "layers-suggest";
/** Id of the title of the window, for `aria-labelledby`. */
export const SUGGEST_TITLE_ID = "layers-suggest-title";
/** Separates the names in a cell of that table. */
export const SUGGEST_LIST_SEPARATOR = ", ";
/** The path whose extension tells the colours of the text for the project file. */
export const SUGGEST_TOML_PATH = ".codeskimr.toml";
/** Where a qualified name is split into segments: `::` of Rust paths or `.` of namespaces. */
export const SEPARATOR = /::|\./g;
/** What follows a prefix when a name lies below it. */
export const SEPARATOR_AT_START = /^(?:::|\.)/;

/** Trees with at most this many nodes are shown opened; larger ones only show the first level. */
export const OPEN_ALL_LIMIT = 60;

/** The custom property that carries the depth of a row to its style sheet. */
export const DEPTH_PROPERTY = "--depth";

/** How far a layer moves in the list. */
export const MOVE = { up: -1, down: 1 } as const;

/** Ids of fields, so that labels and tests find them. */
export const NEW_NAME_FIELD_ID = "layers-new-name";

/** The marks of a row that can be opened. */
export const OPENER = { open: "▾", closed: "▸" } as const;

/** The mark that takes a namespace out of a layer. */
export const REMOVE_MARK = "×";
/** The marks of the buttons that move a layer. */
export const MOVE_MARK = { up: "↑", down: "↓" } as const;

/** The values of the dropdown "Position" of a layer that are no row number. */
export const LEVEL_CHOICE = { own: "own", side: "side" } as const;
/** The text of the level that the project file uses for the side lane. */
export const SIDE_LEVEL = "side";

/** The keys under which the widths of the columns of the screen are kept. */
export const PICKER_PANE_KEY = "layers-picker";
export const PREVIEW_PANE_KEY = "layers-preview";
/** The first width and the limits of the tree of namespaces and of the preview, in pixels. */
export const PICKER_BOUNDS = { initial: 380, min: 260, max: 720 } as const;
export const PREVIEW_BOUNDS = { initial: 320, min: 220, max: 560 } as const;

/** The unit of the widths that the columns of the screen get. */
export const PX = "px";

/** The value of `scan_advice` in a project row that asks for a full scan. */
export const SCAN_ADVICE_FULL = "full_scan";
