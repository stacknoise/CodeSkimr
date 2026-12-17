import { createEffect, createRoot, createSignal, type JSX } from "solid-js";
import { readSetting, writeSetting } from "../settings/storage";
import { clampSize, type PaneBounds } from "../layout/paneSize";
import { mountColumnsMenu } from "./ColumnsMenu";
import {
  isChanged,
  moveColumn,
  parseLayout,
  placeColumn,
  shownIds,
  toggleColumn,
  type ColumnLayout,
  type LayoutControl,
} from "./layout";
import { applyLayout, watchTable } from "./layoutDom";
import {
  ACTION_COLUMN_PX,
  ACTION_ID,
  COLUMN_ATTRIBUTE,
  COLUMN_MAX_PX,
  COLUMN_MIN_PX,
  COLUMN_SELECTOR,
  CONTENT_WIDTH,
  FIXED_ATTRIBUTE,
  FIXED_LAYOUT,
  FULL_WIDTH,
  HIDDEN_ATTRIBUTE,
  LAYOUT_STORAGE_SUFFIX,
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

/** The limits of a column and the width it starts with. */
const bounds = { initial: COLUMN_MIN_PX, ...COLUMN_BOUNDS };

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

/** The widths of the cells of the head row that `from` lies in (not the column of buttons, whose width is its own), as the browser shows them now. */
function measured(from: Element): Widths {
  const row = from.closest(ROW_SELECTOR);
  const cells = Array.from(row?.querySelectorAll<HTMLElement>(COLUMN_SELECTOR) ?? []).filter(
    (cell) =>
      !cell.hasAttribute(HIDDEN_ATTRIBUTE) && cell.getAttribute(COLUMN_ATTRIBUTE) !== ACTION_ID,
  );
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

/** The columns of the layout of a table: its own ones and, if it has one, the column of buttons. */
function layoutIds(ids: readonly string[], actionColumn: boolean | number): readonly string[] {
  return actionColumn === false ? ids : [...ids, ACTION_ID];
}

/** What the shown columns make of the widths: whether the column of buttons is shown, whether every
 * shown column has a width, and how wide the table is as the least (the buttons have their own). */
function shownSizes(
  widths: () => Widths,
  control: LayoutControl,
  actionColumn: boolean | number,
  actionPx: number,
) {
  const shown = () => shownIds(control.layout());
  return {
    actionShown: () => actionColumn !== false && shown().includes(ACTION_ID),
    fixed: () => shown().every((id) => id === ACTION_ID || widths()[id] !== undefined),
    total: () =>
      shown().reduce((sum, id) => sum + (id === ACTION_ID ? actionPx : (widths()[id] ?? 0)), 0),
  };
}

/** The widths of one table, kept in the browser. */
function createWidthStore(key: string, ids: readonly string[]) {
  const [widths, setWidths] = createSignal<Widths>(parseWidths(readSetting(key), ids));
  const keep = (next: Widths) => {
    setWidths(next);
    writeSetting(key, Object.keys(next).length === 0 ? null : JSON.stringify(next));
  };
  return { widths, keep };
}

/** The layout (shown columns, their order) of one table, kept in the browser next to its widths. */
export function createColumnLayout(key: string, ids: readonly string[]): LayoutControl {
  const [layout, setLayout] = createSignal<ColumnLayout>(parseLayout(readSetting(key), ids));
  const keep = (next: ColumnLayout) => {
    setLayout(next);
    writeSetting(key, isChanged(ids, next) ? JSON.stringify(next) : null);
  };
  return {
    ids,
    layout,
    toggle: (id) => keep(toggleColumn(ids, layout(), id)),
    move: (id, delta) => keep(moveColumn(ids, layout(), id, delta)),
    place: (id, before) => keep(placeColumn(ids, layout(), id, before)),
    showAll: () => keep({ ...layout(), hidden: [] }),
    changed: () => isChanged(ids, layout()),
  };
}

/** Looks after the tables that show one set of columns: every table that is on the screen gets the
 * layout applied (and again when its rows change) and the button of the column menu. */
function createTableRegistry(control: LayoutControl) {
  const tables = new Map<HTMLElement, () => void>();
  return (table: HTMLElement) => {
    tables.forEach((stop, other) => {
      if (!other.isConnected && other !== table) {
        stop();
        tables.delete(other);
      }
    });
    if (tables.has(table)) {
      return;
    }
    const run = () => {
      if (applyLayout(table, control.ids, control.layout())) {
        mountColumnsMenu(table, control);
      }
    };
    tables.set(
      table,
      createRoot((stop) => {
        createEffect(() => {
          control.layout();
          run();
        });
        const unwatch = watchTable(table, run);
        return () => {
          unwatch();
          stop();
        };
      }),
    );
  };
}

/** The column widths and the layout of one table. A table sizes itself until the user changes a
 * column; then the widths of all shown columns are fixed (taken from what is on the screen) and kept
 * in the browser. The user can also hide columns and change their order (the menu in the head). */
export function createTableColumns(
  name: string,
  ids: readonly string[],
  actionColumn: boolean | number = false,
) {
  const actionPx = actionWidth(actionColumn);
  const key = TABLE_STORAGE_PREFIX + name;
  const { widths, keep } = createWidthStore(key, ids);
  const control = createColumnLayout(key + LAYOUT_STORAGE_SUFFIX, layoutIds(ids, actionColumn));
  const register = createTableRegistry(control);
  const { actionShown, fixed, total } = shownSizes(widths, control, actionColumn, actionPx);
  return {
    ids,
    /** Whether the column of buttons is shown (the user can hide it). */
    actionShown,
    /** The layout (shown columns, their order) and how to change it. */
    control,
    /** Whether a narrow column after the resizable ones holds buttons only. */
    actionColumn: actionColumn !== false,
    /** The width of the column after the resizable ones, `0` when there is none. */
    actionPx,
    fixed,
    width: (id: string) => widths()[id],
    total,
    /** Fixes the widths of all shown columns to what the head row shows now. */
    freeze: (from: Element) => {
      if (fixed()) {
        return;
      }
      keep({ ...widths(), ...measured(from) });
    },
    /** The handle of one column. */
    column: (id: string): ColumnWidth => ({
      size: () => widths()[id] ?? 0,
      bounds,
      set: (value) => keep({ ...widths(), [id]: clampSize(value, bounds) }),
      reset: () => keep({}),
    }),
    /** The attributes of the table: its `style`, the mark `data-fixed` while the widths are
     * fixed, which the cells are cut by (see global.css), and the `ref` that applies the layout
     * and adds the column menu. Spread them on the `table`. */
    attrs: () => ({
      ref: register,
      style: tableStyle(fixed(), total(), actionShown()),
      ...(fixed() ? { [FIXED_ATTRIBUTE]: "" } : {}),
    }),
  };
}

/** What `createTableColumns` returns. */
export type TableColumns = ReturnType<typeof createTableColumns>;
