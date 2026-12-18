/** Prefix of the keys under which the column widths of a table are kept in `localStorage`. */
export const TABLE_STORAGE_PREFIX = "codeskimr.table.";
/** The limits of a column, in pixels: narrower hides its head, wider is never needed. */
export const COLUMN_MIN_PX = 56;
export const COLUMN_MAX_PX = 1600;
/** Pixels a column grows or shrinks with one press of an arrow key, and with Shift held. */
export const COLUMN_KEY_STEP_PX = 12;
export const COLUMN_KEY_STEP_LARGE_PX = 48;
/** The keys that move a column handle, and by how many steps (a key not listed moves nothing). */
export const COLUMN_KEY_DELTA: Record<string, number> = { ArrowRight: 1, ArrowLeft: -1 };
/** The key that takes the widths back to the first ones (the double click does the same). */
export const COLUMN_RESET_KEY = "Home";
/** The key that fits the column to its longest content, on a handle that can measure it (the double
 * click does the same). */
export const COLUMN_FIT_KEY = "Enter";
/** No movement. */
export const NO_DELTA = 0;
/** The unit of a width, and the CSS that a table with fixed column widths needs. */
export const PIXEL_UNIT = "px";
export const FIXED_LAYOUT = "fixed" as const;
/** The mark of a table whose columns have fixed widths: its cells are cut at the column edge. */
export const FIXED_ATTRIBUTE = "data-fixed";
/** The width of a table with fixed columns: the box it is in (an empty column behind the last one takes what is left). */
export const FULL_WIDTH = "100%";
/** The width of a table that sizes itself: no wider than the longest contents of its columns. */
export const CONTENT_WIDTH = "max-content";
/** What marks a head cell, so that the widths can be read from the rendered table. */
export const COLUMN_ATTRIBUTE = "data-column";
export const COLUMN_SELECTOR = "th[data-column]";
export const ROW_SELECTOR = "tr";
/** The stored text that has no column (a table without widths). */
export const NO_WIDTHS = "{}";
/** The two directions of a sort, as `aria-sort` names them. */
export const SORT_DIRECTION = { ascending: "ascending", descending: "descending" } as const;
export type SortDirection = (typeof SORT_DIRECTION)[keyof typeof SORT_DIRECTION];
/** What a sorted column head shows, and the sign a direction gives to a comparison. */
export const SORT_MARK = { ascending: "▲", descending: "▼" } as const;
export const SORT_SIGN = { ascending: 1, descending: -1 } as const;
/** Compares texts without regard to case and accents, and digits by their value. */
export const TEXT_COLLATION: Intl.CollatorOptions = { sensitivity: "base", numeric: true };

/** Width of the last column of a table that holds only buttons: wide enough for its head text
 * "Actions" and for an icon button of 26 px with the padding of its cell. */
export const ACTION_COLUMN_PX = 88;
/** The id of the column of buttons in the layout of a table (it is no column of the screen's own list, so it cannot clash with one). */
export const ACTION_ID = "action-column";

/** Separates the column from the direction in the sort of an address (ADR 0157). */
export const SORT_ADDRESS_SEPARATOR = ".";

/** The start of the name of the part of the query that holds the sort of a table (ADR 0157). */
export const SORT_ADDRESS_PREFIX = "sort.";
/** The text of the address for a table whose sort the user cleared while its default is a sort. */
export const SORT_ADDRESS_NONE = "none";

/** The key part behind a table's name under which its column layout (order and hidden columns) is
 * kept in `localStorage`, next to the widths. */
export const LAYOUT_STORAGE_SUFFIX = ".layout";
/** The stored text of a table with its own columns in their own order (no column hidden). */
export const NO_LAYOUT = "{}";
/** The mark of a cell (a head cell, a cell of a row, a `col`) of a hidden column; global.css hides it. */
export const HIDDEN_ATTRIBUTE = "data-column-hidden";
/** The position a cell had when the table was built, kept on it so that it can be put back. */
export const HOME_ATTRIBUTE = "data-column-home";
/** The text of a column, on its head cell, for the menu of the columns. */
export const COLUMN_NAME_ATTRIBUTE = "data-column-name";
/** The cells of a row that hold the columns, and the rows that hold cells. */
export const CELL_TAGS = ["TD", "TH", "COL"] as const;
export const ROW_SELECTORS = "thead tr, tbody tr, tfoot tr, colgroup";
/** The last head row. */
export const HEAD_ROW_SELECTOR = "thead tr:last-child";
/** A table needs at least this many columns for a menu: the first one never goes away. */
export const MENU_MIN_COLUMNS = 2;
/** The names of the layers of a menu, the drag of a row and the key that moves a row. */
export const ROW_DRAG_TYPE = "text/plain";
export const ROW_KEY_DELTA: Record<string, number> = { ArrowUp: -1, ArrowDown: 1 };
/** Pixels between the button of the menu and the menu. */
export const MENU_GAP_PX = 6;
/** The space kept free between the end of the column menu and the lower edge of the window. */
export const MENU_EDGE_PX = 12;
/** The least height of the column menu, so a gear near the lower edge still gets a usable list. */
export const MENU_MIN_HEIGHT_PX = 120;
/** The icons of the column menu and their size. */
export const MENU_ICON = { gear: "gear", grip: "grip" } as const;
export const MENU_ICON_SIZE = 14;
/** The elements the menu adds to a table: the holder of the gear, the band of hidden columns. */
export const HOLDER_TAG = "div";
export const BAND_TAG = "caption";
/** The mark of the head cell that holds the gear of the column menu, and the cells it may stand in. */
export const MENU_HOST_ATTRIBUTE = "data-columns-menu-host";
export const HEAD_CELL_SELECTOR = "thead tr:last-child th";
/** The room the gear needs at the right end of its column, in pixels (button, gap and the handle
 * of the column, which the gear stands left of). A column is never narrower than this, so the gear
 * is never cut off. */
export const GEAR_ROOM_PX = 52;
/** The two fields of a stored layout. */
export const LAYOUT_FIELD = { order: "order", hidden: "hidden" } as const;
/** The custom property that holds the text "No data available" for the placeholder of an empty table. */
export const EMPTY_TEXT_PROPERTY = "--table-empty-text";
