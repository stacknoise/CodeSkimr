import { createSignal, type JSX } from "solid-js";
import { readSetting, writeSetting } from "../settings/storage";
import { clampSize, type PaneBounds } from "../layout/paneSize";
import {
  ACTION_COLUMN_PX,
  COLUMN_ATTRIBUTE,
  COLUMN_MAX_PX,
  COLUMN_MIN_PX,
  COLUMN_SELECTOR,
  CONTENT_WIDTH,
  FIXED_ATTRIBUTE,
  FIXED_LAYOUT,
  FULL_WIDTH,
  NO_WIDTHS,
  PIXEL_UNIT,
  ROW_SELECTOR,
  TABLE_STORAGE_PREFIX,
} from "./consts";

/** The widths of the columns by column id, in pixels. Empty while the table sizes itself. */
export type Widths = Record<string, number>;

/** The limits of every column of a table. */
export const COLUMN_BOUNDS: Omit<PaneBounds, "initial"> = {
  min: COLUMN_MIN_PX,
  max: COLUMN_MAX_PX,
};

/** What a handle changes: the width of one column. */
export interface ColumnWidth {
  size: () => number;
  bounds: PaneBounds;
  set: (value: number) => void;
  reset: () => void;
}

/** Reads the widths that were stored; anything that is not a width is dropped. */
export function parseWidths(text: string | null, ids: readonly string[]): Widths {
  try {
    const raw: unknown = JSON.parse(text ?? NO_WIDTHS);
    const entries = Object.entries(raw as Record<string, unknown>).filter(
      ([id, value]) => ids.includes(id) && typeof value === "number" && Number.isFinite(value),
    );
    return Object.fromEntries(
      entries.map(([id, value]) => [
        id,
        clampSize(value as number, { initial: 0, ...COLUMN_BOUNDS }),
      ]),
    );
  } catch {
    return {};
  }
}

/** The widths of the cells of the head row that `from` lies in, as the browser shows them now. */
function measured(from: Element): Widths {
  const row = from.closest(ROW_SELECTOR);
  const cells = Array.from(row?.querySelectorAll<HTMLElement>(COLUMN_SELECTOR) ?? []);
  return Object.fromEntries(
    cells.map((cell) => [
      cell.getAttribute(COLUMN_ATTRIBUTE) ?? "",
      clampSize(cell.offsetWidth, { initial: COLUMN_MIN_PX, ...COLUMN_BOUNDS }),
    ]),
  );
}

/** The width of the column of buttons after the resizable ones: `true` is the width of an icon
 * button, a number is the width of a column with a text button, `false` means there is none. */
function actionWidth(actionColumn: boolean | number): number {
  if (typeof actionColumn === "number") {
    return actionColumn;
  }
  return actionColumn ? ACTION_COLUMN_PX : 0;
}

/** The `style` of a table: while it sizes itself it is as wide as its longest contents, so every
 * column gets the width of its longest cell and none is stretched (a column of one icon button is
 * as wide as the button). Then fixed layout, the width of its box and the widths of its columns as
 * the least it may get (a wider table scrolls). */
function tableStyle(fixed: boolean, total: number, filled: boolean): JSX.CSSProperties {
  if (!fixed) {
    return { width: CONTENT_WIDTH };
  }
  const exact = `${total}${PIXEL_UNIT}`;
  // Without a column of buttons nothing takes what is left of the box, so the table ends with its
  // last column instead of showing an empty column behind it.
  return filled
    ? { "table-layout": FIXED_LAYOUT, width: FULL_WIDTH, "min-width": exact }
    : { "table-layout": FIXED_LAYOUT, width: exact };
}

/** The column widths of one table. A table sizes itself until the user changes a column; then the
 * widths of all columns are fixed (taken from what is on the screen) and kept in the browser. */
export function createTableColumns(
  name: string,
  ids: readonly string[],
  actionColumn: boolean | number = false,
) {
  const actionPx = actionWidth(actionColumn);
  const key = TABLE_STORAGE_PREFIX + name;
  const [widths, setWidths] = createSignal<Widths>(parseWidths(readSetting(key), ids));
  const keep = (next: Widths) => {
    setWidths(next);
    writeSetting(key, Object.keys(next).length === 0 ? null : JSON.stringify(next));
  };
  const fixed = () => ids.every((id) => widths()[id] !== undefined);
  const total = () => ids.reduce((sum, id) => sum + (widths()[id] ?? 0), actionPx);
  const bounds = { initial: COLUMN_MIN_PX, ...COLUMN_BOUNDS };
  return {
    ids,
    /** Whether a narrow column after the resizable ones holds buttons only. */
    actionColumn: actionColumn !== false,
    /** The width of the column after the resizable ones, `0` when there is none. */
    actionPx,
    fixed,
    width: (id: string) => widths()[id],
    total,
    /** Fixes the widths of all columns to what the head row shows now. */
    freeze: (from: Element) => {
      if (fixed()) {
        return;
      }
      keep(measured(from));
    },
    /** The handle of one column. */
    column: (id: string): ColumnWidth => ({
      size: () => widths()[id] ?? 0,
      bounds,
      set: (value) => keep({ ...widths(), [id]: clampSize(value, bounds) }),
      reset: () => keep({}),
    }),
    /** The attributes of the table: its `style`, and the mark `data-fixed` while the widths are
     * fixed, which the cells are cut by (see global.css). Spread them on the `table`. */
    attrs: () => ({
      style: tableStyle(fixed(), total(), actionColumn !== false),
      ...(fixed() ? { [FIXED_ATTRIBUTE]: "" } : {}),
    }),
  };
}

/** What `createTableColumns` returns. */
export type TableColumns = ReturnType<typeof createTableColumns>;
